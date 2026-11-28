//! Closed, input-free refusals.
//!
//! Every check in this crate either returns its facts or one
//! [`Ineligible`] refusal. OD-06 maps every failure of these checks to
//! REFUSED/INELIGIBLE (exit 5) before reservation: §5.5 ("any failure is a
//! violation", fail closed), §5.6.1 N6, §5.6.2 F4, §5.6.3 W6 and amendment
//! A2.1 (the broker returns INELIGIBLE 5). A missing kernel primitive or a
//! permission failure is the same refusal, never a fallback. The P1S
//! re-run maps the same refusal to PRESUBMIT_FAILURE in the integration
//! layer (WP4), which is not part of this crate.

#![forbid(unsafe_code)]

use crate::sys::{Errno, ErrnoKind};
use core::fmt;

/// The contract clause a refusal belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    /// OD-06 §5.5 M1: workspace anchor identity, owner and mode.
    M1,
    /// OD-06 §5.5 M2: root path strictly beneath W.
    M2,
    /// OD-06 §5.5 M3: no-follow, no-cross-mount walk W to R; R not a mount root.
    M3,
    /// OD-06 §5.5 M4: live root dev/ino equal enrollment; R dev equals W dev.
    M4,
    /// OD-06 §5.5 overlap rules 1–3.
    Overlap,
    /// OD-06 §4.2 and §8.1 item 6, Stage 4 root-identity-v1 of the live root
    /// (D-04b, WP3-B B7A).
    RootIdentity,
    /// OD-06 §5.6.1 N1 (procfs anchor and PID namespace part).
    N1,
    /// OD-06 §5.6.1 N2: mount namespace equality.
    N2,
    /// OD-06 §5.6.1 N3: cgroup namespace equality.
    N3,
    /// OD-06 §5.6.1 N5: cgroup2 anchor.
    N5,
    /// OD-06 §5.6.2 F1: workspace and root filesystem type.
    F1,
    /// OD-06 §5.6.2 F2: controller state filesystem type.
    F2,
    /// OD-06 §5.6.3 W1: B identity and mount table.
    W1,
    /// OD-06 §5.6.3 W2: B filesystem type.
    W2,
    /// OD-06 §5.6.3 W3: B size bound or free space.
    W3,
    /// OD-06 §5.6.3 W4: B mount options.
    W4,
    /// OD-06 §5.6.3 W5: B ownership and purpose (structural part).
    W5,
    /// OD-06 §8.2 and amendment A2.1/A2.3: the D-01 live fingerprint walk.
    Walk,
}

/// A fixed-code INELIGIBLE refusal. `code` is a static identifier; `errno`
/// is the kernel error that caused it, when there was one. No path, name or
/// other input byte is carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ineligible {
    /// Contract clause.
    pub check: Check,
    /// Stable code such as `MOUNT_CROSSING`.
    pub code: &'static str,
    /// Underlying `errno`, if any.
    pub errno: Option<i32>,
}

impl Ineligible {
    /// A refusal without an `errno`.
    pub const fn new(check: Check, code: &'static str) -> Self {
        Ineligible { check, code, errno: None }
    }

    /// A refusal caused by a failed kernel call. The code comes from the
    /// errno class: a permission failure is `PERMISSION`, a missing primitive
    /// `PRIMITIVE_MISSING`, a symlink `SYMLINK`, a mount crossing
    /// `MOUNT_CROSSING`; all are INELIGIBLE with no fallback.
    pub fn from_errno(check: Check, e: Errno) -> Self {
        let code = match e.kind() {
            ErrnoKind::Permission => "PERMISSION",
            ErrnoKind::PrimitiveMissing => "PRIMITIVE_MISSING",
            ErrnoKind::Symlink => "SYMLINK",
            ErrnoKind::MountCrossing => "MOUNT_CROSSING",
            ErrnoKind::NotFound => "NOT_FOUND",
            ErrnoKind::NotDirectory => "NOT_DIRECTORY",
            ErrnoKind::Other => "IO",
        };
        Ineligible { check, code, errno: Some(e.0) }
    }
}

impl fmt::Display for Ineligible {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "INELIGIBLE {:?}: {}", self.check, self.code)?;
        if let Some(e) = self.errno {
            write!(f, " (errno {e})")?;
        }
        Ok(())
    }
}

impl std::error::Error for Ineligible {}

/// Result alias: facts or an INELIGIBLE refusal.
pub type Result<T> = core::result::Result<T, Ineligible>;
