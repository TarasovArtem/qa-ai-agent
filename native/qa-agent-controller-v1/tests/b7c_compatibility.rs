//! WP3-B B7C: artifact digest and §5.4 compatibility consistency
//! (OD-R1-STAGE5-WP3-B-NEXT-7C). Development evidence only.
//!
//! Tests only. They call the existing B1 (`compatibility`, `enrollment`,
//! `digest`) and B5 (`integrity`) interfaces unchanged, over predefined
//! synthetic byte fixtures and the existing B1 vectors. Nothing here reads an
//! installed artifact, observes a live host build, authenticates a caller or
//! grants authority: a passing check returns only the non-authoritative
//! `SyntheticConsistency`.
//!
//! The fixture digests are H-format test values produced with the existing
//! `h_bytes` primitive. They exercise the existing agreement checks, which
//! compare H strings. How the live broker or Node digest is derived from
//! installed artifact bytes is not decided here and remains OPEN.

mod b1_common;
mod common;

use b1_common::{enc, enrollment, get, h, record, s, with, without, P, COMPATIBILITY_H, ENROLLMENT, PROFILE_H, RECORD};
use qa_agent_controller_v1::compatibility::{
    check_enrollment_binding, check_request_agreement, parse_compatibility_record, validate_compatibility_record,
    CompatibilityRecord,
};
use qa_agent_controller_v1::digest::{domains, h_bytes, h_domain, h_value, is_h};
use qa_agent_controller_v1::enrollment::{parse_enrollment, validate_enrollment, Enrollment};
use qa_agent_controller_v1::error::ErrorKind;
use qa_agent_controller_v1::integrity::{check_broker_self_digest, check_compatibility_integrity};
use qa_agent_controller_v1::json::Value;
use qa_agent_controller_v1::observation::SyntheticConsistency;
use qa_agent_controller_v1::request::{parse_request, CreateRequest, Request};

/// Predefined synthetic stand-in for broker artifact bytes. Not an executable.
const BROKER_FIXTURE: &[u8] = b"synthetic broker artifact bytes (WP3-B B7C fixture; not an executable)\n";
/// SHA-256 of `BROKER_FIXTURE`, computed outside the crate (`sha256sum`).
const BROKER_FIXTURE_H: &str = "sha256:fb6a67157ec7167e80ba927dd68ea64a7a405caf4399da41fb94307910214f54";
/// Predefined synthetic stand-in for Node artifact bytes. Not an executable.
const NODE_FIXTURE: &[u8] = b"synthetic node artifact bytes (WP3-B B7C fixture; not an executable)\n";
/// SHA-256 of `NODE_FIXTURE`, computed outside the crate (`sha256sum`).
const NODE_FIXTURE_H: &str = "sha256:0b4395243647c8eb7e89faebfff171a993f9948ad220db96a62e05bc1ce1cac7";

const INTEGRITY: ErrorKind = ErrorKind::Integrity;
const COMPAT: ErrorKind = ErrorKind::Compatibility;

fn kc<T: std::fmt::Debug>(r: qa_agent_controller_v1::error::Result<T>) -> (ErrorKind, &'static str) {
    let e = r.expect_err("must refuse");
    (e.kind, e.code)
}

/// A coherent synthetic set: a record whose `brokerSha256` is the digest of
/// `broker_bytes`, and the B1 enrollment pinned to that record.
fn coherent_pair(broker_bytes: &[u8]) -> (Enrollment, CompatibilityRecord) {
    let r = validate_compatibility_record(&with(&record(), &[P::K("brokerSha256")], s(&h_bytes(broker_bytes)))).unwrap();
    let e = validate_enrollment(&with(&enrollment(), &[P::K("compatibilityDigest")], s(&r.digest))).unwrap();
    (e, r)
}

fn create_request(v: &Value) -> qa_agent_controller_v1::error::Result<CreateRequest> {
    parse_request(&common::bytes(v)).map(|r| match r {
        Request::Create(c) => c,
        Request::Reconcile { .. } => unreachable!(),
    })
}

// ---------------------------------------------------------------- B7C-02 --

#[test]
fn h_bytes_is_unchanged_sha256_on_published_known_answers() {
    // FIPS 180-2 SHA-256 example messages, rendered in the existing H format.
    for (msg, hex) in [
        (&b""[..], "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        (&b"abc"[..], "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        (
            &b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"[..],
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ),
    ] {
        let d = h_bytes(msg);
        assert_eq!(d, format!("sha256:{hex}"));
        assert!(is_h(&d));
    }
}

#[test]
fn synthetic_artifact_fixtures_have_independently_computed_digests() {
    assert_eq!(h_bytes(BROKER_FIXTURE), BROKER_FIXTURE_H);
    assert_eq!(h_bytes(NODE_FIXTURE), NODE_FIXTURE_H);
    // Every single-byte change, truncation and extension changes the digest.
    let mut flipped = BROKER_FIXTURE.to_vec();
    flipped[0] ^= 0x01;
    let mut extended = BROKER_FIXTURE.to_vec();
    extended.push(0);
    for other in [&flipped[..], &BROKER_FIXTURE[..BROKER_FIXTURE.len() - 1], &extended[..], NODE_FIXTURE, b""] {
        assert_ne!(h_bytes(other), BROKER_FIXTURE_H);
    }
}

#[test]
fn compatibility_and_profile_digests_are_domain_prefixed_sha256_of_canonical_bytes() {
    // §5.4: compatibilityDigest = H("qa-ai-agent:execution-compatibility:v1:", E(record)).
    let canonical_record = enc(&record());
    let prefixed: Vec<u8> = [domains::COMPATIBILITY.as_bytes(), &canonical_record[..]].concat();
    assert_eq!(h_bytes(&prefixed), COMPATIBILITY_H);
    assert_eq!(h_domain(domains::COMPATIBILITY, &canonical_record).unwrap(), COMPATIBILITY_H);
    assert_eq!(parse_compatibility_record(RECORD).unwrap().digest, COMPATIBILITY_H);
    // §5.4 profileDigest = H of the enrollment qualification (§11.1 profile domain).
    let qualification = get(&enrollment(), &[P::K("qualification")]).clone();
    let prefixed_q: Vec<u8> = [domains::PROFILE.as_bytes(), &enc(&qualification)[..]].concat();
    assert_eq!(h_bytes(&prefixed_q), PROFILE_H);
    assert_eq!(parse_enrollment(ENROLLMENT).unwrap().qualification.profile_digest, PROFILE_H);
    // Domain separation: no prefix, or another domain, gives a different value.
    assert_ne!(h_bytes(&canonical_record), COMPATIBILITY_H);
    for other in [domains::PROFILE, domains::BINDING, domains::FINGERPRINT] {
        assert_ne!(h_value(other, &record()).unwrap(), COMPATIBILITY_H);
    }
}

// ----------------------------------------------------------- B7C-03 / 04 --

#[test]
fn broker_digest_agreement_on_synthetic_artifact_bytes() {
    let (e, r) = coherent_pair(BROKER_FIXTURE);
    assert_eq!(r.broker_sha256, BROKER_FIXTURE_H);
    check_enrollment_binding(&e, &r).unwrap();
    let SyntheticConsistency { .. } = check_broker_self_digest(&r, &h_bytes(BROKER_FIXTURE)).unwrap();
    let SyntheticConsistency { .. } = check_compatibility_integrity(&e, &r, &h_bytes(BROKER_FIXTURE)).unwrap();
    // Mismatching artifact bytes: one flipped bit, truncated, extended, empty, other artifact.
    let mut flipped = BROKER_FIXTURE.to_vec();
    flipped[10] ^= 0x80;
    let mut extended = BROKER_FIXTURE.to_vec();
    extended.extend_from_slice(b"x");
    for other in [&flipped[..], &BROKER_FIXTURE[..1], &extended[..], b"", NODE_FIXTURE] {
        let observed = h_bytes(other);
        assert_eq!(kc(check_broker_self_digest(&r, &observed)), (INTEGRITY, "INTEGRITY_BROKER_DIGEST"));
        assert_eq!(kc(check_compatibility_integrity(&e, &r, &observed)), (INTEGRITY, "INTEGRITY_BROKER_DIGEST"));
    }
    // Malformed or missing observed digests.
    let hex = &BROKER_FIXTURE_H["sha256:".len()..];
    for bad in [
        String::new(),
        hex.to_owned(),
        BROKER_FIXTURE_H.to_uppercase(),
        format!("sha256:{}", hex.to_uppercase()),
        format!("SHA256:{hex}"),
        format!("sha512:{hex}"),
        BROKER_FIXTURE_H[..BROKER_FIXTURE_H.len() - 1].to_owned(),
        format!("{BROKER_FIXTURE_H}0"),
        format!("{BROKER_FIXTURE_H}\n"),
        format!(" {BROKER_FIXTURE_H}"),
    ] {
        assert_eq!(kc(check_broker_self_digest(&r, &bad)), (INTEGRITY, "INTEGRITY_BROKER_DIGEST_FORMAT"), "{bad:?}");
    }
}

#[test]
fn record_binding_is_checked_before_the_broker_digest_with_no_fallback() {
    let (e, r) = coherent_pair(BROKER_FIXTURE);
    let matching = h_bytes(BROKER_FIXTURE);
    // Enrollment pinned to the golden B1 record, not to this one: the binding
    // refuses even though the broker digest agrees with this record.
    let golden_pinned = parse_enrollment(ENROLLMENT).unwrap();
    assert_eq!(kc(check_compatibility_integrity(&golden_pinned, &r, &matching)), (COMPAT, "COMPATIBILITY_DIGEST_MISMATCH"));
    // The record was replaced after enrollment by one for other broker bytes.
    let (_, replaced) = coherent_pair(NODE_FIXTURE);
    assert_eq!(kc(check_compatibility_integrity(&e, &replaced, &h_bytes(NODE_FIXTURE))), (COMPAT, "COMPATIBILITY_DIGEST_MISMATCH"));
    // Both disagree: the first failing check (the binding) is reported.
    assert_eq!(kc(check_compatibility_integrity(&golden_pinned, &r, &h_bytes(b""))), (COMPAT, "COMPATIBILITY_DIGEST_MISMATCH"));
    // The broker digest check uses only the record value; there is no second
    // record and no default to fall back to.
    assert_eq!(kc(check_broker_self_digest(&r, COMPATIBILITY_H)), (INTEGRITY, "INTEGRITY_BROKER_DIGEST"));
}

#[test]
fn node_sha256_is_bound_only_through_the_profile_digest() {
    // Synthetic consistency only: the fixture digest is a valid qualification
    // value and is covered by profileDigest. No live Node comparison exists.
    let qualified = with(&enrollment(), &[P::K("qualification"), P::K("nodeSha256")], s(&h_bytes(NODE_FIXTURE)));
    let q = validate_enrollment(&qualified).unwrap();
    assert_eq!(q.qualification.node_sha256, NODE_FIXTURE_H);
    assert_ne!(q.qualification.profile_digest, PROFILE_H);
    // The B1 record still carries the old profileDigest: stale qualification.
    let old = parse_compatibility_record(RECORD).unwrap();
    let pinned_old = validate_enrollment(&with(&qualified, &[P::K("compatibilityDigest")], s(&old.digest))).unwrap();
    assert_eq!(kc(check_enrollment_binding(&pinned_old, &old)), (COMPAT, "COMPATIBILITY_PROFILE_DIGEST_MISMATCH"));
    // A record for the new qualification, and an enrollment pinned to it, agree.
    let fresh = validate_compatibility_record(&with(&record(), &[P::K("profileDigest")], s(&q.qualification.profile_digest))).unwrap();
    let pinned = validate_enrollment(&with(&qualified, &[P::K("compatibilityDigest")], s(&fresh.digest))).unwrap();
    check_enrollment_binding(&pinned, &fresh).unwrap();
    // A different Node digest is stale against that record.
    let other = validate_enrollment(&with(
        &with(&qualified, &[P::K("qualification"), P::K("nodeSha256")], s(&h_bytes(BROKER_FIXTURE))),
        &[P::K("compatibilityDigest")],
        s(&fresh.digest),
    ))
    .unwrap();
    assert_eq!(kc(check_enrollment_binding(&other, &fresh)), (COMPAT, "COMPATIBILITY_PROFILE_DIGEST_MISMATCH"));
    // Missing or malformed nodeSha256 is refused by the closed qualification.
    let ek = |v: &Value| kc(validate_enrollment(v));
    assert_eq!(ek(&without(&enrollment(), &[P::K("qualification")], "nodeSha256")).1, "SCHEMA_KEY_SET");
    for bad in [s(&NODE_FIXTURE_H.to_uppercase()), s(&NODE_FIXTURE_H["sha256:".len()..]), s(""), Value::Null] {
        let (kind, code) = ek(&with(&enrollment(), &[P::K("qualification"), P::K("nodeSha256")], bad));
        assert_eq!(kind, ErrorKind::Enrollment);
        assert!(code == "SCHEMA_GRAMMAR" || code == "SCHEMA_TYPE", "{code}");
    }
}

#[test]
fn missing_and_malformed_mandatory_record_data_refuse() {
    let v = record();
    // Each mandatory key missing.
    for k in ["schemaVersion", "product", "contractVersion", "brokerSha256", "profileDigest"] {
        assert_eq!(kc(validate_compatibility_record(&without(&v, &[], k))), (COMPAT, "SCHEMA_KEY_SET"), "{k}");
    }
    for k in ["name", "version"] {
        assert_eq!(kc(validate_compatibility_record(&without(&v, &[P::K("product")], k))), (COMPAT, "SCHEMA_KEY_SET"), "{k}");
    }
    // Malformed digest values.
    for k in ["brokerSha256", "profileDigest"] {
        for bad in [s(&BROKER_FIXTURE_H.to_uppercase()), s(&BROKER_FIXTURE_H["sha256:".len()..]), s("")] {
            assert_eq!(kc(validate_compatibility_record(&with(&v, &[P::K(k)], bad))), (COMPAT, "SCHEMA_GRAMMAR"), "{k}");
        }
        assert_eq!(kc(validate_compatibility_record(&with(&v, &[P::K(k)], Value::Null))), (COMPAT, "SCHEMA_TYPE"), "{k}");
    }
    // §5.4 "no list and no fallback entry": a list of records is not a record.
    assert_eq!(validate_compatibility_record(&Value::Array(vec![v.clone()])).unwrap_err().kind, COMPAT);
    assert_eq!(validate_compatibility_record(&Value::Array(vec![])).unwrap_err().kind, COMPAT);
    // Malformed bytes never reach the record checks.
    let canonical = enc(&v);
    let mut two = canonical.clone();
    two.extend_from_slice(&canonical);
    let duplicate = br#"{"schemaVersion":1,"schemaVersion":1}"#;
    for bad in [&b""[..], &b"{"[..], &two[..], &duplicate[..], &canonical[..canonical.len() - 1]] {
        assert_eq!(parse_compatibility_record(bad).unwrap_err().kind, ErrorKind::Json);
    }
    // Enrollment side: the pinned compatibilityDigest is mandatory and an H.
    assert_eq!(kc(validate_enrollment(&without(&enrollment(), &[], "compatibilityDigest"))).1, "SCHEMA_KEY_SET");
    let malformed = with(&enrollment(), &[P::K("compatibilityDigest")], s(&COMPATIBILITY_H.to_uppercase()));
    assert_eq!(kc(validate_enrollment(&malformed)), (ErrorKind::Enrollment, "SCHEMA_GRAMMAR"));
}

#[test]
fn request_carries_only_the_two_compared_values() {
    let r = parse_compatibility_record(RECORD).unwrap();
    check_request_agreement(&r, &create_request(&common::valid_create()).unwrap()).unwrap();
    let version = |x: &str| {
        create_request(&common::with(&common::valid_create(), &["subject", "product", "version"], common::s(x))).unwrap()
    };
    assert_eq!(kc(check_request_agreement(&r, &version("1.2.4"))), (COMPAT, "COMPATIBILITY_PRODUCT_VERSION_MISMATCH"));
    // The request contract literal is fixed by the closed request schema.
    let contract = common::with(&common::valid_create(), &["contractVersion"], common::s("qa-agent-controller-v2"));
    assert_eq!(create_request(&contract).unwrap_err().kind, ErrorKind::Schema);
    // §5.4 "never trusted from the request": broker digest, profile or a
    // "compatible" assertion cannot be carried by the closed request.
    for (k, val) in [
        ("brokerSha256", common::s(BROKER_FIXTURE_H)),
        ("profileDigest", common::s(PROFILE_H)),
        ("compatibilityDigest", common::s(COMPATIBILITY_H)),
        ("compatible", Value::Bool(true)),
    ] {
        assert_eq!(create_request(&common::adding(&common::valid_create(), k, val)).unwrap_err().kind, ErrorKind::Schema, "{k}");
    }
}

#[test]
fn consistency_results_carry_no_data_or_authority() {
    assert_eq!(std::mem::size_of::<SyntheticConsistency>(), 0);
    let (e, r) = coherent_pair(BROKER_FIXTURE);
    // Agreement on synthetic data yields only the marker; refusals carry only
    // a fixed kind and code, never input-derived data.
    let SyntheticConsistency { .. } = check_compatibility_integrity(&e, &r, BROKER_FIXTURE_H).unwrap();
    let err = check_compatibility_integrity(&e, &r, NODE_FIXTURE_H).unwrap_err();
    assert_eq!((err.kind, err.code), (INTEGRITY, "INTEGRITY_BROKER_DIGEST"));
    assert!(!err.code.contains(&NODE_FIXTURE_H["sha256:".len()..]));
    // Golden placeholder digests remain placeholders, not artifact digests.
    assert_ne!(r.broker_sha256, h('5'));
}
