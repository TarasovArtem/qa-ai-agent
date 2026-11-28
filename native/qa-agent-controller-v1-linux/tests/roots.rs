//! OD-06 §5.5 live checks (AC-B4-07): M1, M2, M3, M4, overlap rules 1–3 and
//! the canonical comparison procedure. Unprivileged: M3/M4 positive vectors
//! run on runner-owned scratch trees; M1 positive runs read-only on the
//! real W of the WP2 VM. The end-to-end positive procedure over the real W
//! with an enrolled runner-owned root below it needs operator provisioning
//! and is the outstanding obligation O-B4-P4.

mod common;

use common::*;
use qa_agent_controller_v1::enrollment::{parse_enrollment, Workspace};
use qa_agent_controller_v1::request::Root;
use qa_agent_controller_v1_linux::refusal::Check;
use qa_agent_controller_v1_linux::roots::{self, RootFacts};

const REAL_W: &str = "/srv/qa-workspace";

fn ws_of(path: &str, a: &roots::DirAnchor) -> Workspace {
    Workspace { path: path.to_owned(), dev: a.meta().dev().to_string(), ino: a.meta().ino().to_string() }
}

#[test]
fn m2_requires_a_root_strictly_beneath_w() {
    assert_eq!(roots::m2_segments("/srv/w", "/srv/w/a/b").unwrap(), ["a", "b"]);
    assert_eq!(roots::m2_segments("/", "/a").unwrap_err().code, "NOT_BENEATH_WORKSPACE");
    for r in ["/srv/w", "/srv/wx/a", "/srv", "/other/a", "srv/w/a", "/srv/w/./a", "/srv/w/a/"] {
        let e = roots::m2_segments("/srv/w", r).unwrap_err();
        assert_eq!((e.check, e.code), (Check::M2, "NOT_BENEATH_WORKSPACE"), "{r}");
    }
}

#[test]
fn m3_and_m4_positive_on_a_scratch_tree() {
    let base = scratch("m3");
    std::fs::create_dir_all(base.join("w/a/b")).unwrap();
    let wp = base.join("w");
    let w = roots::observe_workspace(s(&wp)).unwrap();
    let r = roots::m3_walk(&w, &["a", "b"]).unwrap();
    let a = roots::observe_workspace(s(&wp.join("a"))).unwrap();
    assert_eq!(r.ancestors(), [(w.meta().dev(), w.meta().ino()), (a.meta().dev(), a.meta().ino())]);
    assert_eq!(r.meta().mnt_id(), w.meta().mnt_id());
    let enrolled = Root {
        path: format!("{}/a/b", s(&wp)),
        dev: r.meta().dev().to_string(),
        ino: r.meta().ino().to_string(),
        digest: String::new(),
    };
    assert!(roots::m4(&r, &enrolled, &w).is_ok());
    let wrong = Root { ino: (r.meta().ino() + 1).to_string(), ..enrolled.clone() };
    let e = roots::m4(&r, &wrong, &w).unwrap_err();
    assert_eq!((e.check, e.code), (Check::M4, "IDENTITY_MISMATCH"));
    let wrong_dev = Root { dev: (r.meta().dev() + 1).to_string(), ..enrolled };
    assert_eq!(roots::m4(&r, &wrong_dev, &w).unwrap_err().code, "IDENTITY_MISMATCH");
}

/// D-04b (WP3-B B7A): live root identity on a runner-owned scratch tree.
#[test]
fn live_root_identity_d04b() {
    use qa_agent_controller_v1::root_identity;
    let base = scratch("d04b");
    std::fs::create_dir_all(base.join("w/a/b")).unwrap();
    let wp = base.join("w");
    let w = roots::observe_workspace(s(&wp)).unwrap();
    let r = roots::m3_walk(&w, &["a", "b"]).unwrap();
    let walked = format!("{}/a/b", s(&wp));
    let mut claimed = Root {
        path: walked.clone(),
        dev: r.meta().dev().to_string(),
        ino: r.meta().ino().to_string(),
        digest: String::new(),
    };
    claimed.digest = root_identity::digest(&claimed).unwrap();
    assert!(roots::live_root_identity(&r, &walked, &claimed).is_ok());
    let rc = |c: &Root, walked: &str| {
        let e = roots::live_root_identity(&r, walked, c).unwrap_err();
        assert_eq!(e.check, Check::RootIdentity);
        e.code
    };
    // A stale or foreign digest.
    let stale = Root { digest: format!("sha256:{}", "0".repeat(64)), ..claimed.clone() };
    assert_eq!(rc(&stale, &walked), "ROOT_IDENTITY_MISMATCH");
    // The claimed path is not the walked path (the walk reached R by another
    // path), even with a digest consistent with the claimed record.
    let mut other_path = Root { path: format!("{}/a/c", s(&wp)), ..claimed.clone() };
    other_path.digest = root_identity::digest(&other_path).unwrap();
    assert_eq!(rc(&other_path, &walked), "ROOT_PATH_MISMATCH");
    // The claimed dev/ino are not R's live dev/ino, even with a consistent digest.
    for (dev, ino) in [(r.meta().dev() + 1, r.meta().ino()), (r.meta().dev(), r.meta().ino() + 1)] {
        let mut c = Root { dev: dev.to_string(), ino: ino.to_string(), ..claimed.clone() };
        c.digest = root_identity::digest(&c).unwrap();
        assert_eq!(rc(&c, &walked), "ROOT_DEV_INO_MISMATCH");
    }
    // A different directory reached by the walk does not carry R's identity.
    let a = roots::m3_walk(&w, &["a"]).unwrap();
    assert_eq!(roots::live_root_identity(&a, &walked, &claimed).unwrap_err().code, "ROOT_DEV_INO_MISMATCH");
}

#[test]
fn m3_negative_vectors() {
    let base = scratch("m3neg");
    std::fs::create_dir_all(base.join("w/a/b")).unwrap();
    std::fs::write(base.join("w/file"), b"x").unwrap();
    std::os::unix::fs::symlink("a", base.join("w/link")).unwrap();
    let w = roots::observe_workspace(s(&base.join("w"))).unwrap();
    let cases: [(&[&str], &str); 4] = [
        (&["link", "b"], "SYMLINK"),
        (&["a", "missing"], "NOT_FOUND"),
        (&["file"], "NOT_DIRECTORY"),
        (&["a", ".."], "MOUNT_CROSSING"),
    ];
    for (segs, want) in cases {
        let e = roots::m3_walk(&w, segs).unwrap_err();
        assert_eq!((e.check, e.code), (Check::M3, want), "{segs:?}");
    }
    // No-cross-mount resolution: a walk from / into the /proc mount.
    let slash = roots::observe_workspace("/").unwrap();
    let e = roots::m3_walk(&slash, &["proc"]).unwrap_err();
    assert_eq!((e.check, e.code), (Check::M3, "MOUNT_CROSSING"));
    if on_vm() {
        // B is a separate mount below /var/lib on the WP2 VM.
        let vl = roots::observe_workspace("/var/lib").unwrap();
        assert_eq!(roots::m3_walk(&vl, &["qa-agent-workload-v1"]).unwrap_err().code, "MOUNT_CROSSING");
    } else {
        skip("M3 mount crossing into B");
    }
}

#[test]
fn m1_negative_vectors() {
    // Runner-owned scratch W.
    let base = scratch("m1");
    std::fs::create_dir_all(base.join("w")).unwrap();
    let wp = base.join("w");
    let w = roots::observe_workspace(s(&wp)).unwrap();
    let e = roots::m1_verify(&w, &ws_of(s(&wp), &w)).unwrap_err();
    assert_eq!((e.check, e.code), (Check::M1, "NOT_ROOT_OWNED"));
    // Identity mismatch is checked first.
    let mut bad = ws_of(s(&wp), &w);
    bad.ino = (w.meta().ino() + 1).to_string();
    assert_eq!(roots::m1_verify(&w, &bad).unwrap_err().code, "IDENTITY_MISMATCH");
    // Root-owned but other-writable: /tmp (1777).
    let t = roots::observe_workspace("/tmp").unwrap();
    assert_eq!(t.meta().uid(), 0);
    assert_eq!(roots::m1_verify(&t, &ws_of("/tmp", &t)).unwrap_err().code, "WRITABLE");
    // A symlink component in the W path.
    std::os::unix::fs::symlink("w", base.join("wl")).unwrap();
    let e = roots::observe_workspace(s(&base.join("wl"))).unwrap_err();
    assert_eq!((e.check, e.code), (Check::M1, "SYMLINK"));
    // A non-canonical path.
    assert_eq!(roots::observe_workspace("/srv/../srv").unwrap_err().code, "PATH_NOT_CANONICAL");
}

#[test]
fn m1_positive_on_the_real_workspace_anchor() {
    if !on_vm() {
        skip("M1 positive on /srv/qa-workspace");
        return;
    }
    let w = roots::observe_workspace(REAL_W).unwrap();
    let ws = ws_of(REAL_W, &w);
    assert!(roots::m1_verify(&w, &ws).is_ok());
    let again = roots::m1(&ws).unwrap();
    assert_eq!((again.meta().dev(), again.meta().ino()), (w.meta().dev(), w.meta().ino()));
    println!("M1 real W dev={} ino={} mode={:o} uid={}", ws.dev, ws.ino, w.meta().perm(), w.meta().uid());
}

#[test]
fn overlap_rules_one_to_three() {
    let anc_a = [(1, 10)];
    let anc_b = [(1, 10), (1, 20)];
    let a = RootFacts { path: "/w/a", dev: 1, ino: 20, ancestors: &anc_a };
    let b = RootFacts { path: "/w/a/b", dev: 1, ino: 30, ancestors: &anc_b };
    let c = RootFacts { path: "/w/ab", dev: 1, ino: 40, ancestors: &anc_a };
    let a2 = RootFacts { path: "/w/a", dev: 1, ino: 99, ancestors: &anc_a };
    let alias = RootFacts { path: "/w/z", dev: 1, ino: 20, ancestors: &anc_a };
    let anc_alias = [(1, 10), (1, 30)];
    let under_alias = RootFacts { path: "/w/y/q", dev: 1, ino: 50, ancestors: &anc_alias };
    assert!(roots::overlap(&a, &a2), "rule 1: same canonical path");
    assert!(roots::overlap(&a, &b) && roots::overlap(&b, &a), "rule 2: ancestor path");
    assert!(!roots::overlap(&a, &c), "/w/a and /w/ab are disjoint");
    assert!(roots::overlap(&a, &alias), "rule 3: equal dev/ino");
    assert!(roots::overlap(&b, &under_alias) && roots::overlap(&under_alias, &b), "rule 3: ancestor dev/ino");
}

fn enrollment_with_workspace(ws: Workspace) -> qa_agent_controller_v1::enrollment::Enrollment {
    let bytes = include_bytes!("../../qa-agent-controller-v1/tests/vectors/b1-enrollment.json");
    let mut e = parse_enrollment(bytes).unwrap();
    e.workspace = ws;
    e
}

#[test]
fn procedure_fails_closed_in_contract_order() {
    // (a) M1 first: a runner-owned scratch W refuses before any root is walked.
    let base = scratch("proc");
    std::fs::create_dir_all(base.join("w")).unwrap();
    let wp = base.join("w");
    let w = roots::observe_workspace(s(&wp)).unwrap();
    let e = roots::root_procedure(&enrollment_with_workspace(ws_of(s(&wp), &w))).unwrap_err();
    assert_eq!((e.check, e.code), (Check::M1, "NOT_ROOT_OWNED"));
    if !on_vm() {
        skip("procedure over the real W");
        return;
    }
    // On the VM the real W passes M1 and F1(W); the vector's enrolled root
    // /srv/qa-workspace/qa-agent-demo passes M2, and M3 then refuses because
    // no root is provisioned below W (O-B4-P4). If one exists, its live
    // identity cannot equal the vector's, so M4 refuses instead.
    let rw = roots::observe_workspace(REAL_W).unwrap();
    let e = roots::root_procedure(&enrollment_with_workspace(ws_of(REAL_W, &rw))).unwrap_err();
    let provisioned = std::fs::symlink_metadata("/srv/qa-workspace/qa-agent-demo").is_ok();
    let want = if provisioned { (Check::M4, "IDENTITY_MISMATCH") } else { (Check::M3, "NOT_FOUND") };
    assert_eq!((e.check, e.code), want);
    println!("procedure over real W refused at {:?} {} (root provisioned: {provisioned})", e.check, e.code);
}
