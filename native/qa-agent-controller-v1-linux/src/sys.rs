//! Thin Linux FFI layer. This is the only module of the crate that contains
//! `unsafe` code and the only one that names `libc` (B4 design §2 isolation
//! rules 2 and 3; guarded by `tests/guard.rs`).
//!
//! Rules:
//! - every `unsafe` block carries a `// SAFETY:` invariant;
//! - every descriptor is returned as an owned `OwnedFd` opened with
//!   `O_CLOEXEC`; no raw descriptor leaves this module;
//! - the only calls are `openat2` (through `syscall`), `statx`, `fstatfs`,
//!   `fstatvfs`, `fdopendir`/`readdir64`/`closedir` and the thread-local
//!   `errno`. None of them changes process, credential, namespace or mount
//!   state (OD-06 §5.6.1 N4).

#![deny(unsafe_op_in_unsafe_fn)]

use std::ffi::CStr;
use std::mem::MaybeUninit;
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd};

/// An `errno` value from a failed call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Errno(pub i32);

/// Coarse classification of an [`Errno`] for refusal codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrnoKind {
    /// `EACCES` or `EPERM`.
    Permission,
    /// `ENOSYS`, `EINVAL`, `E2BIG` or `EOPNOTSUPP`: the kernel lacks the
    /// primitive or does not accept the requested flags.
    PrimitiveMissing,
    /// `ELOOP`: a symlink where none is allowed.
    Symlink,
    /// `EXDEV`: resolution would cross a mount (or escape the anchor).
    MountCrossing,
    /// `ENOENT`.
    NotFound,
    /// `ENOTDIR`.
    NotDirectory,
    /// Any other value.
    Other,
}

impl Errno {
    /// Classification used by the refusal codes.
    pub fn kind(self) -> ErrnoKind {
        match self.0 {
            libc::EACCES | libc::EPERM => ErrnoKind::Permission,
            libc::ENOSYS | libc::EINVAL | libc::E2BIG | libc::EOPNOTSUPP => ErrnoKind::PrimitiveMissing,
            libc::ELOOP => ErrnoKind::Symlink,
            libc::EXDEV => ErrnoKind::MountCrossing,
            libc::ENOENT => ErrnoKind::NotFound,
            libc::ENOTDIR => ErrnoKind::NotDirectory,
            _ => ErrnoKind::Other,
        }
    }
}

fn last_errno() -> Errno {
    Errno(std::io::Error::last_os_error().raw_os_error().unwrap_or(libc::EIO))
}

/// Open flags used by this crate (`O_CLOEXEC` is always added).
pub mod oflag {
    /// `O_PATH`
    pub const PATH: i32 = libc::O_PATH;
    /// `O_RDONLY`
    pub const RDONLY: i32 = libc::O_RDONLY;
    /// `O_DIRECTORY`
    pub const DIRECTORY: i32 = libc::O_DIRECTORY;
    /// `O_NOFOLLOW`
    pub const NOFOLLOW: i32 = libc::O_NOFOLLOW;
    /// `O_NONBLOCK` (a FIFO swapped in after classification cannot block)
    pub const NONBLOCK: i32 = libc::O_NONBLOCK;
    /// `O_NOCTTY`
    pub const NOCTTY: i32 = libc::O_NOCTTY;
    /// `O_CLOEXEC`, added to every open by [`super::openat2`].
    pub const CLOEXEC: i32 = libc::O_CLOEXEC;
}

/// `openat2` resolution flags.
pub mod resolve {
    /// `RESOLVE_BENEATH`
    pub const BENEATH: u64 = libc::RESOLVE_BENEATH;
    /// `RESOLVE_NO_SYMLINKS`
    pub const NO_SYMLINKS: u64 = libc::RESOLVE_NO_SYMLINKS;
    /// `RESOLVE_NO_XDEV`
    pub const NO_XDEV: u64 = libc::RESOLVE_NO_XDEV;
    /// `RESOLVE_NO_MAGICLINKS`
    pub const NO_MAGICLINKS: u64 = libc::RESOLVE_NO_MAGICLINKS;
}

/// File type bits of `stx_mode`.
pub mod ftype {
    /// `S_IFMT`
    pub const MASK: u32 = libc::S_IFMT;
    /// `S_IFREG`
    pub const REG: u32 = libc::S_IFREG;
    /// `S_IFDIR`
    pub const DIR: u32 = libc::S_IFDIR;
    /// `S_IFLNK`
    pub const LNK: u32 = libc::S_IFLNK;
    /// `S_IFIFO`
    pub const FIFO: u32 = libc::S_IFIFO;
    /// `S_IFSOCK`
    pub const SOCK: u32 = libc::S_IFSOCK;
    /// `S_IFCHR`
    pub const CHR: u32 = libc::S_IFCHR;
    /// `S_IFBLK`
    pub const BLK: u32 = libc::S_IFBLK;
}

/// `statfs` `f_type` magic numbers named by OD-06 §5.6.
pub mod magic {
    /// procfs (N1)
    pub const PROC: i64 = libc::PROC_SUPER_MAGIC as i64;
    /// cgroup2 (N5)
    pub const CGROUP2: i64 = libc::CGROUP2_SUPER_MAGIC as i64;
    /// ext4 (allowlist L)
    pub const EXT4: i64 = libc::EXT4_SUPER_MAGIC as i64;
    /// XFS (allowlist L)
    pub const XFS: i64 = libc::XFS_SUPER_MAGIC as i64;
    /// Btrfs (allowlist L)
    pub const BTRFS: i64 = libc::BTRFS_SUPER_MAGIC as i64;
    /// F2FS (allowlist L)
    pub const F2FS: i64 = libc::F2FS_SUPER_MAGIC as i64;
}

/// `statvfs` `f_flag` bits used by W4.
pub mod stflag {
    /// `ST_RDONLY`
    pub const RDONLY: u64 = libc::ST_RDONLY as u64;
    /// `ST_NOSUID`
    pub const NOSUID: u64 = libc::ST_NOSUID as u64;
    /// `ST_NODEV`
    pub const NODEV: u64 = libc::ST_NODEV as u64;
}

/// `statx` mask bits this crate requires.
pub mod statx_mask {
    /// `STATX_BASIC_STATS` (type, mode, nlink, uid, gid, times, ino, size, blocks)
    pub const BASIC: u32 = libc::STATX_BASIC_STATS;
    /// `STATX_MNT_ID`
    pub const MNT_ID: u32 = libc::STATX_MNT_ID;
}

/// `STATX_ATTR_MOUNT_ROOT` in `stx_attributes` / `stx_attributes_mask`.
pub const ATTR_MOUNT_ROOT: u64 = libc::STATX_ATTR_MOUNT_ROOT as u64;

/// `makedev` with the glibc encoding, the same `st_dev` value `stat(2)` and
/// the Stage 4 root identity report.
pub fn makedev(major: u32, minor: u32) -> u64 {
    libc::makedev(major, minor)
}

/// Opens `/` as an `O_PATH` directory descriptor (the anchor of every
/// absolute descriptor walk).
pub fn open_slash() -> Result<OwnedFd, Errno> {
    raw_openat2(
        libc::AT_FDCWD,
        c"/",
        oflag::PATH | oflag::DIRECTORY,
        resolve::NO_SYMLINKS | resolve::NO_MAGICLINKS,
    )
}

/// `openat2(dir, path, flags | O_CLOEXEC, resolve)`.
pub fn openat2(dir: BorrowedFd<'_>, path: &CStr, flags: i32, resolve: u64) -> Result<OwnedFd, Errno> {
    raw_openat2(dir.as_raw_fd(), path, flags, resolve)
}

fn raw_openat2(dirfd: libc::c_int, path: &CStr, flags: i32, resolve: u64) -> Result<OwnedFd, Errno> {
    // SAFETY: `open_how` contains only `u64` fields, so the all-zero bit
    // pattern is a valid value (the pinned libc marks it non-exhaustive, so
    // it cannot be built with a struct expression).
    let mut how = unsafe { MaybeUninit::<libc::open_how>::zeroed().assume_init() };
    how.flags = u64::from((flags | oflag::CLOEXEC) as u32);
    how.mode = 0;
    how.resolve = resolve;
    // SAFETY: `path` is a NUL-terminated string borrowed for the whole call;
    // `how` is a fully initialized `open_how` and its exact size is passed;
    // `dirfd` is AT_FDCWD or a descriptor kept open by the caller's borrow.
    // Every argument is passed as a full-width integer or pointer, as the
    // variadic `syscall` ABI requires.
    let r = unsafe {
        libc::syscall(
            libc::SYS_openat2,
            libc::c_long::from(dirfd),
            path.as_ptr(),
            &how as *const libc::open_how,
            std::mem::size_of::<libc::open_how>(),
        )
    };
    if r < 0 {
        return Err(last_errno());
    }
    let fd = libc::c_int::try_from(r).map_err(|_| Errno(libc::EBADF))?;
    // SAFETY: the kernel returned a new descriptor that nothing else owns.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// A `statx` result (the fields this crate reads).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Statx {
    /// `stx_mask`
    pub mask: u32,
    /// `stx_attributes`
    pub attributes: u64,
    /// `stx_attributes_mask`
    pub attributes_mask: u64,
    /// `stx_mode` (type and permission bits)
    pub mode: u32,
    /// `stx_uid`
    pub uid: u32,
    /// `stx_gid`
    pub gid: u32,
    /// `stx_nlink`
    pub nlink: u32,
    /// `stx_ino`
    pub ino: u64,
    /// `stx_size`
    pub size: u64,
    /// `stx_dev_major`
    pub dev_major: u32,
    /// `stx_dev_minor`
    pub dev_minor: u32,
    /// `stx_mnt_id`
    pub mnt_id: u64,
    /// `stx_mtime` seconds and nanoseconds
    pub mtime: (i64, u32),
    /// `stx_ctime` seconds and nanoseconds
    pub ctime: (i64, u32),
}

fn raw_statx(dirfd: libc::c_int, path: &CStr, flags: libc::c_int) -> Result<Statx, Errno> {
    let mut buf = MaybeUninit::<libc::statx>::zeroed();
    let mask = statx_mask::BASIC | statx_mask::MNT_ID;
    // SAFETY: `path` is NUL-terminated and borrowed for the call; `buf` points
    // to writable memory of the size of `struct statx`; `dirfd` is kept open
    // by the caller's borrow.
    let r = unsafe { libc::statx(dirfd, path.as_ptr(), flags, mask, buf.as_mut_ptr()) };
    if r != 0 {
        return Err(last_errno());
    }
    // SAFETY: `struct statx` contains only integers, so the zeroed buffer was
    // already a valid value, and the successful call filled it.
    let s = unsafe { buf.assume_init() };
    Ok(Statx {
        mask: s.stx_mask,
        attributes: s.stx_attributes,
        attributes_mask: s.stx_attributes_mask,
        mode: u32::from(s.stx_mode),
        uid: s.stx_uid,
        gid: s.stx_gid,
        nlink: s.stx_nlink,
        ino: s.stx_ino,
        size: s.stx_size,
        dev_major: s.stx_dev_major,
        dev_minor: s.stx_dev_minor,
        mnt_id: s.stx_mnt_id,
        mtime: (s.stx_mtime.tv_sec, s.stx_mtime.tv_nsec),
        ctime: (s.stx_ctime.tv_sec, s.stx_ctime.tv_nsec),
    })
}

/// `statx` of the object a descriptor refers to (`AT_EMPTY_PATH`).
pub fn statx_fd(fd: BorrowedFd<'_>) -> Result<Statx, Errno> {
    raw_statx(fd.as_raw_fd(), c"", libc::AT_EMPTY_PATH | libc::AT_SYMLINK_NOFOLLOW)
}

/// `statx` of one entry beneath `dir`, never following a final symlink.
pub fn statx_at_nofollow(dir: BorrowedFd<'_>, name: &CStr) -> Result<Statx, Errno> {
    raw_statx(dir.as_raw_fd(), name, libc::AT_SYMLINK_NOFOLLOW)
}

/// `statx` that follows the final component. Used only for the
/// `/proc/<pid>/ns/<type>` namespace links (N1–N3), whose target identity is
/// the nsfs inode; the parent directory descriptor is opened beneath the
/// verified procfs anchor without following any link.
pub fn statx_at_follow(dir: BorrowedFd<'_>, name: &CStr) -> Result<Statx, Errno> {
    raw_statx(dir.as_raw_fd(), name, 0)
}

/// `fstatfs(fd).f_type`.
pub fn fstatfs_type(fd: BorrowedFd<'_>) -> Result<i64, Errno> {
    let mut buf = MaybeUninit::<libc::statfs>::zeroed();
    // SAFETY: `buf` is writable memory of the size of `struct statfs`, and
    // `fd` is kept open by the caller's borrow.
    let r = unsafe { libc::fstatfs(fd.as_raw_fd(), buf.as_mut_ptr()) };
    if r != 0 {
        return Err(last_errno());
    }
    // SAFETY: `struct statfs` contains only integers; the call filled it.
    let s = unsafe { buf.assume_init() };
    Ok(s.f_type)
}

/// The `fstatvfs` fields W3 and W4 read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vfs {
    /// `f_frsize`
    pub frsize: u64,
    /// `f_blocks`
    pub blocks: u64,
    /// `f_bavail`
    pub bavail: u64,
    /// `f_flag` (`ST_*` bits)
    pub flag: u64,
}

/// `fstatvfs(fd)`. W4's `ST_*` mount flags are read here because the
/// pinned libc's `struct statfs` does not expose `f_flags`.
pub fn fstatvfs(fd: BorrowedFd<'_>) -> Result<Vfs, Errno> {
    let mut buf = MaybeUninit::<libc::statvfs>::zeroed();
    // SAFETY: `buf` is writable memory of the size of `struct statvfs`, and
    // `fd` is kept open by the caller's borrow.
    let r = unsafe { libc::fstatvfs(fd.as_raw_fd(), buf.as_mut_ptr()) };
    if r != 0 {
        return Err(last_errno());
    }
    // SAFETY: `struct statvfs` contains only integers; the call filled it.
    let s = unsafe { buf.assume_init() };
    Ok(Vfs { frsize: s.f_frsize, blocks: s.f_blocks, bavail: s.f_bavail, flag: s.f_flag })
}

/// Names in one directory, without `.` and `..`, in kernel order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirNames {
    /// Entry names as raw bytes.
    pub names: Vec<Vec<u8>>,
    /// True when the directory held more than the requested maximum; the
    /// listing stopped at the bound.
    pub truncated: bool,
}

struct DirStream(*mut libc::DIR);

impl Drop for DirStream {
    fn drop(&mut self) {
        // SAFETY: the pointer came from a successful `fdopendir`, is closed
        // exactly once here, and is not used afterwards.
        unsafe {
            libc::closedir(self.0);
        }
    }
}

/// Lists `dir` (reopened as `.` for reading beneath itself, no link, no mount
/// crossing), returning at most `max` names.
pub fn list_dir(dir: BorrowedFd<'_>, max: usize) -> Result<DirNames, Errno> {
    let rd = openat2(
        dir,
        c".",
        oflag::RDONLY | oflag::DIRECTORY | oflag::NOFOLLOW,
        resolve::BENEATH | resolve::NO_SYMLINKS | resolve::NO_XDEV | resolve::NO_MAGICLINKS,
    )?;
    let raw = rd.into_raw_fd();
    // SAFETY: `raw` is an open directory descriptor that this function owns;
    // on success `fdopendir` takes ownership of it.
    let dirp = unsafe { libc::fdopendir(raw) };
    if dirp.is_null() {
        let e = last_errno();
        // SAFETY: `fdopendir` failed, so ownership of `raw` stayed here; it is
        // wrapped once and closed by the drop.
        drop(unsafe { OwnedFd::from_raw_fd(raw) });
        return Err(e);
    }
    let stream = DirStream(dirp);
    let mut names = Vec::new();
    loop {
        // SAFETY: `__errno_location` returns this thread's valid errno slot.
        unsafe {
            *libc::__errno_location() = 0;
        }
        // SAFETY: `stream.0` is a valid open DIR stream owned by `stream`.
        let ent = unsafe { libc::readdir64(stream.0) };
        if ent.is_null() {
            let e = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
            if e != 0 {
                return Err(Errno(e));
            }
            return Ok(DirNames { names, truncated: false });
        }
        // SAFETY: `readdir64` returned a valid entry whose `d_name` is a
        // NUL-terminated array that stays valid until the next call on this
        // stream; the bytes are copied before that call.
        let name = unsafe { CStr::from_ptr((*ent).d_name.as_ptr()) }.to_bytes().to_vec();
        if name == b"." || name == b".." {
            continue;
        }
        if names.len() == max {
            return Ok(DirNames { names, truncated: true });
        }
        names.push(name);
    }
}
