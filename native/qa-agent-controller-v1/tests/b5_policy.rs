//! WP3-B B5: synthetic acceptance and refusal tests (B5-05) for the
//! data-only A3.2 caller and C1a/§5.2/§5.4 integrity policy checks. Every
//! observation here is synthetic data; nothing is read from the host.
//! The enrollment and compatibility record are the existing B1 vectors
//! (B5-04 reuse).

use qa_agent_controller_v1::caller::{
    check_caller, CallerObservation, FdObservation, FdType, InvocationEnv, PeerCred, PidfdObservation, SocketDomain,
    SocketType,
};
use qa_agent_controller_v1::compatibility::parse_compatibility_record;
use qa_agent_controller_v1::enrollment::{parse_enrollment, Caller, Enrollment};
use qa_agent_controller_v1::error::{Error, ErrorKind};
use qa_agent_controller_v1::integrity::{
    check_artifacts, check_broker_self_digest, check_c1a, check_compatibility_integrity, ArtifactComponent,
    ArtifactObservation, ObservedKind, ARTIFACT_RULES,
};
use qa_agent_controller_v1::observation::{Provenance, SyntheticConsistency};

const ENROLLMENT: &[u8] = include_bytes!("vectors/b1-enrollment.json");
const RECORD: &[u8] = include_bytes!("vectors/b1-compatibility-record.json");

fn enrollment() -> Enrollment {
    parse_enrollment(ENROLLMENT).unwrap()
}

fn enrolled() -> Caller {
    enrollment().caller
}

fn kc<T: std::fmt::Debug>(r: Result<T, Error>) -> (ErrorKind, &'static str) {
    let e = r.unwrap_err();
    (e.kind, e.code)
}

const PEER: PeerCred = PeerCred { pid: 4242, uid: 1001, gid: 1001 };

fn unix_stream(peer: PeerCred) -> FdObservation {
    FdObservation {
        fd_type: Some(FdType::Socket),
        domain: Some(SocketDomain::Unix),
        socket_type: Some(SocketType::Stream),
        peer_cred: Some(peer),
    }
}

/// A synthetic observation consistent with the B1 enrolled caller
/// (uid 1001, gid 1001, account "qarunner").
fn good() -> CallerObservation {
    CallerObservation {
        provenance: Provenance::Synthetic,
        euid: Some(0),
        ruid: Some(0),
        argv_len: Some(0),
        fd0: unix_stream(PEER),
        fd1: unix_stream(PEER),
        pidfd: Some(PidfdObservation { alive: true, ruid: 1001, euid: 1001 }),
        env: InvocationEnv { uid: Some("1001".into()), gid: Some("1001".into()), user: Some("qarunner".into()) },
        policy_qualified: Some(true),
    }
}

fn refused(o: &CallerObservation) -> &'static str {
    let (k, c) = kc(check_caller(o, &enrolled()));
    assert_eq!(k, ErrorKind::Caller);
    c
}

#[test]
fn consistent_observation_is_accepted_and_carries_no_authority() {
    let r: SyntheticConsistency = check_caller(&good(), &enrolled()).unwrap();
    // The result is a dataless marker: nothing to read, convert or present.
    assert_eq!(std::mem::size_of_val(&r), 0);
    assert_eq!(good().provenance, Provenance::Synthetic);
}

#[test]
fn a3_item1_effective_root_and_empty_argv() {
    for (euid, ruid) in [(1001, 0), (0, 1001), (1, 1)] {
        let o = CallerObservation { euid: Some(euid), ruid: Some(ruid), ..good() };
        assert_eq!(refused(&o), "CALLER_NOT_ROOT", "{euid}/{ruid}");
    }
    let o = CallerObservation { argv_len: Some(1), ..good() };
    assert_eq!(refused(&o), "CALLER_ARGV");
}

#[test]
fn a3_item2_fd0_and_fd1_must_be_unix_stream_sockets() {
    // A3 negative vector: fd 0 or fd 1 as a pipe, regular file, tty, pty or
    // /dev/null (character devices), or any other non-socket.
    for t in [FdType::Fifo, FdType::Regular, FdType::CharDevice, FdType::BlockDevice, FdType::Directory, FdType::Symlink] {
        for which in [0, 1] {
            let mut o = good();
            let fd = if which == 0 { &mut o.fd0 } else { &mut o.fd1 };
            fd.fd_type = Some(t);
            assert_eq!(refused(&o), "CALLER_FD_NOT_SOCKET", "{t:?} fd{which}");
        }
    }
    for d in [SocketDomain::Inet, SocketDomain::Inet6, SocketDomain::Other] {
        let mut o = good();
        o.fd1.domain = Some(d);
        assert_eq!(refused(&o), "CALLER_FD_NOT_UNIX_STREAM", "{d:?}");
    }
    for t in [SocketType::Datagram, SocketType::SeqPacket, SocketType::Other] {
        let mut o = good();
        o.fd0.socket_type = Some(t);
        assert_eq!(refused(&o), "CALLER_FD_NOT_UNIX_STREAM", "{t:?}");
    }
}

#[test]
fn a3_item3_peer_credentials() {
    // fd 0 and fd 1 with different peers.
    let mut o = good();
    o.fd1.peer_cred = Some(PeerCred { pid: 4243, ..PEER });
    assert_eq!(refused(&o), "CALLER_PEER_MISMATCH");
    // pid must be > 1.
    for pid in [1, 0, -1] {
        let p = PeerCred { pid, ..PEER };
        let o = CallerObservation { fd0: unix_stream(p), fd1: unix_stream(p), ..good() };
        assert_eq!(refused(&o), "CALLER_PEER_PID", "pid {pid}");
    }
    // A socket created by another uid and passed in carries that uid; a
    // caller that is not the enrolled account (for example permitted by an
    // unrelated rule) has another uid; a direct root caller has uid 0.
    for (uid, gid) in [(1002, 1001), (1001, 1002), (0, 0)] {
        let p = PeerCred { uid, gid, ..PEER };
        let o = CallerObservation { fd0: unix_stream(p), fd1: unix_stream(p), ..good() };
        assert_eq!(refused(&o), "CALLER_PEER_IDENTITY", "{uid}/{gid}");
    }
    // Only fd 1 carries another uid (same pid).
    let mut o = good();
    o.fd1.peer_cred = Some(PeerCred { uid: 1002, ..PEER });
    assert_eq!(refused(&o), "CALLER_PEER_IDENTITY");
}

#[test]
fn a3_item4_live_pidfd_with_enrolled_real_and_effective_uid() {
    // The peer exited before the check (dead pidfd).
    let o = CallerObservation { pidfd: Some(PidfdObservation { alive: false, ruid: 1001, euid: 1001 }), ..good() };
    assert_eq!(refused(&o), "CALLER_PIDFD_DEAD");
    // A peer whose real or effective uid differs (for example a peer in a
    // user namespace that maps to another uid).
    for (ruid, euid) in [(1002, 1001), (1001, 1002), (0, 1001)] {
        let o = CallerObservation { pidfd: Some(PidfdObservation { alive: true, ruid, euid }), ..good() };
        assert_eq!(refused(&o), "CALLER_PIDFD_IDENTITY", "{ruid}/{euid}");
    }
}

#[test]
fn a3_item5_environment_is_a_cross_check_only() {
    // Spoofed values refuse.
    let cases: [(fn(&mut InvocationEnv), &str); 7] = [
        (|e| e.uid = Some("1002".into()), "CALLER_ENV_MISMATCH"),
        (|e| e.uid = Some("01001".into()), "CALLER_ENV_MISMATCH"),
        (|e| e.gid = Some("0".into()), "CALLER_ENV_MISMATCH"),
        (|e| e.user = Some("QARUNNER".into()), "CALLER_ENV_MISMATCH"),
        (|e| e.user = Some("root".into()), "CALLER_ENV_MISMATCH"),
        (|e| e.uid = None, "CALLER_ENV_ABSENT"),
        (|e| e.user = None, "CALLER_ENV_ABSENT"),
    ];
    for (i, (f, want)) in cases.iter().enumerate() {
        let mut o = good();
        f(&mut o.env);
        assert_eq!(refused(&o), *want, "case {i}");
    }
    // A direct root invocation has no such environment.
    let o = CallerObservation { env: InvocationEnv::default(), ..good() };
    assert_eq!(refused(&o), "CALLER_ENV_ABSENT");
    // Matching environment values never compensate for a failed kernel
    // observation: they are checked only after items 1–4 pass.
    let mut o = good();
    o.fd0.peer_cred = Some(PeerCred { uid: 1002, ..PEER });
    o.fd1.peer_cred = Some(PeerCred { uid: 1002, ..PEER });
    assert_eq!(refused(&o), "CALLER_PEER_IDENTITY");
}

#[test]
fn a3_item6_policy_must_be_qualified() {
    // Relayed stdio (use_pty or I/O logging), any extra option or an
    // unqualified rule: qualification reports the policy unqualified.
    let o = CallerObservation { policy_qualified: Some(false), ..good() };
    assert_eq!(refused(&o), "CALLER_POLICY_UNQUALIFIED");
}

#[test]
fn missing_observations_never_establish_acceptance() {
    // AC-B5-04: every observed field, when absent, refuses.
    let mut cases: Vec<CallerObservation> = vec![
        CallerObservation { euid: None, ..good() },
        CallerObservation { ruid: None, ..good() },
        CallerObservation { argv_len: None, ..good() },
        CallerObservation { pidfd: None, ..good() },
        CallerObservation { policy_qualified: None, ..good() },
    ];
    for which in [0, 1] {
        for field in 0..4 {
            let mut o = good();
            let fd = if which == 0 { &mut o.fd0 } else { &mut o.fd1 };
            match field {
                0 => fd.fd_type = None,
                1 => fd.domain = None,
                2 => fd.socket_type = None,
                _ => fd.peer_cred = None,
            }
            cases.push(o);
        }
    }
    cases.push(CallerObservation { fd0: FdObservation::default(), fd1: FdObservation::default(), ..good() });
    for (i, o) in cases.iter().enumerate() {
        assert_eq!(refused(o), "CALLER_OBSERVATION_MISSING", "case {i}");
    }
}

#[test]
fn checks_follow_the_a3_item_order() {
    // Several conditions fail at once: the lowest-numbered A3.2 item refuses.
    let mut o = good();
    o.argv_len = Some(3);
    o.fd0.fd_type = Some(FdType::Fifo);
    o.policy_qualified = Some(false);
    assert_eq!(refused(&o), "CALLER_ARGV");
    o.argv_len = Some(0);
    assert_eq!(refused(&o), "CALLER_FD_NOT_SOCKET");
}

fn artifact(component: ArtifactComponent) -> ArtifactObservation {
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

fn all_artifacts() -> Vec<ArtifactObservation> {
    ARTIFACT_RULES.iter().map(|r| artifact(r.component)).collect()
}

fn integrity_refusal(obs: &[ArtifactObservation]) -> &'static str {
    let (k, c) = kc(check_artifacts(obs));
    assert_eq!(k, ErrorKind::Integrity);
    c
}

#[test]
fn artifact_rules_match_the_od06_5_2_table() {
    use ArtifactComponent::*;
    let row = |c| ARTIFACT_RULES.iter().find(|r| r.component == c).copied().unwrap();
    assert_eq!(ARTIFACT_RULES.len(), 7);
    assert_eq!((row(Broker).path, row(Broker).mode), (Some("/usr/local/libexec/qa-agent-controller-v1"), 0o755));
    assert!(row(Broker).no_file_capability && row(Broker).protected_ancestors && row(Broker).protected_libraries);
    assert_eq!((row(ConfigDir).kind, row(ConfigDir).mode), (Some(ObservedKind::Directory), 0o700));
    assert_eq!((row(Enrollment).path, row(Enrollment).mode), (Some("/etc/qa-agent-controller-v1/enrollment.json"), 0o600));
    assert_eq!((row(CompatibilityDir).kind, row(CompatibilityDir).mode), (Some(ObservedKind::Directory), 0o755));
    assert_eq!((row(CompatibilityRecord).mode, row(CompatibilityRecord).protected_ancestors), (0o644, true));
    assert_eq!((row(InvocationRule).path, row(InvocationRule).mode), (None, 0o440));
    assert_eq!((row(StateDir).path, row(StateDir).mode), (Some("/var/lib/qa-agent-controller-v1"), 0o700));
}

#[test]
fn consistent_artifacts_are_accepted() {
    assert!(check_artifacts(&all_artifacts()).is_ok());
    // Observation order does not matter.
    let mut rev = all_artifacts();
    rev.reverse();
    assert!(check_artifacts(&rev).is_ok());
}

#[test]
fn artifact_refusals() {
    use ArtifactComponent::*;
    let set = |c: ArtifactComponent, f: fn(&mut ArtifactObservation)| {
        let mut v = all_artifacts();
        f(v.iter_mut().find(|o| o.component == c).unwrap());
        v
    };
    let cases: Vec<(Vec<ArtifactObservation>, &str)> = vec![
        // Runner-controlled or replaced broker/config.
        (set(Broker, |o| o.uid = Some(1001)), "INTEGRITY_OWNER"),
        (set(Enrollment, |o| o.gid = Some(1001)), "INTEGRITY_OWNER"),
        (set(Broker, |o| o.kind = Some(ObservedKind::Symlink)), "INTEGRITY_TYPE"),
        (set(CompatibilityRecord, |o| o.kind = Some(ObservedKind::Directory)), "INTEGRITY_TYPE"),
        (set(StateDir, |o| o.kind = Some(ObservedKind::Regular)), "INTEGRITY_TYPE"),
        // Exact permission bits, including set-id and sticky bits.
        (set(Broker, |o| o.mode = Some(0o4755)), "INTEGRITY_MODE"),
        (set(Broker, |o| o.mode = Some(0o775)), "INTEGRITY_MODE"),
        (set(Enrollment, |o| o.mode = Some(0o644)), "INTEGRITY_MODE"),
        (set(ConfigDir, |o| o.mode = Some(0o755)), "INTEGRITY_MODE"),
        (set(CompatibilityRecord, |o| o.mode = Some(0o666)), "INTEGRITY_MODE"),
        (set(InvocationRule, |o| o.mode = Some(0o444)), "INTEGRITY_MODE"),
        (set(StateDir, |o| o.mode = Some(0o1700)), "INTEGRITY_MODE"),
        (set(Broker, |o| o.file_capability = Some(true)), "INTEGRITY_FILE_CAPABILITY"),
        (set(Broker, |o| o.protected_ancestors = Some(false)), "INTEGRITY_ANCESTORS"),
        (set(Broker, |o| o.protected_libraries = Some(false)), "INTEGRITY_LIBRARIES"),
        (set(CompatibilityRecord, |o| o.protected_ancestors = Some(false)), "INTEGRITY_ANCESTORS"),
        (set(InvocationRule, |o| o.protected_ancestors = Some(false)), "INTEGRITY_ANCESTORS"),
        // Missing observations (AC-B5-04).
        (set(Broker, |o| o.kind = None), "INTEGRITY_OBSERVATION_MISSING"),
        (set(Broker, |o| o.file_capability = None), "INTEGRITY_OBSERVATION_MISSING"),
        (set(Broker, |o| o.protected_libraries = None), "INTEGRITY_OBSERVATION_MISSING"),
        (set(Enrollment, |o| o.mode = None), "INTEGRITY_OBSERVATION_MISSING"),
        (set(StateDir, |o| o.uid = None), "INTEGRITY_OBSERVATION_MISSING"),
        (set(CompatibilityRecord, |o| o.protected_ancestors = None), "INTEGRITY_OBSERVATION_MISSING"),
    ];
    for (i, (v, want)) in cases.iter().enumerate() {
        assert_eq!(integrity_refusal(v), *want, "case {i}");
    }
    // A missing component and a duplicated component.
    let mut missing = all_artifacts();
    missing.retain(|o| o.component != InvocationRule);
    assert_eq!(integrity_refusal(&missing), "INTEGRITY_OBSERVATION_MISSING");
    let mut dup = all_artifacts();
    dup.push(artifact(Enrollment));
    assert_eq!(integrity_refusal(&dup), "INTEGRITY_DUPLICATE_OBSERVATION");
    assert_eq!(integrity_refusal(&[]), "INTEGRITY_OBSERVATION_MISSING");
    // Properties a row does not constrain are not required.
    let relaxed = set(ConfigDir, |o| {
        o.file_capability = None;
        o.protected_ancestors = None;
        o.protected_libraries = None;
    });
    assert!(check_artifacts(&relaxed).is_ok());
}

#[test]
fn broker_self_digest_and_compatibility_integrity_reuse_b1_models() {
    let e = enrollment();
    let r = parse_compatibility_record(RECORD).unwrap();
    assert!(check_broker_self_digest(&r, &r.broker_sha256).is_ok());
    assert!(check_compatibility_integrity(&e, &r, &r.broker_sha256).is_ok());
    let other = format!("sha256:{}", "0".repeat(64));
    assert_ne!(other, r.broker_sha256);
    assert_eq!(kc(check_broker_self_digest(&r, &other)), (ErrorKind::Integrity, "INTEGRITY_BROKER_DIGEST"));
    for bad in ["", "sha256:", "SHA256:00", "sha256:XYZ"] {
        assert_eq!(kc(check_broker_self_digest(&r, bad)), (ErrorKind::Integrity, "INTEGRITY_BROKER_DIGEST_FORMAT"));
    }
    // The existing B1 binding is applied first: a stale enrollment refuses
    // with its B1 code even when the broker digest matches.
    let mut stale = e.clone();
    stale.compatibility_digest = other.clone();
    assert_eq!(kc(check_compatibility_integrity(&stale, &r, &r.broker_sha256)).1, "COMPATIBILITY_DIGEST_MISMATCH");
    assert_eq!(kc(check_compatibility_integrity(&e, &r, &other)).1, "INTEGRITY_BROKER_DIGEST");
}

#[test]
fn c1a_composition_checks_integrity_before_the_caller() {
    let e = enrollment();
    assert!(check_c1a(&all_artifacts(), &e, &good()).is_ok());
    // Both fail: the artifact refusal comes first.
    let mut arts = all_artifacts();
    arts[0].uid = Some(1001);
    let bad_caller = CallerObservation { euid: Some(1001), ..good() };
    assert_eq!(kc(check_c1a(&arts, &e, &bad_caller)), (ErrorKind::Integrity, "INTEGRITY_OWNER"));
    assert_eq!(kc(check_c1a(&all_artifacts(), &e, &bad_caller)), (ErrorKind::Caller, "CALLER_NOT_ROOT"));
    // The enrolled caller of the existing B1 model is what the caller is
    // compared with.
    let mut other = e.clone();
    other.caller.uid = 2000;
    assert_eq!(kc(check_c1a(&all_artifacts(), &other, &good())), (ErrorKind::Caller, "CALLER_PEER_IDENTITY"));
}

#[test]
fn b5_sources_define_no_authentication_or_authority_result() {
    // AC-B5-05: the B5 modules expose no type or function that represents
    // authentication or authority, and never touch the host (the crate-wide
    // portability guard also applies).
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for f in ["observation.rs", "caller.rs", "integrity.rs"] {
        let src = std::fs::read_to_string(dir.join(f)).unwrap();
        let code: String = src.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
        for word in ["Authenticated", "authenticated", "Authority", "authority", "Authorized", "authorized", "grant", "Grant", "execute", "Execute"] {
            assert!(!code.contains(word), "{f} contains `{word}` in code");
        }
        assert!(code.contains("#![forbid(unsafe_code)]"));
    }
}
