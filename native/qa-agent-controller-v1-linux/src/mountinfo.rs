//! Strict `/proc/<pid>/mountinfo` parser and the W1 mount-table rule
//! (OD-06 §5.6.3 W1: exactly one mount of B's filesystem, with root `/` and
//! mount point B; no bind or subtree alias, not exposed at another path).
//!
//! Pure functions over bytes; unit-testable without privilege. The parser
//! refuses anything outside the documented line format (proc(5)):
//!
//! `ID PARENT MAJOR:MINOR ROOT MOUNT_POINT OPTIONS [OPTIONAL...] - FSTYPE SOURCE SUPER_OPTIONS`
//!
//! Fields are separated by exactly one space; `ROOT` and `MOUNT_POINT` use
//! the kernel's `\NNN` octal escapes for space, tab, newline and backslash.

#![forbid(unsafe_code)]

/// Bound on the mountinfo bytes read for W1. A larger table is refused
/// (resource bound; see `B4-EVIDENCE.md` interpretation I-B4-3).
pub const MAX_MOUNTINFO_BYTES: usize = 1_048_576;

/// One parsed mountinfo line (the fields W1 needs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountEntry {
    /// Device major number of the mounted filesystem.
    pub major: u32,
    /// Device minor number.
    pub minor: u32,
    /// Root of the mount within its filesystem, unescaped.
    pub root: Vec<u8>,
    /// Mount point, unescaped.
    pub mount_point: Vec<u8>,
}

/// A parse or rule failure (fixed code).
pub type Code = &'static str;

fn decimal<T: core::str::FromStr>(b: &[u8]) -> Result<T, Code> {
    if b.is_empty() || !b.iter().all(u8::is_ascii_digit) || (b.len() > 1 && b[0] == b'0') {
        return Err("MOUNTINFO_MALFORMED");
    }
    core::str::from_utf8(b).ok().and_then(|s| s.parse().ok()).ok_or("MOUNTINFO_MALFORMED")
}

/// Undoes the kernel's octal escaping; any other backslash use is refused.
pub fn unescape(b: &[u8]) -> Result<Vec<u8>, Code> {
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' {
            out.push(b[i]);
            i += 1;
            continue;
        }
        let d = b.get(i + 1..i + 4).ok_or("MOUNTINFO_BAD_ESCAPE")?;
        if !d.iter().all(|c| (b'0'..=b'7').contains(c)) {
            return Err("MOUNTINFO_BAD_ESCAPE");
        }
        let v = u32::from(d[0] - b'0') * 64 + u32::from(d[1] - b'0') * 8 + u32::from(d[2] - b'0');
        out.push(u8::try_from(v).map_err(|_| "MOUNTINFO_BAD_ESCAPE")?);
        i += 4;
    }
    Ok(out)
}

fn parse_line(line: &[u8]) -> Result<MountEntry, Code> {
    let f: Vec<&[u8]> = line.split(|c| *c == b' ').collect();
    if f.len() < 10 || f.iter().any(|x| x.is_empty()) {
        return Err("MOUNTINFO_MALFORMED");
    }
    let sep = f.iter().position(|x| *x == b"-").ok_or("MOUNTINFO_MALFORMED")?;
    if sep < 6 || f.len() != sep + 4 {
        return Err("MOUNTINFO_MALFORMED");
    }
    let _id: u64 = decimal(f[0])?;
    let _parent: u64 = decimal(f[1])?;
    let colon = f[2].iter().position(|c| *c == b':').ok_or("MOUNTINFO_MALFORMED")?;
    let major: u32 = decimal(&f[2][..colon])?;
    let minor: u32 = decimal(&f[2][colon + 1..])?;
    let root = unescape(f[3])?;
    let mount_point = unescape(f[4])?;
    if !root.starts_with(b"/") || !mount_point.starts_with(b"/") {
        return Err("MOUNTINFO_MALFORMED");
    }
    Ok(MountEntry { major, minor, root, mount_point })
}

/// Parses a whole mountinfo table. Every line, including the last, must end
/// with a newline; an empty table is refused.
pub fn parse(text: &[u8]) -> Result<Vec<MountEntry>, Code> {
    if text.is_empty() || text.len() > MAX_MOUNTINFO_BYTES || text.last() != Some(&b'\n') {
        return Err("MOUNTINFO_MALFORMED");
    }
    text[..text.len() - 1].split(|c| *c == b'\n').map(parse_line).collect()
}

/// W1 mount-table rule for B's device `major:minor` and mount point `b`.
pub fn check_single_mount(entries: &[MountEntry], major: u32, minor: u32, b: &[u8]) -> Result<(), Code> {
    let mut hits = entries.iter().filter(|e| e.major == major && e.minor == minor);
    let first = hits.next().ok_or("MOUNT_NOT_FOUND")?;
    if hits.next().is_some() {
        return Err("MOUNT_ALIAS");
    }
    if first.root != b"/" {
        return Err("MOUNT_ROOT_NOT_SLASH");
    }
    if first.mount_point != b {
        return Err("MOUNT_POINT_MISMATCH");
    }
    Ok(())
}
