//! C1a artifact/config integrity observation model (B5-01) and integrity
//! policy consistency checks (B5-03). Data only.
//!
//! - [`check_artifacts`]: synthetic owner, mode and type observations of the
//!   OD-06 §5.2 controller components against the §5.2 table
//!   ([`ARTIFACT_RULES`]). Under OD-06 §4.3 item 1 this artifact/config
//!   integrity belongs to the C1a gate.
//! - [`check_broker_self_digest`]: the OD-06 §5.4 rule "brokerSha256 equals
//!   the digest the broker computes over its own fixed installed artifact",
//!   over a synthetic observed digest.
//! - [`check_c1a`]: the data-only C1a composition: artifact integrity first,
//!   then the A3.2 caller checks ([`crate::caller`]) against the enrolled
//!   caller of the existing B1 [`Enrollment`] model (B5-04).
//! - [`check_compatibility_integrity`]: the §5.4 data agreements of the
//!   existing B1 model ([`compatibility::check_enrollment_binding`]) plus the
//!   broker self-digest.
//!
//! Every observed field is optional; a missing one refuses
//! (`INTEGRITY_OBSERVATION_MISSING`), never passes. A pass is
//! [`SyntheticConsistency`] and grants no authority.
//!
//! Not here:
//! - reading any file, digesting the broker, or observing owners and modes
//!   (D-02 runtime part, WP4);
//! - the §5.2 journal, claim and tombstone files (protected store, WP4);
//! - B and `B/workloads` (OD-06 §5.6.3 W1–W5, WP3-B B4);
//! - the state location's filesystem type (F2, B4);
//! - the exact sudoers rule text and the effective policy (A3.3
//!   qualification);
//! - the comparison of live host builds with the qualification (§5.4 C7;
//!   runtime).

#![forbid(unsafe_code)]

use crate::caller::{self, CallerObservation};
use crate::compatibility::{self, CompatibilityRecord};
use crate::digest::is_h;
use crate::enrollment::Enrollment;
use crate::error::{Error, ErrorKind, Result};
use crate::observation::{Provenance, SyntheticConsistency};

const K: ErrorKind = ErrorKind::Integrity;

const fn err(code: &'static str) -> Error {
    Error::new(K, code)
}

const MISSING: Error = err("INTEGRITY_OBSERVATION_MISSING");

/// A controller component of the OD-06 §5.2 table that C1a checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactComponent {
    /// The broker executable.
    Broker,
    /// The configuration directory.
    ConfigDir,
    /// `enrollment.json`.
    Enrollment,
    /// The compatibility record directory.
    CompatibilityDir,
    /// `compatibility.json`, the §5.4 record.
    CompatibilityRecord,
    /// The exact invocation rule file in the privilege helper's drop-in
    /// directory (§5.1, A3.3).
    InvocationRule,
    /// The controller durable-state directory.
    StateDir,
}

/// Observed file type class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservedKind {
    /// Regular file.
    Regular,
    /// Directory.
    Directory,
    /// Symbolic link.
    Symlink,
    /// Any other type.
    Other,
}

/// One synthetic observation of a §5.2 component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArtifactObservation {
    /// Always [`Provenance::Synthetic`] in this crate.
    pub provenance: Provenance,
    /// The component observed.
    pub component: ArtifactComponent,
    /// File type class.
    pub kind: Option<ObservedKind>,
    /// Owner uid.
    pub uid: Option<u32>,
    /// Owner gid.
    pub gid: Option<u32>,
    /// Permission bits including the set-id and sticky bits (`st_mode & 0o7777`).
    pub mode: Option<u32>,
    /// The file carries a file capability.
    pub file_capability: Option<bool>,
    /// Every ancestor (or, for the invocation rule, the parent) is
    /// root-owned and not writable by others.
    pub protected_ancestors: Option<bool>,
    /// The libraries the broker loads are protected.
    pub protected_libraries: Option<bool>,
}

/// The §5.2 requirement for one component. `None` means the row does not
/// constrain that property.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArtifactRule {
    /// The component.
    pub component: ArtifactComponent,
    /// Its fixed path, where §5.2 names one.
    pub path: Option<&'static str>,
    /// Required type.
    pub kind: Option<ObservedKind>,
    /// Required permission bits, exactly (owner is always root:root).
    pub mode: u32,
    /// No file capability required.
    pub no_file_capability: bool,
    /// Protected ancestors (or parent) required.
    pub protected_ancestors: bool,
    /// Protected libraries required.
    pub protected_libraries: bool,
}

/// The OD-06 §5.2 table rows C1a checks, in table order. Every component is
/// root:root.
pub const ARTIFACT_RULES: [ArtifactRule; 7] = [
    // "Broker | root:root 0755, regular/non-symlink/no setuid or file
    // capability, protected ancestors/libraries"
    ArtifactRule {
        component: ArtifactComponent::Broker,
        path: Some("/usr/local/libexec/qa-agent-controller-v1"),
        kind: Some(ObservedKind::Regular),
        mode: 0o755,
        no_file_capability: true,
        protected_ancestors: true,
        protected_libraries: true,
    },
    // "/etc/qa-agent-controller-v1 / enrollment.json | root:root 0700 / 0600"
    ArtifactRule {
        component: ArtifactComponent::ConfigDir,
        path: Some("/etc/qa-agent-controller-v1"),
        kind: Some(ObservedKind::Directory),
        mode: 0o700,
        no_file_capability: false,
        protected_ancestors: false,
        protected_libraries: false,
    },
    ArtifactRule {
        component: ArtifactComponent::Enrollment,
        path: Some("/etc/qa-agent-controller-v1/enrollment.json"),
        kind: Some(ObservedKind::Regular),
        mode: 0o600,
        no_file_capability: false,
        protected_ancestors: false,
        protected_libraries: false,
    },
    // "/usr/local/share/qa-agent-controller-v1 / compatibility.json |
    // root:root 0755 / 0644, regular/non-symlink, protected ancestors"
    ArtifactRule {
        component: ArtifactComponent::CompatibilityDir,
        path: Some("/usr/local/share/qa-agent-controller-v1"),
        kind: Some(ObservedKind::Directory),
        mode: 0o755,
        no_file_capability: false,
        protected_ancestors: false,
        protected_libraries: false,
    },
    ArtifactRule {
        component: ArtifactComponent::CompatibilityRecord,
        path: Some("/usr/local/share/qa-agent-controller-v1/compatibility.json"),
        kind: Some(ObservedKind::Regular),
        mode: 0o644,
        no_file_capability: false,
        protected_ancestors: true,
        protected_libraries: false,
    },
    // "exact rule | root:root 0440, protected parent" (file name not fixed
    // by OD-06)
    ArtifactRule {
        component: ArtifactComponent::InvocationRule,
        path: None,
        kind: None,
        mode: 0o440,
        no_file_capability: false,
        protected_ancestors: true,
        protected_libraries: false,
    },
    // "/var/lib/qa-agent-controller-v1 | root:root 0700"
    ArtifactRule {
        component: ArtifactComponent::StateDir,
        path: Some("/var/lib/qa-agent-controller-v1"),
        kind: Some(ObservedKind::Directory),
        mode: 0o700,
        no_file_capability: false,
        protected_ancestors: false,
        protected_libraries: false,
    },
];

fn check_rule(rule: &ArtifactRule, obs: &ArtifactObservation) -> Result<()> {
    match obs.provenance {
        Provenance::Synthetic => {}
    }
    if let Some(kind) = rule.kind {
        if obs.kind.ok_or(MISSING)? != kind {
            return Err(err("INTEGRITY_TYPE"));
        }
    }
    if obs.uid.ok_or(MISSING)? != 0 || obs.gid.ok_or(MISSING)? != 0 {
        return Err(err("INTEGRITY_OWNER"));
    }
    if obs.mode.ok_or(MISSING)? != rule.mode {
        return Err(err("INTEGRITY_MODE"));
    }
    if rule.no_file_capability && obs.file_capability.ok_or(MISSING)? {
        return Err(err("INTEGRITY_FILE_CAPABILITY"));
    }
    if rule.protected_ancestors && !obs.protected_ancestors.ok_or(MISSING)? {
        return Err(err("INTEGRITY_ANCESTORS"));
    }
    if rule.protected_libraries && !obs.protected_libraries.ok_or(MISSING)? {
        return Err(err("INTEGRITY_LIBRARIES"));
    }
    Ok(())
}

/// Checks exactly one observation per [`ARTIFACT_RULES`] row, in table
/// order. A missing or duplicated component refuses.
pub fn check_artifacts(observations: &[ArtifactObservation]) -> Result<SyntheticConsistency> {
    for rule in &ARTIFACT_RULES {
        let mut matching = observations.iter().filter(|o| o.component == rule.component);
        let obs = matching.next().ok_or(MISSING)?;
        if matching.next().is_some() {
            return Err(err("INTEGRITY_DUPLICATE_OBSERVATION"));
        }
        check_rule(rule, obs)?;
    }
    Ok(SyntheticConsistency::new())
}

/// §5.4: the record `brokerSha256` equals the observed digest of the
/// installed broker artifact.
pub fn check_broker_self_digest(record: &CompatibilityRecord, observed_sha256: &str) -> Result<SyntheticConsistency> {
    if !is_h(observed_sha256) {
        return Err(err("INTEGRITY_BROKER_DIGEST_FORMAT"));
    }
    if observed_sha256 != record.broker_sha256 {
        return Err(err("INTEGRITY_BROKER_DIGEST"));
    }
    Ok(SyntheticConsistency::new())
}

/// The data-only C1a gate: §5.2 artifact integrity first, then the A3.2
/// caller checks against the enrolled caller. The first failure refuses.
pub fn check_c1a(
    artifacts: &[ArtifactObservation],
    enrollment: &Enrollment,
    caller_observation: &CallerObservation,
) -> Result<SyntheticConsistency> {
    let SyntheticConsistency { .. } = check_artifacts(artifacts)?;
    caller::check_caller(caller_observation, &enrollment.caller)
}

/// §5.4 data agreements: the existing B1 enrollment/record binding
/// (`compatibilityDigest` and `profileDigest`), then the broker self-digest.
pub fn check_compatibility_integrity(
    enrollment: &Enrollment,
    record: &CompatibilityRecord,
    observed_broker_sha256: &str,
) -> Result<SyntheticConsistency> {
    compatibility::check_enrollment_binding(enrollment, record)?;
    check_broker_self_digest(record, observed_broker_sha256)
}
