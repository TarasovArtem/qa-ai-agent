//! WP3-B B7B: §5.2 artifact metadata observation (development; G3 partial).
//! Unprivileged: refusal cases use runner-owned scratch fixtures; positive
//! metadata uses read-only root-owned host objects as stand-ins. Metadata
//! only; nothing is read, listed or attribute-read.

mod common;

use common::*;
use qa_agent_controller_v1::error::ErrorKind;
use qa_agent_controller_v1::integrity::{ArtifactComponent, ArtifactObservation, ObservedKind, ARTIFACT_RULES};
use qa_agent_controller_v1::observation::Provenance;
use qa_agent_controller_v1_linux::artifacts::{self, DevelopmentArtifactObservation};
use qa_agent_controller_v1_linux::fsx::Meta;
use qa_agent_controller_v1_linux::refusal::Check;
use qa_agent_controller_v1_linux::sys::Statx;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;

/// A synthetic, policy-consistent B5 input for `component` (the B5 test
/// approach), used to isolate the one row under observation.
fn synthetic_good(component: ArtifactComponent) -> ArtifactObservation {
    let rule = ARTIFACT_RULES.iter().find(|r| r.component == component).unwrap();
    ArtifactObservation {
        provenance: Provenance::Synthetic,
        component,
        kind: Some(rule.kind.unwrap_or(ObservedKind::Regular)),
        uid: Some(0),
        gid: Some(0),
        mode: Some(rule.mode),
        file_capability: Some(false),
        protected_ancestors: Some(true),
        protected_libraries: Some(true),
    }
}

/// B5 verdict with `observed` as the only real row; every other row synthetic-good.
fn verdict_with(observed: &DevelopmentArtifactObservation) -> Result<(), (ErrorKind, &'static str)> {
    let inputs: Vec<ArtifactObservation> = ARTIFACT_RULES
        .iter()
        .map(|r| if r.component == observed.component() { observed.portable_input() } else { synthetic_good(r.component) })
        .collect();
    qa_agent_controller_v1::integrity::check_artifacts(&inputs).map(|_| ()).map_err(|e| (e.kind, e.code))
}

const MISSING: (ErrorKind, &str) = (ErrorKind::Integrity, "INTEGRITY_OBSERVATION_MISSING");

#[test]
fn observer_records_only_statx_metadata() {
    let base = scratch("art-meta");
    let f = base.join("enrollment.json");
    std::fs::write(&f, b"{}").unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o640)).unwrap();
    let o = artifacts::observe_component_at(ArtifactComponent::Enrollment, s(&f));
    let md = std::fs::symlink_metadata(&f).unwrap();
    let p = o.portable_input();
    assert_eq!(o.unavailable(), None);
    assert_eq!(o.location(), Some(s(&f)));
    assert_eq!(p.kind, Some(ObservedKind::Regular));
    assert_eq!((p.uid, p.gid, p.mode), (Some(md.uid()), Some(md.gid()), Some(md.mode() & 0o7777)));
    // A runner-owned ancestor chain is not protected.
    assert_eq!(p.protected_ancestors, Some(false));
    // C-3 deferred and NA-3: never observed.
    assert_eq!((p.file_capability, p.protected_libraries), (None, None));
    assert_eq!(p.provenance, Provenance::Synthetic);
}

#[test]
fn refusals_for_runner_owned_symlinked_mistyped_and_missing_components() {
    let base = scratch("art-neg");
    std::fs::write(base.join("broker"), b"x").unwrap();
    std::fs::create_dir(base.join("dir")).unwrap();
    std::os::unix::fs::symlink("broker", base.join("link")).unwrap();
    std::os::unix::fs::symlink(&base, base.join("dirlink")).unwrap();
    let obs = |name: &str| artifacts::observe_component_at(ArtifactComponent::Broker, &format!("{}/{name}", s(&base)));
    // Runner-owned file: owner refuses.
    assert_eq!(verdict_with(&obs("broker")), Err((ErrorKind::Integrity, "INTEGRITY_OWNER")));
    // Symlink as the entry, and a directory where a regular file is required.
    assert_eq!(obs("link").portable_input().kind, Some(ObservedKind::Symlink));
    assert_eq!(verdict_with(&obs("link")), Err((ErrorKind::Integrity, "INTEGRITY_TYPE")));
    assert_eq!(verdict_with(&obs("dir")), Err((ErrorKind::Integrity, "INTEGRITY_TYPE")));
    // Missing entry, a symlink in the ancestor walk, a non-canonical path.
    let missing = obs("absent");
    assert_eq!(missing.unavailable(), Some("NOT_FOUND"));
    assert_eq!(verdict_with(&missing), Err(MISSING));
    let via_link = artifacts::observe_component_at(ArtifactComponent::Broker, &format!("{}/dirlink/broker", s(&base)));
    assert_eq!(via_link.unavailable(), Some("SYMLINK"));
    assert_eq!(verdict_with(&via_link), Err(MISSING));
    let bad = artifacts::observe_component_at(ArtifactComponent::Broker, "/usr/../usr/bin/env");
    assert_eq!(bad.unavailable(), Some("PATH_NOT_CANONICAL"));
    assert_eq!(verdict_with(&bad), Err(MISSING));
}

#[test]
fn root_owned_stand_ins_pass_or_refuse_by_the_unchanged_b5_rules() {
    // Positive metadata from read-only root-owned host objects.
    let record = artifacts::observe_component_at(ArtifactComponent::CompatibilityRecord, "/etc/passwd");
    let p = record.portable_input();
    assert_eq!((p.kind, p.uid, p.gid, p.mode), (Some(ObservedKind::Regular), Some(0), Some(0), Some(0o644)));
    assert_eq!(p.protected_ancestors, Some(true));
    assert_eq!(verdict_with(&record), Ok(()));
    assert_eq!(verdict_with(&artifacts::observe_component_at(ArtifactComponent::ConfigDir, "/root")), Ok(()));
    assert_eq!(verdict_with(&artifacts::observe_component_at(ArtifactComponent::CompatibilityDir, "/usr/bin")), Ok(()));
    // Wrong exact mode for the row.
    let wrong_mode = artifacts::observe_component_at(ArtifactComponent::Enrollment, "/etc/passwd");
    assert_eq!(verdict_with(&wrong_mode), Err((ErrorKind::Integrity, "INTEGRITY_MODE")));
    let state_mode = artifacts::observe_component_at(ArtifactComponent::StateDir, "/usr/bin");
    assert_eq!(verdict_with(&state_mode), Err((ErrorKind::Integrity, "INTEGRITY_MODE")));
}

#[test]
fn broker_row_refuses_while_file_capability_is_deferred() {
    // AC-B7B-06: a root-owned 0755 regular stand-in passes type, owner, mode
    // and ancestors, and still refuses because C-3 is deferred. The stand-in
    // is the first candidate that is a regular, non-symlink, root:root 0755
    // file on this host (read-only metadata selection).
    let candidates = ["/usr/bin/env", "/usr/bin/bash", "/bin/bash", "/usr/bin/dpkg", "/usr/bin/perl", "/usr/bin/python3"];
    let stand_in = candidates
        .iter()
        .find(|p| {
            std::fs::symlink_metadata(p)
                .map(|m| m.file_type().is_file() && m.uid() == 0 && m.gid() == 0 && m.mode() & 0o7777 == 0o755)
                .unwrap_or(false)
        })
        .expect("a root-owned 0755 regular executable");
    println!("broker stand-in: {stand_in}");
    let env = artifacts::observe_component_at(ArtifactComponent::Broker, stand_in);
    let p = env.portable_input();
    assert_eq!((p.kind, p.uid, p.mode, p.protected_ancestors), (Some(ObservedKind::Regular), Some(0), Some(0o755), Some(true)));
    assert_eq!(p.file_capability, None);
    assert_eq!(verdict_with(&env), Err(MISSING));
    // Even with a synthetic capability answer, NA-3 libraries stay unobserved.
    let mut with_cap = p;
    with_cap.file_capability = Some(false);
    let inputs: Vec<ArtifactObservation> = ARTIFACT_RULES
        .iter()
        .map(|r| if r.component == ArtifactComponent::Broker { with_cap } else { synthetic_good(r.component) })
        .collect();
    assert_eq!(qa_agent_controller_v1::integrity::check_artifacts(&inputs).unwrap_err().code, "INTEGRITY_OBSERVATION_MISSING");
}

fn meta(uid: u32, mode: u32) -> Meta {
    Meta::accept(
        Check::F2,
        Statx {
            mask: 0x07ff | 0x1000,
            attributes: 0,
            attributes_mask: 0x2000,
            mode: 0o040000 | mode,
            uid,
            gid: 0,
            nlink: 2,
            ino: 1,
            size: 0,
            dev_major: 8,
            dev_minor: 1,
            mnt_id: 1,
            mtime: (0, 0),
            ctime: (0, 0),
        },
    )
    .unwrap()
}

#[test]
fn protected_ancestor_reading() {
    assert!(artifacts::ancestors_protected(&[meta(0, 0o755), meta(0, 0o711), meta(0, 0o700)]));
    for bad in [meta(0, 0o775), meta(0, 0o757), meta(0, 0o1777), meta(1001, 0o755)] {
        assert!(!artifacts::ancestors_protected(&[meta(0, 0o755), bad]));
    }
    assert!(!artifacts::ancestors_protected(&[]));
    // A real chain through the world-writable temporary directory.
    let base = short_scratch("art");
    std::fs::write(base.join("f"), b"x").unwrap();
    let o = artifacts::observe_component_at(ArtifactComponent::CompatibilityRecord, s(&base.join("f")));
    assert_eq!(o.portable_input().protected_ancestors, Some(false));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn fixed_artifacts_are_observed_metadata_only_and_refused_when_absent() {
    let all = artifacts::observe_fixed_artifacts();
    assert_eq!(all.len(), ARTIFACT_RULES.len());
    let rule = all.iter().find(|o| o.component() == ArtifactComponent::InvocationRule).unwrap();
    assert_eq!((rule.location(), rule.unavailable()), (None, Some("NO_FIXED_LOCATION")));
    assert_eq!(rule.portable_input().uid, None);
    // No installed broker, configuration or record exists on these hosts,
    // and the invocation rule has no location: the §5.2 check refuses.
    let e = artifacts::check_development_observations(&all).unwrap_err();
    assert_eq!(e.kind, ErrorKind::Integrity);
    let state = all.iter().find(|o| o.component() == ArtifactComponent::StateDir).unwrap();
    if on_vm() {
        // The state location's own metadata (not its content), as F2 does.
        let p = state.portable_input();
        assert_eq!((p.kind, p.uid, p.gid, p.mode), (Some(ObservedKind::Directory), Some(0), Some(0), Some(0o700)));
        println!("StateDir metadata on the VM: dir root:root 0700, ancestors protected {:?}", p.protected_ancestors);
    } else {
        skip("StateDir metadata on the WP2 VM");
    }
}

#[test]
fn observer_source_is_metadata_only_and_non_authoritative() {
    let src = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/artifacts.rs")).unwrap();
    let code: String = src.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n");
    for word in [
        "open_read", "reopen", "read_bounded", "list_names", "list_dir", "xattr", "File", "std::fs", "std::io", "read(",
        "sys::", "authority", "Authority", "authenticated", "Authenticated",
    ] {
        let allowed = word == "sys::" && code.matches("sys::").count() == code.matches("sys::ftype").count();
        assert!(!code.contains(word) || allowed, "artifacts.rs uses `{word}`");
    }
}
