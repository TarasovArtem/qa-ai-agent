//! WP3-B B7A (D-04a): the Stage 4 root-identity-v1 consistency of the CREATE
//! request root and every enrolled root, enforced in `validate_request` and
//! `validate_enrollment` after their schema rules (OD-06 §4.2 "digest=H
//! matching Stage 4 root-identity-v1"). Synthetic data only.

mod b1_common;
mod common;

use qa_agent_controller_v1::enrollment::validate_enrollment;
use qa_agent_controller_v1::error::{Error, ErrorKind};
use qa_agent_controller_v1::json::Value;
use qa_agent_controller_v1::request::{validate_request, Request, Root};
use qa_agent_controller_v1::root_identity;

/// Root-identity-v1 digests computed independently by the repository's Stage
/// 4 JavaScript (`stage4-principal.rootDigest`), after it reproduced the
/// published Stage 4 golden `sha256:23082e5b…`.
const JS_B1_ROOT_H: &str = "sha256:b6aaf1898a7b339232d349409e48c51f63acbce91c1e0f6f389403fbb1872745";
const JS_PROJECT_ROOT_H: &str = "sha256:ad56c9f7901f93cc481cf0bdb600fef1fc32d7a901d6bf64f707a5dc97c66cb9";
const JS_PROJECT_INO0_H: &str = "sha256:449c906e120aaec08df4c4585a1d024ebde66c45c8e8fd9e193dcb601b514e1d";

fn root(path: &str, dev: &str, ino: &str) -> Root {
    Root { path: path.into(), dev: dev.into(), ino: ino.into(), digest: String::new() }
}

fn kc<T: std::fmt::Debug>(r: Result<T, Error>) -> (ErrorKind, &'static str) {
    let e = r.unwrap_err();
    (e.kind, e.code)
}

const MISMATCH: (ErrorKind, &str) = (ErrorKind::RootIdentity, "ROOT_IDENTITY_MISMATCH");

#[test]
fn fixture_digests_have_independent_js_parity() {
    let d = |p, dv, i| root_identity::digest(&root(p, dv, i)).unwrap();
    assert_eq!(d("/srv/qa-workspace/qa-agent-demo", "65025", "262145"), JS_B1_ROOT_H);
    assert_eq!(d("/srv/qa-workspace/project", "2049", "131073"), JS_PROJECT_ROOT_H);
    assert_eq!(d("/srv/qa-workspace/project", "2049", "0"), JS_PROJECT_INO0_H);
    assert_eq!(include_str!("vectors/b2-root.h"), JS_B1_ROOT_H);
}

#[test]
fn request_root_identity_is_enforced() {
    let v = common::valid_create();
    let Request::Create(c) = validate_request(&v).unwrap() else { panic!("create") };
    assert_eq!(c.root.digest, JS_PROJECT_ROOT_H);
    // Changing any identity field without the matching digest refuses.
    for (k, new) in [("path", "/srv/qa-workspace/other"), ("dev", "2050"), ("ino", "131074")] {
        assert_eq!(kc(validate_request(&common::with(&v, &["root", k], common::s(new)))), MISMATCH, "{k}");
    }
    // A well-formed digest of a different root refuses.
    assert_eq!(kc(validate_request(&common::with(&v, &["root", "digest"], common::s(JS_B1_ROOT_H)))), MISMATCH);
    assert_eq!(kc(validate_request(&common::with(&v, &["root", "digest"], common::s(&common::h('0'))))), MISMATCH);
}

#[test]
fn request_schema_refusals_keep_precedence() {
    // AC-B7A-06: a request that already failed a schema rule still fails with
    // that rule's code, even when its root digest is also inconsistent.
    let stale = common::with(&common::valid_create(), &["root", "ino"], common::s("9"));
    let cases: [(Value, &str); 4] = [
        (common::with(&stale, &["timeoutMs"], Value::Int(999)), "SCHEMA_RANGE"),
        (common::with(&stale, &["framework"], common::s("jest")), "SCHEMA_GRAMMAR"),
        (common::with(&stale, &["root", "platform"], common::s("darwin")), "SCHEMA_LITERAL"),
        (common::with(&stale, &["root", "digest"], common::s("sha256:x")), "SCHEMA_GRAMMAR"),
    ];
    for (i, (doc, want)) in cases.iter().enumerate() {
        let (k, c) = kc(validate_request(doc));
        assert_eq!((k, c), (ErrorKind::Schema, *want), "case {i}");
    }
    // RECONCILE carries no root and is unaffected.
    let reconcile = Value::object(vec![
        ("schemaVersion", Value::Int(1)),
        ("contractVersion", common::s("qa-agent-controller-v1")),
        ("operation", common::s("reconcile")),
        ("executionId", common::s(common::EXEC_ID)),
    ]);
    assert!(matches!(validate_request(&reconcile), Ok(Request::Reconcile { .. })));
}

#[test]
fn enrollment_root_identity_is_enforced() {
    use b1_common::{enrollment, reseal_root, s, with, P};
    let v = enrollment();
    let e = validate_enrollment(&v).unwrap();
    assert_eq!(e.roots[0].root.digest, JS_B1_ROOT_H);
    let r0 = |k: &'static str| [P::K("roots"), P::I(0), P::K("root"), P::K(k)];
    // A stale digest after an identity change refuses; resealed, it passes.
    let moved = with(&v, &r0("path"), s("/srv/qa-workspace/other-demo"));
    assert_eq!(kc(validate_enrollment(&moved)), MISMATCH);
    let moved_ok = reseal_root(&moved, &[P::K("roots"), P::I(0), P::K("root")]);
    assert!(validate_enrollment(&moved_ok).is_ok());
    assert_eq!(kc(validate_enrollment(&with(&v, &r0("ino"), s("262146")))), MISMATCH);
    assert_eq!(kc(validate_enrollment(&with(&v, &r0("digest"), s(JS_PROJECT_ROOT_H)))), MISMATCH);
    // Every root is checked, not only the first.
    let first = b1_common::get(&v, &[P::K("roots"), P::I(0)]).clone();
    let second_ok = reseal_root(
        &with(&with(&first, &[P::K("root"), P::K("path")], s("/srv/qa-workspace/second")), &[P::K("root"), P::K("ino")], s("300001")),
        &[P::K("root")],
    );
    let second_ok = with(&second_ok, &[P::K("projectId")], s("second"));
    let two_ok = with(&v, &[P::K("roots")], Value::Array(vec![first.clone(), second_ok.clone()]));
    assert!(validate_enrollment(&two_ok).is_ok());
    let second_stale = with(&second_ok, &[P::K("root"), P::K("ino")], s("300002"));
    let two_stale = with(&v, &[P::K("roots")], Value::Array(vec![first, second_stale]));
    assert_eq!(kc(validate_enrollment(&two_stale)), MISMATCH);
}

#[test]
fn enrollment_refusals_keep_precedence() {
    use b1_common::{enrollment, s, with, P};
    // AC-B7A-06: placement, overlap and schema refusals keep their codes even
    // when the root digest is also inconsistent.
    let v = enrollment();
    let r0 = |k: &'static str| [P::K("roots"), P::I(0), P::K("root"), P::K(k)];
    let outside = with(&v, &r0("path"), s("/srv/other/demo"));
    assert_eq!(kc(validate_enrollment(&outside)), (ErrorKind::Enrollment, "ENROLLMENT_ROOT_OUTSIDE_WORKSPACE"));
    let device = with(&v, &r0("dev"), s("65026"));
    assert_eq!(kc(validate_enrollment(&device)), (ErrorKind::Enrollment, "ENROLLMENT_ROOT_DEVICE"));
    let grammar = with(&v, &r0("digest"), s("sha256:x"));
    assert_eq!(kc(validate_enrollment(&grammar)).1, "SCHEMA_GRAMMAR");
    let qualification = with(&v, &[P::K("qualification"), P::K("profileVersion")], s("od06-linux-v2"));
    let both = with(&qualification, &r0("ino"), s("262146"));
    assert_ne!(kc(validate_enrollment(&both)), MISMATCH);
}
