//! Synthetic observations and their non-authoritative results (WP3-B B5).
//!
//! The B5 checks in [`crate::caller`] and [`crate::integrity`] take
//! *observations* as plain data and compare them with the enrolled policy.
//! This crate cannot obtain a trusted runtime fact. Kernel-stamped peer
//! credentials, a live pidfd, the owner and mode of an opened artifact, or
//! the digest of the installed broker are all produced by the runtime layer
//! (the D-02 runtime part, WP4), which is not part of this crate. Every
//! observation therefore carries [`Provenance::Synthetic`], the only
//! provenance this crate can express.
//!
//! A successful check returns [`SyntheticConsistency`]. It says only that
//! the given data is consistent with the policy. It is **not** an
//! authentication status, grants no execution or other authority, carries no
//! data, and no function of this crate accepts it as input.

#![forbid(unsafe_code)]

/// Where an observation came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provenance {
    /// Supplied as data to a portable check (tests, fixtures, or values
    /// under review). Never a trusted runtime fact.
    Synthetic,
}

/// The outcome of a data-only policy consistency check: the synthetic
/// observations are consistent with the enrolled policy. Not an
/// authentication status; grants no authority (AC-B5-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub struct SyntheticConsistency {
    _private: (),
}

impl SyntheticConsistency {
    pub(crate) const fn new() -> Self {
        SyntheticConsistency { _private: () }
    }
}
