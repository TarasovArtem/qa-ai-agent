//! OD-06 §5.6.2 (trusted local filesystem) and §5.6.3 (bounded workload
//! storage), D-06a part.
//!
//! Implemented here: F1, F2, W1, W2, W3 (size bound and free space), W4 and
//! the W5 structural part (owners, modes, B entries, leaf count and names).
//!
//! Not here (D-06b, WP4): the journal-dependent W5 binding part (each leaf
//! bound to a protected attempt) and the §5.6.4 C5/C6 ordering that runs it
//! and the W3 free-space part after reconciliation.
//!
//! Listing `B/workloads` (root:root 0711) needs privilege. An unprivileged
//! caller is refused with `PERMISSION` (INELIGIBLE, W6); positive leaf
//! evidence is the outstanding obligation O-B4-P2.

#![forbid(unsafe_code)]

use crate::fsx::{fs_type, in_allowlist, list_names, meta_at, open_abs_dir, open_dir_beneath, open_read_beneath, read_bounded, Meta};
use crate::hostns::ProcAnchor;
use crate::mountinfo::{self, MAX_MOUNTINFO_BYTES};
use crate::refusal::{Check, Ineligible, Result};
use crate::sys::{self, magic, stflag};
use qa_agent_controller_v1::enrollment::{FsType, WorkloadStorage};
use qa_agent_controller_v1::grammar;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

/// Controller durable state location (compiled literal; F2).
pub const STATE_DIR: &str = "/var/lib/qa-agent-controller-v1";
/// Workload storage mount point B (compiled literal; W1–W6).
pub const WORKLOAD_B: &str = "/var/lib/qa-agent-workload-v1";
/// The leaf parent `B/workloads`.
pub const WORKLOADS: &str = "workloads";
/// The only other entry B may hold, for ext4 only.
pub const LOST_FOUND: &str = "lost+found";
/// W5: `B/workloads` holds at most 512 entries.
pub const MAX_LEAVES: usize = 512;

/// F1: the workspace descriptor `dw` is on a filesystem in L and every root
/// descriptor has the same type. Returns W's type.
pub fn f1(dw: BorrowedFd<'_>, roots: &[BorrowedFd<'_>]) -> Result<i64> {
    let t = fs_type(Check::F1, dw)?;
    if !in_allowlist(t) {
        return Err(Ineligible::new(Check::F1, "NOT_ALLOWLISTED"));
    }
    for r in roots {
        if fs_type(Check::F1, *r)? != t {
            return Err(Ineligible::new(Check::F1, "ROOT_TYPE_DIFFERS"));
        }
    }
    Ok(t)
}

/// The verified controller state directory descriptor (F2). Later
/// protected-store access must be relative to this descriptor (F3, WP4).
#[derive(Debug)]
pub struct StateAnchor {
    fd: OwnedFd,
    meta: Meta,
}

impl StateAnchor {
    /// The anchor descriptor.
    pub fn fd(&self) -> BorrowedFd<'_> {
        self.fd.as_fd()
    }
    /// Its device (W1 requires B to differ).
    pub fn dev(&self) -> u64 {
        self.meta.dev()
    }
}

/// F2 at `path`: opened descriptor-anchored and no-follow, type in L.
pub fn f2_at(path: &str) -> Result<StateAnchor> {
    let (fd, meta) = open_abs_dir(Check::F2, path)?;
    if !in_allowlist(fs_type(Check::F2, fd.as_fd())?) {
        return Err(Ineligible::new(Check::F2, "NOT_ALLOWLISTED"));
    }
    Ok(StateAnchor { fd, meta })
}

/// F2 at the compiled literal.
pub fn check_state_filesystem() -> Result<StateAnchor> {
    f2_at(STATE_DIR)
}

/// The workload storage mount point B, opened descriptor-anchored and
/// no-follow.
#[derive(Debug)]
pub struct WorkloadAnchor {
    fd: OwnedFd,
    meta: Meta,
}

impl WorkloadAnchor {
    /// Opens B at `path`.
    pub fn open_at(path: &str) -> Result<WorkloadAnchor> {
        let (fd, meta) = open_abs_dir(Check::W1, path)?;
        Ok(WorkloadAnchor { fd, meta })
    }
    /// The anchor descriptor (leaf creation in WP4 is relative to it).
    pub fn fd(&self) -> BorrowedFd<'_> {
        self.fd.as_fd()
    }
    /// Live metadata of B.
    pub fn meta(&self) -> &Meta {
        &self.meta
    }
}

/// Reads and parses this process's mountinfo beneath the procfs anchor.
pub fn read_mountinfo(proc: &ProcAnchor) -> Result<Vec<mountinfo::MountEntry>> {
    let fd = open_read_beneath(Check::W1, proc.fd(), &format!("{}/mountinfo", std::process::id()))?;
    let text = read_bounded(Check::W1, fd, MAX_MOUNTINFO_BYTES)?;
    mountinfo::parse(&text).map_err(|c| Ineligible::new(Check::W1, c))
}

/// W1: B is a mount root; the mount table has exactly one mount of B's
/// filesystem, with root `/` and mount point `b_path`; B's device differs
/// from every device in `other_devs` (`/`, W and the state location).
pub fn w1(b: &WorkloadAnchor, b_path: &str, mounts: &[mountinfo::MountEntry], other_devs: &[u64]) -> Result<()> {
    if !b.meta.is_mount_root() {
        return Err(Ineligible::new(Check::W1, "NOT_MOUNT_ROOT"));
    }
    mountinfo::check_single_mount(mounts, b.meta.dev_major(), b.meta.dev_minor(), b_path.as_bytes())
        .map_err(|c| Ineligible::new(Check::W1, c))?;
    if other_devs.contains(&b.meta.dev()) {
        return Err(Ineligible::new(Check::W1, "DEV_NOT_DISTINCT"));
    }
    Ok(())
}

/// The `f_type` magic of an enrolled workload `fsType`.
pub fn fs_type_magic(t: FsType) -> i64 {
    match t {
        FsType::Ext4 => magic::EXT4,
        FsType::Xfs => magic::XFS,
        FsType::F2fs => magic::F2FS,
    }
}

/// W2: B's `f_type` equals the enrolled fsType's magic and is in L.
pub fn w2(b: &WorkloadAnchor, enrolled: FsType) -> Result<()> {
    let t = fs_type(Check::W2, b.fd())?;
    if t != fs_type_magic(enrolled) || !in_allowlist(t) {
        return Err(Ineligible::new(Check::W2, "TYPE_MISMATCH"));
    }
    Ok(())
}

fn vfs(check: Check, b: &WorkloadAnchor) -> Result<sys::Vfs> {
    sys::fstatvfs(b.fd()).map_err(|e| Ineligible::from_errno(check, e))
}

/// W3 size bound: 0 < f_blocks × f_frsize <= `max_bytes`.
pub fn w3_size(b: &WorkloadAnchor, max_bytes: u64) -> Result<()> {
    let v = vfs(Check::W3, b)?;
    let total = v.blocks.checked_mul(v.frsize).ok_or(Ineligible::new(Check::W3, "SIZE_OVERFLOW"))?;
    if total == 0 || total > max_bytes {
        return Err(Ineligible::new(Check::W3, "SIZE_BOUND"));
    }
    Ok(())
}

/// W3 free space: f_bavail × f_frsize >= `min_free_bytes`. §5.6.4 runs it
/// after reconciliation (step C6, WP4); it is a separate entry for that.
pub fn w3_free(b: &WorkloadAnchor, min_free_bytes: u64) -> Result<()> {
    let v = vfs(Check::W3, b)?;
    let free = v.bavail.checked_mul(v.frsize).ok_or(Ineligible::new(Check::W3, "SIZE_OVERFLOW"))?;
    if free < min_free_bytes {
        return Err(Ineligible::new(Check::W3, "FREE_SPACE"));
    }
    Ok(())
}

/// W4: mounted with nosuid and nodev, and not read-only.
pub fn w4(b: &WorkloadAnchor) -> Result<()> {
    let f = vfs(Check::W4, b)?.flag;
    if f & stflag::NOSUID == 0 || f & stflag::NODEV == 0 || f & stflag::RDONLY != 0 {
        return Err(Ineligible::new(Check::W4, "MOUNT_OPTIONS"));
    }
    Ok(())
}

fn owner_mode(m: &Meta, perm: u32) -> bool {
    m.is_dir() && m.uid() == 0 && m.gid() == 0 && m.perm() == perm
}

/// Facts from the W5 structural part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkloadFacts {
    /// Leaf names (each a 32-hex executionId directory), for the
    /// journal-dependent binding part (WP4).
    pub leaves: Vec<String>,
}

/// W5 structural part: B root:root 0755; B holds `workloads` and, for ext4
/// only, a root-owned 0700 `lost+found`, and nothing else; `B/workloads`
/// root:root 0711 on B's mount; at most 512 leaves, each a 32-hex directory.
pub fn w5_structural(b: &WorkloadAnchor, enrolled: FsType) -> Result<WorkloadFacts> {
    const K: Check = Check::W5;
    if !owner_mode(&b.meta, 0o755) {
        return Err(Ineligible::new(K, "B_OWNER_MODE"));
    }
    let mut saw_workloads = false;
    for name in list_names(K, b.fd(), 3)? {
        match name.as_slice() {
            n if n == WORKLOADS.as_bytes() => saw_workloads = true,
            n if n == LOST_FOUND.as_bytes() && enrolled == FsType::Ext4 => {
                if !owner_mode(&meta_at(K, b.fd(), LOST_FOUND)?, 0o700) {
                    return Err(Ineligible::new(K, "LOST_FOUND_OWNER_MODE"));
                }
            }
            _ => return Err(Ineligible::new(K, "B_UNEXPECTED_ENTRY")),
        }
    }
    if !saw_workloads {
        return Err(Ineligible::new(K, "WORKLOADS_MISSING"));
    }
    let (wl, wm) = open_dir_beneath(K, b.fd(), WORKLOADS)?;
    if !owner_mode(&wm, 0o711) {
        return Err(Ineligible::new(K, "WORKLOADS_OWNER_MODE"));
    }
    if wm.mnt_id() != b.meta.mnt_id() || wm.is_mount_root() {
        return Err(Ineligible::new(K, "WORKLOADS_MOUNT"));
    }
    let mut leaves = Vec::new();
    for name in list_names(K, wl.as_fd(), MAX_LEAVES)? {
        let s = String::from_utf8(name).map_err(|_| Ineligible::new(K, "LEAF_NOT_EXECUTION_ID"))?;
        if !grammar::is_id32(&s) {
            return Err(Ineligible::new(K, "LEAF_NOT_EXECUTION_ID"));
        }
        if !meta_at(K, wl.as_fd(), &s)?.is_dir() {
            return Err(Ineligible::new(K, "LEAF_NOT_DIRECTORY"));
        }
        leaves.push(s);
    }
    leaves.sort();
    Ok(WorkloadFacts { leaves })
}

/// Production entry for the descriptor-independent workload checks, in the
/// §5.6 order: W1, W2, W4, W3 size bound, W5 structural part. `w_dev` and
/// `state_dev` come from the M1 and F2 anchors.
pub fn check_workload_storage(
    proc: &ProcAnchor,
    ws: &WorkloadStorage,
    w_dev: u64,
    state_dev: u64,
) -> Result<(WorkloadAnchor, WorkloadFacts)> {
    let b = WorkloadAnchor::open_at(WORKLOAD_B)?;
    let (_, slash) = open_abs_dir(Check::W1, "/")?;
    w1(&b, WORKLOAD_B, &read_mountinfo(proc)?, &[slash.dev(), w_dev, state_dev])?;
    w2(&b, ws.fs_type)?;
    w4(&b)?;
    w3_size(&b, ws.max_bytes)?;
    let facts = w5_structural(&b, ws.fs_type)?;
    Ok((b, facts))
}
