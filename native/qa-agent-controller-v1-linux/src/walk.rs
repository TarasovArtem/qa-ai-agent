//! D-01: the live `od06-files-v1` walk (OD-06 §8.2; amendment A2.1, A2.3
//! and its OQ-2 amendment, R1 amendment §20).
//!
//! Two phases:
//!
//! 1. **Metadata walk and admission.** Descriptor-anchored beneath the tree
//!    descriptor, no symlink, no magic link, no mount crossing. Entries are
//!    classified by a no-follow `statx` in byte order of their names. A
//!    symlink, FIFO, socket, device, hard link (link count != 1), a
//!    directory that is a mount root or on another mount, or a name that
//!    violates the PPI-1 segment grammar refuses. Count, path, per-file and
//!    total limits (the portable [`TreeProfile`] limits) and required
//!    membership are admitted from `statx` sizes before any byte is read.
//! 2. **Streaming hashing.** Each admitted file is first reopened beneath
//!    the tree descriptor as `O_PATH` only, which never runs a file's or
//!    device driver's `open` handler. That descriptor must be a regular
//!    single-link file with the classified identity (dev, ino, size,
//!    mtime, ctime, type, link count). Only then is that same inode opened
//!    for reading, through `/proc/<self>/fd/<n>` beneath the verified N1
//!    procfs anchor, so no path is resolved again and nothing but the
//!    verified regular file can be opened (R-B4-1 corrective). Bytes stream
//!    through one fixed buffer of [`HASH_BUFFER_BYTES`]; no file is ever
//!    held in memory (§20.2, AC-OQ2-07). Exactly `size` bytes must be read,
//!    and the identity must be unchanged after reading; otherwise the walk
//!    refuses (OD-06 §8.2 "fresh bytes").
//!
//! The entries then go to the portable [`fingerprint::digest`], which
//! validates them again and computes `H(domain, E({algorithm, files}))`.
//!
//! Package trees (A2.1 rule 2, approved disposition of I-B4-2): each of the
//! three package directories must exist as a plain directory on the root's
//! mount; a missing one refuses (`PACKAGE_TREE_MISSING`).
//!
//! Not here: `nativeSha256` and the comparison of `browserVersion`/
//! `nativeVersion` (D-04 runtime part, WP4).

#![forbid(unsafe_code)]

use crate::fsx::{
    list_names, meta_at, meta_fd, open_abs_dir, open_dir_beneath, open_path_beneath, reopen_read_via_proc, Meta,
};
use crate::hostns::ProcAnchor;
use crate::refusal::{Check, Ineligible, Result};
use crate::sys::ftype;
use qa_agent_controller_v1::digest::H_PREFIX;
use qa_agent_controller_v1::fingerprint::{self, FileEntry, TreeProfile, PACKAGE_TREES, ROOT_FILES};
use qa_agent_controller_v1::grammar::is_ppi1_segment;
use std::io::{ErrorKind, Read};
use std::os::fd::{AsFd, BorrowedFd};

const K: Check = Check::Walk;

/// The fixed hashing buffer (R1 amendment §20.2 requires at most 1 MiB).
pub const HASH_BUFFER_BYTES: usize = 65_536;

fn refuse(code: &'static str) -> Ineligible {
    Ineligible::new(K, code)
}

/// One admitted file, before hashing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// Canonical tree-relative path.
    pub path: String,
    /// The classified live metadata.
    pub meta: Meta,
}

struct Walker {
    profile: TreeProfile,
    tree_mnt: u64,
    files: Vec<Candidate>,
    dirs: usize,
    total: u64,
}

impl Walker {
    fn new(profile: TreeProfile, tree_mnt: u64) -> Self {
        Walker { profile, tree_mnt, files: Vec::new(), dirs: 0, total: 0 }
    }

    /// Admission of one regular file from its `statx` facts.
    fn admit_file(&mut self, path: String, m: Meta) -> Result<()> {
        if !m.is_reg() {
            return Err(type_refusal(&m));
        }
        if m.nlink() != 1 {
            return Err(refuse("HARD_LINK"));
        }
        let l = self.profile.limits();
        if self.files.len() == l.max_files {
            return Err(refuse("FINGERPRINT_FILE_COUNT"));
        }
        if !self.profile.path_allowed(&path) {
            return Err(refuse("FINGERPRINT_PATH"));
        }
        if m.size() > l.max_file_bytes {
            return Err(refuse("FINGERPRINT_FILE_TOO_LARGE"));
        }
        self.total = self
            .total
            .checked_add(m.size())
            .filter(|t| *t <= l.max_total_bytes)
            .ok_or(refuse("FINGERPRINT_TOTAL_TOO_LARGE"))?;
        self.files.push(Candidate { path, meta: m });
        Ok(())
    }

    /// A walked directory must be on the tree's mount and not a mount root.
    fn check_dir(&self, m: &Meta) -> Result<()> {
        if m.is_mount_root() {
            return Err(refuse("MOUNT_ROOT"));
        }
        if m.mnt_id() != self.tree_mnt {
            return Err(refuse("MOUNT_CROSSING"));
        }
        Ok(())
    }

    fn enter_dir(&mut self, parent: BorrowedFd<'_>, name: &str, path: &str, m: &Meta) -> Result<()> {
        self.check_dir(m)?;
        let l = self.profile.limits();
        // Resource bounds (interpretation I-B4-1): no admissible file can lie
        // below a directory path of max_path_bytes or more, and a tree needs
        // no more directories than its file limit.
        if path.len() >= l.max_path_bytes {
            return Err(refuse("FINGERPRINT_PATH"));
        }
        self.dirs += 1;
        if self.dirs > l.max_files {
            return Err(refuse("DIRECTORY_COUNT"));
        }
        let (fd, opened) = open_dir_beneath(K, parent, name)?;
        if (opened.dev(), opened.ino()) != (m.dev(), m.ino()) {
            return Err(refuse("CHANGED_DURING_WALK"));
        }
        self.walk_dir(fd.as_fd(), path)
    }

    fn walk_dir(&mut self, dir: BorrowedFd<'_>, prefix: &str) -> Result<()> {
        let mut names = list_names(K, dir, 2 * self.profile.limits().max_files)?;
        names.sort();
        for raw in names {
            let name = String::from_utf8(raw).map_err(|_| refuse("PPI1_SEGMENT"))?;
            if !is_ppi1_segment(&name) {
                return Err(refuse("PPI1_SEGMENT"));
            }
            let path = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
            let m = meta_at(K, dir, &name)?;
            if m.is_dir() {
                self.enter_dir(dir, &name, &path, &m)?;
            } else {
                self.admit_file(path, m)?;
            }
        }
        Ok(())
    }

    /// Final admission: non-empty, byte-sorted and unique, required members.
    fn finish(mut self) -> Result<Vec<Candidate>> {
        if self.files.is_empty() {
            return Err(refuse("FINGERPRINT_FILE_COUNT"));
        }
        self.files.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
        if self.files.windows(2).any(|w| w[0].path == w[1].path) {
            return Err(refuse("FINGERPRINT_ORDER"));
        }
        let required = self.profile.required_files();
        if !required.iter().all(|r| self.files.iter().any(|f| f.path == *r)) {
            return Err(refuse("FINGERPRINT_REQUIRED_FILE_MISSING"));
        }
        Ok(self.files)
    }
}

/// The refusal for a non-directory, non-regular entry type.
fn type_refusal(m: &Meta) -> Ineligible {
    match m.file_type() {
        ftype::LNK => refuse("SYMLINK"),
        ftype::FIFO => refuse("FIFO"),
        ftype::SOCK => refuse("SOCKET"),
        ftype::CHR | ftype::BLK => refuse("DEVICE"),
        ftype::DIR => refuse("NOT_REGULAR_FILE"),
        _ => refuse("UNKNOWN_TYPE"),
    }
}

/// Classifies one entry of `dir` by a no-follow `statx`, exactly as the walk
/// does, and returns the refusal an entry of that kind produces (`Ok` for a
/// regular single-link file or a same-mount, non-mount-root directory on
/// the mount `tree_mnt`). Exposed so the refusal classes can be tested on
/// existing host objects (for example `/dev/null` or the `/proc` mount)
/// without creating fixtures that need privilege.
pub fn classify_entry(dir: BorrowedFd<'_>, name: &str, tree_mnt: u64) -> Result<Meta> {
    if !is_ppi1_segment(name) {
        return Err(refuse("PPI1_SEGMENT"));
    }
    let m = meta_at(K, dir, name)?;
    if m.is_dir() {
        Walker::new(TreeProfile::BrowserTree, tree_mnt).check_dir(&m)?;
    } else if !m.is_reg() {
        return Err(type_refusal(&m));
    } else if m.nlink() != 1 {
        return Err(refuse("HARD_LINK"));
    }
    Ok(m)
}

/// Phase 1 for an enrolled Playwright root (A2.1): the three root files
/// (each required) and every regular file of the three package trees.
/// Each package directory and every component leading to it is mandatory
/// (approved disposition of I-B4-2): a missing one refuses
/// `PACKAGE_TREE_MISSING`, and one that exists but is not a plain
/// same-mount directory refuses by its type or mount.
pub fn walk_playwright_root(root: BorrowedFd<'_>) -> Result<Vec<Candidate>> {
    let rm = meta_fd(K, root)?;
    let mut w = Walker::new(TreeProfile::PlaywrightRoot, rm.mnt_id());
    for f in ROOT_FILES {
        let m = meta_at(K, root, f).map_err(|e| if e.code == "NOT_FOUND" { refuse("FINGERPRINT_REQUIRED_FILE_MISSING") } else { e })?;
        w.admit_file(f.to_owned(), m)?;
    }
    for tree in PACKAGE_TREES {
        let mut held: Option<std::os::fd::OwnedFd> = None;
        let mut path = String::new();
        for seg in tree.trim_end_matches('/').split('/') {
            let parent = match &held {
                Some(fd) => fd.as_fd(),
                None => root,
            };
            let m = meta_at(K, parent, seg)
                .map_err(|e| if e.code == "NOT_FOUND" { refuse("PACKAGE_TREE_MISSING") } else { e })?;
            if !m.is_dir() {
                return Err(if m.is_reg() { refuse("NOT_DIRECTORY") } else { type_refusal(&m) });
            }
            w.check_dir(&m)?;
            let (fd, opened) = open_dir_beneath(K, parent, seg)?;
            if (opened.dev(), opened.ino()) != (m.dev(), m.ino()) {
                return Err(refuse("CHANGED_DURING_WALK"));
            }
            path = if path.is_empty() { seg.to_owned() } else { format!("{path}/{seg}") };
            held = Some(fd);
        }
        let fd = held.ok_or(refuse("PACKAGE_TREE_MISSING"))?;
        w.walk_dir(fd.as_fd(), &path)?;
    }
    w.finish()
}

/// Phase 1 for a browser tree (A2.3): every regular file below `top`. The
/// top directory itself must not be a mount root.
pub fn walk_browser_tree(top: BorrowedFd<'_>) -> Result<Vec<Candidate>> {
    let m = meta_fd(K, top)?;
    if !m.is_dir() {
        return Err(refuse("NOT_DIRECTORY"));
    }
    if m.is_mount_root() {
        return Err(refuse("MOUNT_ROOT"));
    }
    let mut w = Walker::new(TreeProfile::BrowserTree, m.mnt_id());
    w.walk_dir(top, "")?;
    w.finish()
}

fn hex_h(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(H_PREFIX.len() + 64);
    s.push_str(H_PREFIX);
    for b in bytes {
        s.push(char::from(HEX[usize::from(b >> 4)]));
        s.push(char::from(HEX[usize::from(b & 0xF)]));
    }
    s
}

/// `H` of everything `reader` yields, through the fixed buffer, refusing as
/// soon as more than `expected` bytes arrive and when fewer arrive.
pub fn stream_h(reader: &mut impl Read, expected: u64, buf: &mut [u8]) -> Result<String> {
    let mut h = hmac_sha256::Hash::new();
    let mut n: u64 = 0;
    loop {
        let k = match reader.read(buf) {
            Ok(k) => k,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(Ineligible::from_errno(K, crate::sys::Errno(e.raw_os_error().unwrap_or(5)))),
        };
        if k == 0 {
            break;
        }
        n = n.saturating_add(k as u64);
        if n > expected {
            return Err(refuse("FRESH_BYTES"));
        }
        h.update(&buf[..k]);
    }
    if n != expected {
        return Err(refuse("FRESH_BYTES"));
    }
    Ok(hex_h(&h.finalize()))
}

/// Phase 2 for one candidate (R-B4-1 corrective):
/// 1. reopen the path beneath `tree` as `O_PATH` only, which runs no `open`
///    handler of what was reached;
/// 2. require a regular single-link file with exactly the classified
///    identity, refusing by type (`SYMLINK`, `FIFO`, `SOCKET`, `DEVICE`, …),
///    `HARD_LINK` or `FRESH_BYTES` before anything is opened for reading;
/// 3. open that same verified inode for reading through the procfs anchor
///    and confirm the read descriptor refers to it;
/// 4. stream-hash exactly its size and require the identity unchanged.
pub fn hash_one(tree: BorrowedFd<'_>, proc: &ProcAnchor, c: &Candidate, buf: &mut [u8]) -> Result<FileEntry> {
    let path_fd = open_path_beneath(K, tree, &c.path)?;
    let before = meta_fd(K, path_fd.as_fd())?;
    if !before.is_reg() {
        return Err(type_refusal(&before));
    }
    if before.nlink() != 1 {
        return Err(refuse("HARD_LINK"));
    }
    if before.content_identity() != c.meta.content_identity() {
        return Err(refuse("FRESH_BYTES"));
    }
    let fd = reopen_read_via_proc(K, proc.fd(), path_fd.as_fd())?;
    let opened = meta_fd(K, fd.as_fd())?;
    if opened.content_identity() != before.content_identity() {
        return Err(refuse("FRESH_BYTES"));
    }
    let mut file = std::fs::File::from(fd);
    let sha256 = stream_h(&mut file, c.meta.size(), buf)?;
    let after = meta_fd(K, file.as_fd())?;
    if after.content_identity() != before.content_identity() {
        return Err(refuse("FRESH_BYTES"));
    }
    Ok(FileEntry { path: c.path.clone(), sha256, size: c.meta.size() })
}

/// Phase 2 for all candidates, in their (byte-sorted) order.
pub fn hash_candidates(tree: BorrowedFd<'_>, proc: &ProcAnchor, cands: &[Candidate]) -> Result<Vec<FileEntry>> {
    let mut buf = vec![0u8; HASH_BUFFER_BYTES];
    cands.iter().map(|c| hash_one(tree, proc, c, &mut buf)).collect()
}

fn portable_digest(profile: TreeProfile, entries: &[FileEntry]) -> Result<String> {
    fingerprint::digest(profile, entries).map_err(|e| refuse(e.code))
}

/// The live A2.1 fingerprint of a root reached by the §5.5 walk (dR).
/// `proc` is the verified N1 procfs anchor.
pub fn fingerprint_playwright_root(root: BorrowedFd<'_>, proc: &ProcAnchor) -> Result<(Vec<FileEntry>, String)> {
    let cands = walk_playwright_root(root)?;
    let entries = hash_candidates(root, proc, &cands)?;
    let d = portable_digest(TreeProfile::PlaywrightRoot, &entries)?;
    Ok((entries, d))
}

/// A2.2 broker side: the live fingerprint of dR equals the enrolled digest.
pub fn verify_root_fingerprint(root: BorrowedFd<'_>, proc: &ProcAnchor, enrolled_digest: &str) -> Result<Vec<FileEntry>> {
    let (entries, d) = fingerprint_playwright_root(root, proc)?;
    if d != enrolled_digest {
        return Err(refuse("FINGERPRINT_MISMATCH"));
    }
    Ok(entries)
}

/// The live A2.3 browser-tree digest of the directory at `path` (opened from
/// `/` with no symlink component). `proc` is the verified N1 procfs anchor.
pub fn fingerprint_browser_tree_at(path: &str, proc: &ProcAnchor) -> Result<(Vec<FileEntry>, String)> {
    let (top, _) = open_abs_dir(K, path)?;
    let cands = walk_browser_tree(top.as_fd())?;
    let entries = hash_candidates(top.as_fd(), proc, &cands)?;
    let d = portable_digest(TreeProfile::BrowserTree, &entries)?;
    Ok((entries, d))
}

/// A2.3: the live browser-tree digest of `browser_path` equals the enrolled
/// `browserSha256`.
pub fn verify_browser_tree(browser_path: &str, proc: &ProcAnchor, browser_sha256: &str) -> Result<Vec<FileEntry>> {
    let (entries, d) = fingerprint_browser_tree_at(browser_path, proc)?;
    if d != browser_sha256 {
        return Err(refuse("BROWSER_TREE_MISMATCH"));
    }
    Ok(entries)
}
