//! Safe descriptor helpers shared by every check.
//!
//! - [`Meta`]: a live `statx` result that is accepted only when the kernel
//!   supplied every required field, including `STATX_MNT_ID` and
//!   `STATX_ATTR_MOUNT_ROOT` support (OD-06 §5.5 "a host lacking any of them
//!   is ineligible"; §5.6.1 N6).
//! - Descriptor walks: an absolute anchor path is opened from `/` one
//!   segment at a time with no symlink in any component; anything beneath
//!   an anchor is opened with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS |
//!   RESOLVE_NO_XDEV | RESOLVE_NO_MAGICLINKS`.

#![forbid(unsafe_code)]

use crate::refusal::{Check, Ineligible, Result};
use crate::sys::{self, ftype, magic, oflag, resolve, statx_mask, Statx};
use qa_agent_controller_v1::grammar;
use std::ffi::CString;
use std::io::Read;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

/// Resolution for every open beneath an anchor: no `..` escape, no symlink,
/// no magic link, no mount crossing.
pub const BENEATH_ONLY: u64 = resolve::BENEATH | resolve::NO_SYMLINKS | resolve::NO_XDEV | resolve::NO_MAGICLINKS;

/// Resolution for one segment of an absolute anchor walk from `/`: no
/// symlink and no magic link; mount crossing is allowed because the anchors
/// themselves (`/proc`, `/sys/fs/cgroup`, B) are mount roots.
const ANCHOR_SEGMENT: u64 = resolve::BENEATH | resolve::NO_SYMLINKS | resolve::NO_MAGICLINKS;

/// Allowlist L (OD-06 §5.6.2): ext4, XFS, Btrfs, F2FS by `f_type`.
pub const ALLOWLIST_L: [i64; 4] = [magic::EXT4, magic::XFS, magic::BTRFS, magic::F2FS];

/// True when `f_type` is in allowlist L.
pub fn in_allowlist(f_type: i64) -> bool {
    ALLOWLIST_L.contains(&f_type)
}

/// A live `statx` result with every field this crate relies on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Meta {
    st: Statx,
}

impl Meta {
    /// Accepts `st` only when the kernel returned the basic fields and the
    /// mount ID, and reports `STATX_ATTR_MOUNT_ROOT` support. Otherwise the
    /// host lacks a mandatory primitive: INELIGIBLE, no fallback.
    pub fn accept(check: Check, st: Statx) -> Result<Meta> {
        let need = statx_mask::BASIC | statx_mask::MNT_ID;
        if st.mask & need != need || st.attributes_mask & sys::ATTR_MOUNT_ROOT == 0 {
            return Err(Ineligible::new(check, "PRIMITIVE_MISSING"));
        }
        Ok(Meta { st })
    }

    /// File type bits.
    pub fn file_type(&self) -> u32 {
        self.st.mode & ftype::MASK
    }
    /// Directory.
    pub fn is_dir(&self) -> bool {
        self.file_type() == ftype::DIR
    }
    /// Regular file.
    pub fn is_reg(&self) -> bool {
        self.file_type() == ftype::REG
    }
    /// Permission bits including set-id and sticky bits.
    pub fn perm(&self) -> u32 {
        self.st.mode & 0o7777
    }
    /// `st_dev` with the glibc `makedev` encoding.
    pub fn dev(&self) -> u64 {
        sys::makedev(self.st.dev_major, self.st.dev_minor)
    }
    /// Device major number.
    pub fn dev_major(&self) -> u32 {
        self.st.dev_major
    }
    /// Device minor number.
    pub fn dev_minor(&self) -> u32 {
        self.st.dev_minor
    }
    /// Inode.
    pub fn ino(&self) -> u64 {
        self.st.ino
    }
    /// Owner uid.
    pub fn uid(&self) -> u32 {
        self.st.uid
    }
    /// Owner gid.
    pub fn gid(&self) -> u32 {
        self.st.gid
    }
    /// Link count.
    pub fn nlink(&self) -> u32 {
        self.st.nlink
    }
    /// Size in bytes.
    pub fn size(&self) -> u64 {
        self.st.size
    }
    /// Live mount ID (never persisted; OD-06 §5.5).
    pub fn mnt_id(&self) -> u64 {
        self.st.mnt_id
    }
    /// `STATX_ATTR_MOUNT_ROOT`.
    pub fn is_mount_root(&self) -> bool {
        self.st.attributes & sys::ATTR_MOUNT_ROOT != 0
    }
    /// The identity a fresh-bytes comparison uses: dev, ino, size, mtime,
    /// ctime, type and link count.
    pub fn content_identity(&self) -> (u64, u64, u64, (i64, u32), (i64, u32), u32, u32) {
        (self.dev(), self.st.ino, self.st.size, self.st.mtime, self.st.ctime, self.file_type(), self.st.nlink)
    }
}

/// A name as a C string; an embedded NUL is refused.
pub fn cstr(check: Check, s: &str) -> Result<CString> {
    CString::new(s).map_err(|_| Ineligible::new(check, "NAME_NUL"))
}

/// `statx` of a descriptor.
pub fn meta_fd(check: Check, fd: BorrowedFd<'_>) -> Result<Meta> {
    let st = sys::statx_fd(fd).map_err(|e| Ineligible::from_errno(check, e))?;
    Meta::accept(check, st)
}

/// `statx` of one entry beneath `dir`, no-follow.
pub fn meta_at(check: Check, dir: BorrowedFd<'_>, name: &str) -> Result<Meta> {
    let c = cstr(check, name)?;
    let st = sys::statx_at_nofollow(dir, &c).map_err(|e| Ineligible::from_errno(check, e))?;
    Meta::accept(check, st)
}

/// `O_PATH` directory opens rely on `RESOLVE_NO_SYMLINKS` alone, without
/// `O_NOFOLLOW`: with both `O_PATH` and `O_NOFOLLOW`, openat2(2) returns a
/// descriptor to a trailing symlink itself instead of refusing it, whereas
/// `RESOLVE_NO_SYMLINKS` alone refuses every symlink, trailing ones
/// included, with `ELOOP`.
const DIR_PATH_FLAGS: i32 = oflag::PATH | oflag::DIRECTORY;

/// Opens a canonical absolute directory path from `/`, one segment at a
/// time, as `O_PATH | O_DIRECTORY` with `RESOLVE_NO_SYMLINKS`, refusing a
/// symlink in any component. Returns the descriptor and its live metadata.
pub fn open_abs_dir(check: Check, path: &str) -> Result<(OwnedFd, Meta)> {
    if !grammar::is_canonical_absolute_path(path) {
        return Err(Ineligible::new(check, "PATH_NOT_CANONICAL"));
    }
    let mut cur = sys::open_slash().map_err(|e| Ineligible::from_errno(check, e))?;
    if path != "/" {
        for seg in path[1..].split('/') {
            let c = cstr(check, seg)?;
            cur = sys::openat2(cur.as_fd(), &c, DIR_PATH_FLAGS, ANCHOR_SEGMENT)
                .map_err(|e| Ineligible::from_errno(check, e))?;
        }
    }
    let m = meta_fd(check, cur.as_fd())?;
    if !m.is_dir() {
        return Err(Ineligible::new(check, "NOT_DIRECTORY"));
    }
    Ok((cur, m))
}

/// The same walk as [`open_abs_dir`], also returning the live metadata of
/// every directory on it, from `/` to `path` inclusive, in walk order
/// (WP3-B B7B, ancestor observation). Metadata only: each directory is held
/// as `O_PATH` and examined with `statx`; nothing is read or listed.
pub fn open_abs_dir_with_ancestors(check: Check, path: &str) -> Result<(OwnedFd, Vec<Meta>)> {
    if !grammar::is_canonical_absolute_path(path) {
        return Err(Ineligible::new(check, "PATH_NOT_CANONICAL"));
    }
    let mut cur = sys::open_slash().map_err(|e| Ineligible::from_errno(check, e))?;
    let mut metas = vec![meta_fd(check, cur.as_fd())?];
    if path != "/" {
        for seg in path[1..].split('/') {
            let c = cstr(check, seg)?;
            cur = sys::openat2(cur.as_fd(), &c, DIR_PATH_FLAGS, ANCHOR_SEGMENT)
                .map_err(|e| Ineligible::from_errno(check, e))?;
            metas.push(meta_fd(check, cur.as_fd())?);
        }
    }
    if !metas.iter().all(Meta::is_dir) {
        return Err(Ineligible::new(check, "NOT_DIRECTORY"));
    }
    Ok((cur, metas))
}

/// Opens one directory segment beneath `dir` as `O_PATH`, on the same mount.
pub fn open_dir_beneath(check: Check, dir: BorrowedFd<'_>, seg: &str) -> Result<(OwnedFd, Meta)> {
    let c = cstr(check, seg)?;
    let fd = sys::openat2(dir, &c, DIR_PATH_FLAGS, BENEATH_ONLY)
        .map_err(|e| Ineligible::from_errno(check, e))?;
    let m = meta_fd(check, fd.as_fd())?;
    Ok((fd, m))
}

/// Opens a relative path beneath `dir` for reading (`O_NOFOLLOW`,
/// `O_NONBLOCK`, `O_NOCTTY`, no link, no mount crossing). Used only for
/// kernel-generated procfs files beneath the verified N1 procfs anchor
/// (`<pid>/cgroup`, `<pid>/mountinfo`), which no account can replace. The
/// D-01 walk never uses it: it opens with [`open_path_beneath`], verifies a
/// regular file, then uses [`reopen_read_via_proc`] (R-B4-1 corrective).
pub fn open_read_beneath(check: Check, dir: BorrowedFd<'_>, rel: &str) -> Result<OwnedFd> {
    let c = cstr(check, rel)?;
    sys::openat2(dir, &c, oflag::RDONLY | oflag::NOFOLLOW | oflag::NONBLOCK | oflag::NOCTTY, BENEATH_ONLY)
        .map_err(|e| Ineligible::from_errno(check, e))
}

/// Opens a relative path beneath `dir` as `O_PATH` only (no link, no magic
/// link, no mount crossing, no `..` escape). An `O_PATH` open never calls a
/// file's or device driver's `open` handler, so it is safe to take before
/// the type of what was reached has been verified (R-B4-1 corrective).
pub fn open_path_beneath(check: Check, dir: BorrowedFd<'_>, rel: &str) -> Result<OwnedFd> {
    let c = cstr(check, rel)?;
    sys::openat2(dir, &c, oflag::PATH, BENEATH_ONLY).map_err(|e| Ineligible::from_errno(check, e))
}

/// Reopens the inode an `O_PATH` descriptor refers to for reading, through
/// `/proc/<self>/fd/<n>` beneath the verified procfs anchor `proc` (N1). The
/// magic link resolves to that exact inode, never to a path, so a swap of
/// the directory entry cannot change what is opened. Callers verify, before
/// calling, that the inode is a regular single-link file: then the open
/// cannot reach a device, FIFO or socket (R-B4-1 corrective).
///
/// Resolution flags are empty here on purpose: `RESOLVE_BENEATH`,
/// `RESOLVE_NO_XDEV` and `RESOLVE_NO_SYMLINKS` all forbid the magic-link
/// jump itself. The components `<pid>` and `fd` are procfs directories
/// beneath the anchor, and `O_NOFOLLOW` is omitted because it would refuse
/// the final magic link.
pub fn reopen_read_via_proc(check: Check, proc: BorrowedFd<'_>, fd: BorrowedFd<'_>) -> Result<OwnedFd> {
    use std::os::fd::AsRawFd;
    let rel = format!("{}/fd/{}", std::process::id(), fd.as_raw_fd());
    let c = cstr(check, &rel)?;
    sys::openat2(proc, &c, oflag::RDONLY | oflag::NONBLOCK | oflag::NOCTTY, 0)
        .map_err(|e| Ineligible::from_errno(check, e))
}

/// Reads a whole small file, refusing more than `max` bytes.
pub fn read_bounded(check: Check, fd: OwnedFd, max: usize) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let limit = u64::try_from(max).unwrap_or(u64::MAX).saturating_add(1);
    std::fs::File::from(fd)
        .take(limit)
        .read_to_end(&mut out)
        .map_err(|e| Ineligible::from_errno(check, sys::Errno(e.raw_os_error().unwrap_or(5))))?;
    if out.len() > max {
        return Err(Ineligible::new(check, "TOO_LARGE"));
    }
    Ok(out)
}

/// `fstatfs(fd).f_type`.
pub fn fs_type(check: Check, fd: BorrowedFd<'_>) -> Result<i64> {
    sys::fstatfs_type(fd).map_err(|e| Ineligible::from_errno(check, e))
}

/// Lists a directory, refusing more than `max` entries.
pub fn list_names(check: Check, dir: BorrowedFd<'_>, max: usize) -> Result<Vec<Vec<u8>>> {
    let l = sys::list_dir(dir, max).map_err(|e| Ineligible::from_errno(check, e))?;
    if l.truncated {
        return Err(Ineligible::new(check, "TOO_MANY_ENTRIES"));
    }
    Ok(l.names)
}
