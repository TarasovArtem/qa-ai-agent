//! OD-06 §5.6.1: host namespace identity (D-06a part).
//!
//! Implemented here:
//! - N1, the procfs anchor: `/proc` opened descriptor-anchored and no-follow,
//!   `fstatfs` PROC_SUPER_MAGIC and a mount root;
//! - N1, the PID-namespace part: `/proc/<self>/ns/pid` and `/proc/1/ns/pid`
//!   have equal nsfs inode identity;
//! - N2 and N3: the same comparison for `mnt` and `cgroup`;
//! - N5, the anchor: `/sys/fs/cgroup` opened descriptor-anchored and
//!   no-follow, `fstatfs` CGROUP2_SUPER_MAGIC, a mount root, root:root, and
//!   `/proc/1/cgroup` and `/proc/<self>/cgroup` each exactly one unified
//!   `0::` line.
//!
//! Not here (D-06b, WP5): N1's authenticated host-manager identity over the
//! system bus, and every N5 `cgroup.events` read and the cgroupDev/cgroupIno
//! readback. This crate never calls setns, unshare, chroot, pivot_root or
//! mount (N4).
//!
//! Reading `/proc/1/ns/*` needs `PTRACE_MODE_READ` on PID 1. An unprivileged
//! caller is refused with `PERMISSION`, which is INELIGIBLE with no
//! fallback (N6); positive N1 PID-namespace, N2 and N3 evidence is the
//! outstanding obligation O-B4-P1 (B4 design C1, PD-B4-3 Option B).

#![forbid(unsafe_code)]

use crate::fsx::{cstr, fs_type, open_abs_dir, open_dir_beneath, open_read_beneath, read_bounded, Meta};
use crate::refusal::{Check, Ineligible, Result};
use crate::sys::{self, magic};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

/// The procfs anchor path (compiled literal).
pub const PROC: &str = "/proc";
/// The cgroup2 anchor path (compiled literal).
pub const CGROUP_ROOT: &str = "/sys/fs/cgroup";
/// Bound on a `/proc/<pid>/cgroup` read. A unified-only file is one short
/// line; anything larger cannot be a single `0::` line of a sane path.
pub const MAX_CGROUP_FILE_BYTES: usize = 4096;

/// The verified procfs descriptor (N1).
#[derive(Debug)]
pub struct ProcAnchor {
    fd: OwnedFd,
}

impl ProcAnchor {
    /// The anchor descriptor.
    pub fn fd(&self) -> BorrowedFd<'_> {
        self.fd.as_fd()
    }
}

/// The verified cgroup2 anchor descriptor (N5).
#[derive(Debug)]
pub struct CgroupAnchor {
    fd: OwnedFd,
}

impl CgroupAnchor {
    /// The anchor descriptor every later cgroup access is relative to (WP5).
    pub fn fd(&self) -> BorrowedFd<'_> {
        self.fd.as_fd()
    }
}

/// N1 procfs part at `path` (tests pass other locations for negative vectors).
pub fn n1_procfs_at(path: &str) -> Result<ProcAnchor> {
    let (fd, m) = open_abs_dir(Check::N1, path)?;
    if fs_type(Check::N1, fd.as_fd())? != magic::PROC {
        return Err(Ineligible::new(Check::N1, "NOT_PROCFS"));
    }
    if !m.is_mount_root() {
        return Err(Ineligible::new(Check::N1, "NOT_MOUNT_ROOT"));
    }
    Ok(ProcAnchor { fd })
}

/// N1 procfs part at the compiled literal `/proc`.
pub fn n1_procfs() -> Result<ProcAnchor> {
    n1_procfs_at(PROC)
}

fn self_pid() -> String {
    std::process::id().to_string()
}

/// nsfs identity (dev, ino) of `/proc/<pid>/ns/<ns>`, read beneath the
/// procfs anchor. The `<pid>/ns` directory is opened with no link and no
/// mount crossing; only the final namespace link is followed.
fn ns_identity(check: Check, proc: &ProcAnchor, pid: &str, ns: &str) -> Result<(u64, u64)> {
    let (dir, _) = open_dir_beneath(check, proc.fd(), &format!("{pid}/ns"))?;
    let c = cstr(check, ns)?;
    let st = sys::statx_at_follow(dir.as_fd(), &c).map_err(|e| Ineligible::from_errno(check, e))?;
    let m = Meta::accept(check, st)?;
    Ok((m.dev(), m.ino()))
}

fn same_namespace(check: Check, proc: &ProcAnchor, ns: &str) -> Result<()> {
    let mine = ns_identity(check, proc, &self_pid(), ns)?;
    let init = ns_identity(check, proc, "1", ns)?;
    if mine != init {
        return Err(Ineligible::new(check, "NAMESPACE_MISMATCH"));
    }
    Ok(())
}

/// N1 PID-namespace part: the broker's PID namespace is PID 1's.
pub fn n1_pid_namespace(proc: &ProcAnchor) -> Result<()> {
    same_namespace(Check::N1, proc, "pid")
}

/// N2: the broker's mount namespace is PID 1's.
pub fn n2_mount_namespace(proc: &ProcAnchor) -> Result<()> {
    same_namespace(Check::N2, proc, "mnt")
}

/// N3: the broker's cgroup namespace is PID 1's.
pub fn n3_cgroup_namespace(proc: &ProcAnchor) -> Result<()> {
    same_namespace(Check::N3, proc, "cgroup")
}

/// True when `b` is exactly one unified-hierarchy line: `0::/...` and a
/// single terminating newline (no v1 or hybrid line).
pub fn is_unified_only(b: &[u8]) -> bool {
    b.starts_with(b"0::/") && b.last() == Some(&b'\n') && b.iter().filter(|c| **c == b'\n').count() == 1
}

fn read_cgroup_file(proc: &ProcAnchor, pid: &str) -> Result<Vec<u8>> {
    let fd = open_read_beneath(Check::N5, proc.fd(), &format!("{pid}/cgroup"))?;
    read_bounded(Check::N5, fd, MAX_CGROUP_FILE_BYTES)
}

/// N5 anchor at `path`: cgroup2, mount root, root:root, unified-only
/// `/proc/1/cgroup` and `/proc/<self>/cgroup`.
pub fn n5_cgroup_anchor_at(proc: &ProcAnchor, path: &str) -> Result<CgroupAnchor> {
    let (fd, m) = open_abs_dir(Check::N5, path)?;
    if fs_type(Check::N5, fd.as_fd())? != magic::CGROUP2 {
        return Err(Ineligible::new(Check::N5, "NOT_CGROUP2"));
    }
    if !m.is_mount_root() {
        return Err(Ineligible::new(Check::N5, "NOT_MOUNT_ROOT"));
    }
    if m.uid() != 0 || m.gid() != 0 {
        return Err(Ineligible::new(Check::N5, "NOT_ROOT_OWNED"));
    }
    for pid in ["1".to_owned(), self_pid()] {
        if !is_unified_only(&read_cgroup_file(proc, &pid)?) {
            return Err(Ineligible::new(Check::N5, "NOT_UNIFIED_HIERARCHY"));
        }
    }
    Ok(CgroupAnchor { fd })
}

/// The anchors produced by [`check_host_namespaces`].
#[derive(Debug)]
pub struct HostAnchors {
    /// N1 procfs anchor.
    pub proc: ProcAnchor,
    /// N5 cgroup2 anchor.
    pub cgroup: CgroupAnchor,
}

/// Production entry, in §5.6.1 order: N1 procfs, N1 PID namespace, N2, N3,
/// then the N5 anchor at the compiled literals. The first failure refuses.
pub fn check_host_namespaces() -> Result<HostAnchors> {
    let proc = n1_procfs()?;
    n1_pid_namespace(&proc)?;
    n2_mount_namespace(&proc)?;
    n3_cgroup_namespace(&proc)?;
    let cgroup = n5_cgroup_anchor_at(&proc, CGROUP_ROOT)?;
    Ok(HostAnchors { proc, cgroup })
}
