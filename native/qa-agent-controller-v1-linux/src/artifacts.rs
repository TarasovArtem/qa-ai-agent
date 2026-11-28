//! OD-06 §5.2 artifact metadata observation (WP3-B B7B; G3 partial).
//!
//! A development observer for the §5.2 controller components. For each
//! component it records only `statx` metadata:
//! - the entry's own type, owner, group and permission bits, taken with a
//!   no-follow `statx` beneath its parent directory descriptor;
//! - the owner and permission bits of every directory on the no-symlink walk
//!   from `/` to that parent (protected ancestors).
//!
//! It never opens a component for reading, never lists a directory, never
//! reads an extended attribute and never reads anything inside the
//! controller state location (metadata-only boundary, C-5).
//!
//! The policy decision is the unchanged B5 [`integrity::check_artifacts`]
//! over the [`integrity::ARTIFACT_RULES`] table. Properties this slice does
//! not observe stay `None`, so their rows refuse (`INTEGRITY_OBSERVATION_MISSING`):
//! - the file capability (C-3, deferred);
//! - protected libraries (NA-3, lifetime-wide trusted loading);
//! - the invocation rule, which OD-06 gives no fixed location.
//!
//! Observations are held in [`DevelopmentArtifactObservation`], a Linux-side
//! type distinct from trusted runtime facts (C-1b). The portable crate is
//! unchanged, so its input carries the portable crate's only provenance
//! label, and its result is the non-authoritative `SyntheticConsistency`.
//! Nothing here is authentication, integrity acceptance for execution, or
//! execution authority. Placement in C1a/R1a is WP4.

#![forbid(unsafe_code)]

use crate::fsx::{meta_at, open_abs_dir_with_ancestors, Meta};
use crate::refusal::{Check, Ineligible};
use crate::sys::ftype;
use qa_agent_controller_v1::error::Result as PortableResult;
use qa_agent_controller_v1::grammar;
use qa_agent_controller_v1::integrity::{self, ArtifactComponent, ArtifactObservation, ObservedKind};
use qa_agent_controller_v1::observation::{Provenance, SyntheticConsistency};
use std::os::fd::AsFd;

/// Internal tag for the descriptor helpers. Their refusals never surface as
/// a decision: a failed observation leaves the field unobserved, and the B5
/// rule refuses it.
const K: Check = Check::F2;

/// A development observation of one §5.2 component (C-1b).
///
/// Distinct from any trusted runtime fact: it records what an unprivileged
/// development observer saw at one location, carries no authority, and its
/// fields can be read but not constructed outside this module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevelopmentArtifactObservation {
    component: ArtifactComponent,
    location: Option<String>,
    unavailable: Option<&'static str>,
    observation: ArtifactObservation,
}

impl DevelopmentArtifactObservation {
    /// The §5.2 component.
    pub fn component(&self) -> ArtifactComponent {
        self.component
    }

    /// The location observed, if any (`None` for the invocation rule).
    pub fn location(&self) -> Option<&str> {
        self.location.as_deref()
    }

    /// The fixed, input-free code of why the observation is incomplete, if
    /// it is (for example `SYMLINK`, `NOT_FOUND`, `NO_FIXED_LOCATION`).
    pub fn unavailable(&self) -> Option<&'static str> {
        self.unavailable
    }

    /// The input for the unchanged B5 rules. Unobserved properties are
    /// `None`.
    pub fn portable_input(&self) -> ArtifactObservation {
        self.observation
    }
}

fn unobserved(component: ArtifactComponent) -> ArtifactObservation {
    ArtifactObservation {
        provenance: Provenance::Synthetic,
        component,
        kind: None,
        uid: None,
        gid: None,
        mode: None,
        // C-3 deferred: never observed in this slice.
        file_capability: None,
        protected_ancestors: None,
        // NA-3: never observed in this slice.
        protected_libraries: None,
    }
}

fn kind_of(m: &Meta) -> ObservedKind {
    match m.file_type() {
        ftype::REG => ObservedKind::Regular,
        ftype::DIR => ObservedKind::Directory,
        ftype::LNK => ObservedKind::Symlink,
        _ => ObservedKind::Other,
    }
}

/// The protected-ancestor reading recorded for review (I-B7B-1): every
/// directory from `/` to the parent is owned by root and not writable by
/// group or others. Anchor: OD-06 §8.2 "Native/Node/broker ancestors
/// root-owned/non-writable"; §5.2 "protected ancestors".
pub fn ancestors_protected(ancestors: &[Meta]) -> bool {
    !ancestors.is_empty() && ancestors.iter().all(|m| m.uid() == 0 && m.perm() & 0o022 == 0)
}

/// Splits a canonical absolute path into its parent directory and final name.
fn parent_and_name(path: &str) -> Option<(&str, &str)> {
    if !grammar::is_canonical_absolute_path(path) || path == "/" {
        return None;
    }
    let cut = path.rfind('/')?;
    let parent = if cut == 0 { "/" } else { &path[..cut] };
    Some((parent, &path[cut + 1..]))
}

/// Observes one component at `location` (the production entry passes the
/// §5.2 fixed path; tests pass fixtures and read-only stand-ins).
pub fn observe_component_at(component: ArtifactComponent, location: &str) -> DevelopmentArtifactObservation {
    let mut obs = unobserved(component);
    let mut unavailable = None;
    match parent_and_name(location) {
        None => unavailable = Some("PATH_NOT_CANONICAL"),
        Some((parent, name)) => match open_abs_dir_with_ancestors(K, parent) {
            Err(e) => unavailable = Some(e.code),
            Ok((dir, ancestors)) => {
                obs.protected_ancestors = Some(ancestors_protected(&ancestors));
                match meta_at(K, dir.as_fd(), name) {
                    Err(Ineligible { code, .. }) => unavailable = Some(code),
                    Ok(m) => {
                        obs.kind = Some(kind_of(&m));
                        obs.uid = Some(m.uid());
                        obs.gid = Some(m.gid());
                        obs.mode = Some(m.perm());
                    }
                }
            }
        },
    }
    DevelopmentArtifactObservation {
        component,
        location: Some(location.to_owned()),
        unavailable,
        observation: obs,
    }
}

/// Observes every §5.2 component at its fixed location. A component without
/// a fixed location (the invocation rule) stays unobserved.
pub fn observe_fixed_artifacts() -> Vec<DevelopmentArtifactObservation> {
    integrity::ARTIFACT_RULES
        .iter()
        .map(|rule| match rule.path {
            Some(p) => observe_component_at(rule.component, p),
            None => DevelopmentArtifactObservation {
                component: rule.component,
                location: None,
                unavailable: Some("NO_FIXED_LOCATION"),
                observation: unobserved(rule.component),
            },
        })
        .collect()
}

/// Applies the unchanged B5 §5.2 rules to development observations. The
/// result is non-authoritative.
pub fn check_development_observations(observations: &[DevelopmentArtifactObservation]) -> PortableResult<SyntheticConsistency> {
    let inputs: Vec<ArtifactObservation> = observations.iter().map(DevelopmentArtifactObservation::portable_input).collect();
    integrity::check_artifacts(&inputs)
}
