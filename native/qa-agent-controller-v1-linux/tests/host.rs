//! OD-06 §5.6 live checks (AC-B4-08): N1 (procfs part), N5 (anchor), F1,
//! F2, W1–W4, W3 and W5 (owners and modes), plus the fail-closed path of
//! the checks that need privilege (N1 PID-namespace part, N2, N3: O-B4-P1;
//! the W5 leaf listing: O-B4-P2). Real locations are only read.

mod common;

use common::*;
use qa_agent_controller_v1::enrollment::{FsType, WorkloadStorage};
use qa_agent_controller_v1_linux::fsx;
use qa_agent_controller_v1_linux::hostns;
use qa_agent_controller_v1_linux::mountinfo::{self, MountEntry};
use qa_agent_controller_v1_linux::refusal::{Check, Ineligible};
use qa_agent_controller_v1_linux::roots;
use qa_agent_controller_v1_linux::storage::{self, WorkloadAnchor, STATE_DIR, WORKLOAD_B};
use std::os::fd::{AsFd, AsRawFd};

fn cc<T: std::fmt::Debug>(r: Result<T, Ineligible>) -> (Check, &'static str) {
    let e = r.unwrap_err();
    (e.check, e.code)
}

#[test]
fn n1_procfs_anchor() {
    assert!(hostns::n1_procfs().is_ok());
    assert_eq!(cc(hostns::n1_procfs_at("/sys")), (Check::N1, "NOT_PROCFS"));
    assert_eq!(cc(hostns::n1_procfs_at("/proc/sys")), (Check::N1, "NOT_MOUNT_ROOT"));
    assert_eq!(cc(hostns::n1_procfs_at("/proc/self")), (Check::N1, "SYMLINK"));
    assert_eq!(cc(hostns::n1_procfs_at("/proc/../proc")), (Check::N1, "PATH_NOT_CANONICAL"));
}

#[test]
fn n1_pid_namespace_n2_n3_fail_closed_without_privilege() {
    let proc = hostns::n1_procfs().unwrap();
    let r = [
        ("N1", hostns::n1_pid_namespace(&proc), Check::N1),
        ("N2", hostns::n2_mount_namespace(&proc), Check::N2),
        ("N3", hostns::n3_cgroup_namespace(&proc), Check::N3),
    ];
    for (name, res, check) in r {
        if euid() == 0 {
            assert!(res.is_ok(), "{name} as root: {res:?}");
        } else {
            let e = res.unwrap_err();
            assert_eq!((e.check, e.code), (check, "PERMISSION"), "{name}");
            println!("{name} unprivileged: INELIGIBLE PERMISSION errno {:?} (O-B4-P1)", e.errno);
        }
    }
    // The composed entry refuses at the first privileged step, in order.
    if euid() != 0 {
        assert_eq!(cc(hostns::check_host_namespaces()), (Check::N1, "PERMISSION"));
    }
}

#[test]
fn n5_cgroup2_anchor() {
    assert!(hostns::is_unified_only(b"0::/init.scope\n"));
    assert!(hostns::is_unified_only(b"0::/\n"));
    for bad in [&b"0::/a\n1:name=systemd:/\n"[..], b"0::/a", b"12:cpu:/\n", b"0::\n", b"", b"0::/a\n\n"] {
        assert!(!hostns::is_unified_only(bad), "{bad:?}");
    }
    let proc = hostns::n1_procfs().unwrap();
    assert_eq!(cc(hostns::n5_cgroup_anchor_at(&proc, "/proc")), (Check::N5, "NOT_CGROUP2"));
    let r = hostns::n5_cgroup_anchor_at(&proc, hostns::CGROUP_ROOT);
    if on_vm() {
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(cc(hostns::n5_cgroup_anchor_at(&proc, "/sys/fs/cgroup/system.slice")), (Check::N5, "NOT_MOUNT_ROOT"));
    } else {
        println!("N5 anchor off the VM: {:?}", r.as_ref().map(|_| "ok"));
        skip("N5 positive");
    }
}

#[test]
fn f1_trusted_local_filesystem() {
    let base = scratch("f1");
    let w = open_dir(&base);
    let shm = fsx::open_abs_dir(Check::F1, "/dev/shm").unwrap().0;
    let t = storage::f1(w.as_fd(), &[w.as_fd()]).unwrap();
    assert!(fsx::in_allowlist(t));
    assert_eq!(cc(storage::f1(shm.as_fd(), &[])), (Check::F1, "NOT_ALLOWLISTED"));
    assert_eq!(cc(storage::f1(w.as_fd(), &[shm.as_fd()])), (Check::F1, "ROOT_TYPE_DIFFERS"));
}

#[test]
fn f2_controller_state_filesystem() {
    assert_eq!(cc(storage::f2_at("/dev/shm")), (Check::F2, "NOT_ALLOWLISTED"));
    assert_eq!(cc(storage::f2_at("/run")), (Check::F2, "NOT_ALLOWLISTED"));
    if on_vm() {
        // O_PATH needs search permission on the parents only, so the 0700
        // root-owned state directory is checkable unprivileged.
        let a = storage::check_state_filesystem().unwrap();
        println!("F2 {STATE_DIR}: dev {}", a.dev());
    } else {
        skip("F2 positive on the state directory");
    }
}

#[test]
fn mountinfo_parser_and_w1_rule() {
    let line = |id: u32, mm: &str, root: &str, mp: &str| format!("{id} 1 {mm} {root} {mp} rw,nosuid shared:1 - ext4 /dev/vdb rw\n");
    let t = [line(20, "8:1", "/", "/"), line(30, "254:16", "/", "/var/lib/qa-agent-workload-v1")].concat();
    let e = mountinfo::parse(t.as_bytes()).unwrap();
    assert_eq!(e[1], MountEntry { major: 254, minor: 16, root: b"/".to_vec(), mount_point: b"/var/lib/qa-agent-workload-v1".to_vec() });
    let b = b"/var/lib/qa-agent-workload-v1";
    assert!(mountinfo::check_single_mount(&e, 254, 16, b).is_ok());
    assert_eq!(mountinfo::check_single_mount(&e, 254, 17, b), Err("MOUNT_NOT_FOUND"));
    let alias = [t.clone(), line(31, "254:16", "/", "/mnt/alias")].concat();
    assert_eq!(mountinfo::check_single_mount(&mountinfo::parse(alias.as_bytes()).unwrap(), 254, 16, b), Err("MOUNT_ALIAS"));
    let sub = [line(20, "8:1", "/", "/"), line(30, "254:16", "/sub", "/var/lib/qa-agent-workload-v1")].concat();
    assert_eq!(mountinfo::check_single_mount(&mountinfo::parse(sub.as_bytes()).unwrap(), 254, 16, b), Err("MOUNT_ROOT_NOT_SLASH"));
    let other = [line(20, "8:1", "/", "/"), line(30, "254:16", "/", "/elsewhere")].concat();
    assert_eq!(mountinfo::check_single_mount(&mountinfo::parse(other.as_bytes()).unwrap(), 254, 16, b), Err("MOUNT_POINT_MISMATCH"));
    // Escapes and strictness.
    assert_eq!(mountinfo::unescape(br"/a\040b\134c").unwrap(), b"/a b\\c");
    for bad in [&br"/a\04"[..], br"/a\08x", br"/a\x"] {
        assert!(mountinfo::unescape(bad).is_err());
    }
    for bad in [
        "",
        "20 1 8:1 / / rw - ext4 /dev/vda rw",
        "20 1 8:1 / / rw shared:1 ext4 /dev/vda rw\n",
        "20 1 8:1 / /  rw - ext4 /dev/vda rw\n",
        "20 1 81 / / rw - ext4 /dev/vda rw\n",
        "020 1 8:1 / / rw - ext4 /dev/vda rw\n",
        "20 1 8:1 x / rw - ext4 /dev/vda rw\n",
        "20 1 8:1 / / rw - ext4 /dev/vda rw extra\n",
    ] {
        assert!(mountinfo::parse(bad.as_bytes()).is_err(), "{bad:?}");
    }
    // The live table of this host parses strictly.
    let proc = hostns::n1_procfs().unwrap();
    let live = storage::read_mountinfo(&proc).unwrap();
    assert!(!live.is_empty());
}

#[test]
fn w_checks_negative_vectors_on_non_b_locations() {
    let base = scratch("wneg");
    let fake = WorkloadAnchor::open_at(s(&base)).unwrap();
    let proc = hostns::n1_procfs().unwrap();
    let mounts = storage::read_mountinfo(&proc).unwrap();
    assert_eq!(cc(storage::w1(&fake, s(&base), &mounts, &[])), (Check::W1, "NOT_MOUNT_ROOT"));
    assert_eq!(cc(storage::w2(&fake, FsType::Xfs)), (Check::W2, "TYPE_MISMATCH"));
    assert_eq!(cc(storage::w3_size(&fake, 1)), (Check::W3, "SIZE_BOUND"));
    assert_eq!(cc(storage::w3_free(&fake, u64::MAX)), (Check::W3, "FREE_SPACE"));
    assert_eq!(cc(storage::w5_structural(&fake, FsType::Ext4)), (Check::W5, "B_OWNER_MODE"));
    // "/" is a mount root but shares its device with "/" itself.
    let slash = WorkloadAnchor::open_at("/").unwrap();
    let sd = slash.meta().dev();
    let r = storage::w1(&slash, "/", &mounts, &[sd]);
    assert!(r.is_err(), "{r:?}");
    if on_vm() {
        // The VM root filesystem is mounted without nosuid.
        assert_eq!(cc(storage::w4(&fake)), (Check::W4, "MOUNT_OPTIONS"));
    }
}

#[test]
fn w_checks_on_the_real_workload_storage() {
    if !on_vm() {
        skip("W1-W5 on B");
        return;
    }
    let proc = hostns::n1_procfs().unwrap();
    let b = WorkloadAnchor::open_at(WORKLOAD_B).unwrap();
    let mounts = storage::read_mountinfo(&proc).unwrap();
    let slash = roots::observe_workspace("/").unwrap();
    let w = roots::observe_workspace("/srv/qa-workspace").unwrap();
    let state = storage::check_state_filesystem().unwrap();
    let others = [slash.meta().dev(), w.meta().dev(), state.dev()];
    // W1.
    storage::w1(&b, WORKLOAD_B, &mounts, &others).unwrap();
    assert_eq!(cc(storage::w1(&b, WORKLOAD_B, &mounts, &[b.meta().dev()])), (Check::W1, "DEV_NOT_DISTINCT"));
    assert_eq!(cc(storage::w1(&b, "/elsewhere", &mounts, &others)), (Check::W1, "MOUNT_POINT_MISMATCH"));
    // W2.
    storage::w2(&b, FsType::Ext4).unwrap();
    assert_eq!(cc(storage::w2(&b, FsType::Xfs)), (Check::W2, "TYPE_MISMATCH"));
    // W3 (B is 1.5 GiB).
    storage::w3_size(&b, 2_147_483_648).unwrap();
    assert_eq!(cc(storage::w3_size(&b, 1_073_741_824)), (Check::W3, "SIZE_BOUND"));
    storage::w3_free(&b, 67_108_864).unwrap();
    assert_eq!(cc(storage::w3_free(&b, 1_099_511_627_776)), (Check::W3, "FREE_SPACE"));
    // W4.
    storage::w4(&b).unwrap();
    // W5: B, its entries and B/workloads pass; listing the 0711 leaf parent
    // needs privilege and refuses (O-B4-P2).
    let e = storage::w5_structural(&b, FsType::Ext4).unwrap_err();
    if euid() != 0 {
        assert_eq!((e.check, e.code), (Check::W5, "PERMISSION"));
    }
    // XFS enrollment would not admit the ext4 lost+found entry.
    assert_eq!(cc(storage::w5_structural(&b, FsType::Xfs)), (Check::W5, "B_UNEXPECTED_ENTRY"));
    // Composed entry: everything up to the leaf listing passes.
    let ws = WorkloadStorage { fs_type: FsType::Ext4, max_bytes: 2_147_483_648, min_free_bytes: 67_108_864 };
    let r = storage::check_workload_storage(&proc, &ws, w.meta().dev(), state.dev());
    if euid() != 0 {
        assert_eq!(cc(r), (Check::W5, "PERMISSION"));
    }
    println!("W1-W4 and W3 pass on B; W5 leaf listing INELIGIBLE PERMISSION unprivileged (O-B4-P2)");
}

#[test]
fn every_descriptor_is_close_on_exec() {
    let base = scratch("cloexec");
    std::fs::write(base.join("f"), b"x").unwrap();
    let (d, _) = fsx::open_abs_dir(Check::Walk, s(&base)).unwrap();
    let (sub, _) = fsx::open_dir_beneath(Check::Walk, fsx::open_abs_dir(Check::Walk, "/").unwrap().0.as_fd(), "tmp")
        .or_else(|_| fsx::open_abs_dir(Check::Walk, "/tmp"))
        .unwrap();
    let f = fsx::open_read_beneath(Check::Walk, d.as_fd(), "f").unwrap();
    let proc = hostns::n1_procfs().unwrap();
    for fd in [d.as_raw_fd(), sub.as_raw_fd(), f.as_raw_fd(), proc.fd().as_raw_fd()] {
        let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{fd}")).unwrap();
        let flags = info.lines().find_map(|l| l.strip_prefix("flags:")).unwrap().trim();
        let v = u32::from_str_radix(flags, 8).unwrap();
        assert!(v & 0o2_000_000 != 0, "fd {fd} lacks O_CLOEXEC ({flags})");
    }
}
