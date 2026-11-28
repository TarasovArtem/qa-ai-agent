//! QA Agent controller broker v1 — Linux live checks (R1 Stage 5 WP3-B B4).
//!
//! The live, Linux-facing checks the portable crate
//! `qa-agent-controller-v1` cannot perform (B4 design record C1, PD-B4-1
//! revised):
//! - [`walk`]: D-01, the live `od06-files-v1` walk of an enrolled
//!   Playwright root (A2.1) and of the qualified browser tree (A2.3), with
//!   streaming hashing;
//! - [`roots`]: OD-06 §5.5 M1–M4, overlap rules 1–3 against live
//!   identities, and the canonical comparison procedure;
//! - [`hostns`]: §5.6.1 N1 (procfs anchor and PID-namespace part), N2, N3
//!   and the N5 cgroup2 anchor;
//! - [`storage`]: §5.6.2 F1 and F2, §5.6.3 W1–W4, the W3 size bound and free
//!   space, and the W5 structural part;
//! - [`mountinfo`]: the strict mount-table parser W1 uses.
//!
//! Every check returns its facts or one INELIGIBLE [`refusal::Ineligible`];
//! a missing kernel primitive or a permission failure refuses, with no
//! fallback. The portable crate is reused through its public API and never
//! re-implemented.
//!
//! This crate is a library with no binary and no execution capability. It
//! spawns no process, calls neither systemd nor D-Bus, and never calls
//! setns, unshare, chroot, pivot_root, mount or any credential or
//! capability change. Only [`sys`] contains `unsafe` code; every other
//! module forbids it. Execute stays DISABLED; see `B4-EVIDENCE.md`.

#![deny(missing_docs, rust_2018_idioms, unsafe_code)]

#[cfg(not(target_os = "linux"))]
compile_error!("qa-agent-controller-v1-linux builds only for target_os = \"linux\"");

pub mod artifacts;
pub mod fsx;
pub mod hostns;
pub mod mountinfo;
pub mod refusal;
pub mod roots;
pub mod storage;
#[allow(unsafe_code)]
pub mod sys;
pub mod walk;
