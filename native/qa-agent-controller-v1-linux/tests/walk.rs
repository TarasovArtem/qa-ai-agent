//! D-01 live walk (AC-B4-06; amendment A2.1, A2.3 and its OQ-2 amendment;
//! AC-OQ2-07 streaming with bounded memory). Unprivileged: fixtures are
//! runner-owned scratch trees; the device and mount refusal classes are
//! exercised on existing host objects (`/dev/null`, the `/proc` mount),
//! read-only.

mod common;

use common::*;
use qa_agent_controller_v1::digest::h_bytes;
use qa_agent_controller_v1::fingerprint::{compute, TreeProfile};
use qa_agent_controller_v1_linux::fsx;
use qa_agent_controller_v1_linux::hostns::{self, ProcAnchor};
use qa_agent_controller_v1_linux::refusal::Check;
use qa_agent_controller_v1_linux::walk::{self, HASH_BUFFER_BYTES};
use std::fs::{File, OpenOptions};
use std::io::{Cursor, Write};
use std::os::fd::AsFd;
use std::path::Path;

fn code<T: std::fmt::Debug>(r: qa_agent_controller_v1_linux::refusal::Result<T>) -> &'static str {
    let e = r.unwrap_err();
    assert_eq!(e.check, Check::Walk);
    e.code
}

/// The verified N1 procfs anchor the read phase reopens through.
fn proc() -> ProcAnchor {
    hostns::n1_procfs().unwrap()
}

fn browser_digest(top: &Path) -> qa_agent_controller_v1_linux::refusal::Result<String> {
    walk::fingerprint_browser_tree_at(s(top), &proc()).map(|(_, d)| d)
}

fn sparse(p: &Path, len: u64) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    File::create(p).unwrap().set_len(len).unwrap();
}

#[test]
fn root_walk_streamed_digest_equals_portable_digest() {
    let base = scratch("pw");
    make_pw_root(&base);
    let fd = open_dir(&base);
    let p = proc();
    let (entries, d) = walk::fingerprint_playwright_root(fd.as_fd(), &p).unwrap();
    let files = pw_files();
    let pairs: Vec<(&str, &[u8])> = files.iter().map(|(p, b)| (*p, b.as_slice())).collect();
    let (pe, pd) = compute(TreeProfile::PlaywrightRoot, &pairs).unwrap();
    assert_eq!(entries, pe);
    assert_eq!(d, pd);
    assert_eq!(entries.len(), 11, "files outside A2.1 F are not walked");
    assert_eq!(walk::verify_root_fingerprint(fd.as_fd(), &p, &pd).unwrap(), pe);
    let other = h_bytes(b"other");
    assert_eq!(code(walk::verify_root_fingerprint(fd.as_fd(), &p, &other)), "FINGERPRINT_MISMATCH");
}

#[test]
fn every_package_directory_is_mandatory() {
    // Approved disposition of I-B4-2: each A2.1 package directory, and each
    // component leading to it, must exist; a missing one refuses.
    for missing in [
        "node_modules/playwright",
        "node_modules/playwright-core",
        "node_modules/@playwright/test",
        "node_modules/@playwright",
        "node_modules",
    ] {
        let base = scratch("pw-missing");
        make_pw_root(&base);
        std::fs::remove_dir_all(base.join(missing)).unwrap();
        assert_eq!(code(walk::walk_playwright_root(open_dir(&base).as_fd())), "PACKAGE_TREE_MISSING", "{missing}");
    }
    // An empty but present package directory is admitted (it adds no file).
    let base = scratch("pw-empty");
    make_pw_root(&base);
    std::fs::remove_dir_all(base.join("node_modules/playwright")).unwrap();
    std::fs::create_dir(base.join("node_modules/playwright")).unwrap();
    let (entries, d) = walk::fingerprint_playwright_root(open_dir(&base).as_fd(), &proc()).unwrap();
    let files: Vec<_> = pw_files().into_iter().filter(|(p, _)| !p.starts_with("node_modules/playwright/")).collect();
    let pairs: Vec<(&str, &[u8])> = files.iter().map(|(p, b)| (*p, b.as_slice())).collect();
    assert_eq!((entries, d), compute(TreeProfile::PlaywrightRoot, &pairs).unwrap());
    // A package path component that is a regular file refuses by type.
    let base = scratch("pw-notdir");
    make_pw_root(&base);
    std::fs::remove_dir_all(base.join("node_modules/playwright-core")).unwrap();
    std::fs::write(base.join("node_modules/playwright-core"), b"x").unwrap();
    assert_eq!(code(walk::walk_playwright_root(open_dir(&base).as_fd())), "NOT_DIRECTORY");
}

#[test]
fn root_walk_refusals() {
    // Required root file missing.
    let base = scratch("pw-req");
    make_pw_root(&base);
    std::fs::remove_file(base.join("playwright.config.js")).unwrap();
    assert_eq!(code(walk::walk_playwright_root(open_dir(&base).as_fd())), "FINGERPRINT_REQUIRED_FILE_MISSING");
    // Required package member missing.
    let base = scratch("pw-req2");
    make_pw_root(&base);
    std::fs::remove_file(base.join("node_modules/@playwright/test/cli.js")).unwrap();
    assert_eq!(code(walk::walk_playwright_root(open_dir(&base).as_fd())), "FINGERPRINT_REQUIRED_FILE_MISSING");
    // A package tree that is a symlink.
    let base = scratch("pw-link");
    make_pw_root(&base);
    std::fs::remove_dir_all(base.join("node_modules/playwright")).unwrap();
    std::os::unix::fs::symlink(base.join("node_modules/playwright-core"), base.join("node_modules/playwright")).unwrap();
    assert_eq!(code(walk::walk_playwright_root(open_dir(&base).as_fd())), "SYMLINK");
    // A root file that is a symlink.
    let base = scratch("pw-link2");
    make_pw_root(&base);
    std::fs::remove_file(base.join("package.json")).unwrap();
    std::os::unix::fs::symlink(base.join("package-lock.json"), base.join("package.json")).unwrap();
    assert_eq!(code(walk::walk_playwright_root(open_dir(&base).as_fd())), "SYMLINK");
    // A hard link inside a package tree.
    let base = scratch("pw-hard");
    make_pw_root(&base);
    std::fs::hard_link(base.join("package.json"), base.join("node_modules/playwright/lib/h.js")).unwrap();
    assert_eq!(code(walk::walk_playwright_root(open_dir(&base).as_fd())), "HARD_LINK");
}

fn browser_tree(tag: &str) -> std::path::PathBuf {
    fill_browser_tree(scratch(tag))
}

fn fill_browser_tree(base: std::path::PathBuf) -> std::path::PathBuf {
    write(&base, "chrome-linux64/chrome", b"\x7fELF synthetic");
    write(&base, "chrome-linux64/locales/en-US.pak", b"pak");
    write(&base, "chrome-linux64/lib/libx.so", &vec![3u8; 150_000]);
    write(&base, "INSTALLATION_COMPLETE", b"");
    base
}

#[test]
fn browser_walk_streamed_digest_equals_portable_digest() {
    let base = browser_tree("br");
    let p = proc();
    let (entries, d) = walk::fingerprint_browser_tree_at(s(&base), &p).unwrap();
    let pairs: Vec<(&str, Vec<u8>)> = vec![
        ("INSTALLATION_COMPLETE", vec![]),
        ("chrome-linux64/chrome", b"\x7fELF synthetic".to_vec()),
        ("chrome-linux64/lib/libx.so", vec![3u8; 150_000]),
        ("chrome-linux64/locales/en-US.pak", b"pak".to_vec()),
    ];
    let refs: Vec<(&str, &[u8])> = pairs.iter().map(|(p, b)| (*p, b.as_slice())).collect();
    let (pe, pd) = compute(TreeProfile::BrowserTree, &refs).unwrap();
    assert_eq!((entries, d.clone()), (pe, pd.clone()));
    assert!(walk::verify_browser_tree(s(&base), &p, &pd).is_ok());
    assert_eq!(code(walk::verify_browser_tree(s(&base), &p, &h_bytes(b"x"))), "BROWSER_TREE_MISMATCH");
}

#[test]
fn browser_walk_refuses_each_forbidden_entry_kind() {
    let cases: [(&str, fn(&Path)); 7] = [
        ("SYMLINK", |b| std::os::unix::fs::symlink("chrome", b.join("chrome-linux64/link")).unwrap()),
        ("SYMLINK", |b| std::os::unix::fs::symlink("/etc", b.join("chrome-linux64/dirlink")).unwrap()),
        ("FIFO", |b| {
            let st = std::process::Command::new("mkfifo").arg(b.join("chrome-linux64/fifo")).status().unwrap();
            assert!(st.success());
        }),
        ("SOCKET", |b| {
            let l = std::os::unix::net::UnixListener::bind(b.join("chrome-linux64/sock")).unwrap();
            std::mem::forget(l);
        }),
        ("HARD_LINK", |b| std::fs::hard_link(b.join("chrome-linux64/chrome"), b.join("chrome-linux64/hl")).unwrap()),
        ("PPI1_SEGMENT", |b| write(b, "chrome-linux64/.hidden", b"x")),
        ("PPI1_SEGMENT", |b| write(b, "chrome-linux64/bad name/x", b"x")),
    ];
    for (i, (want, make)) in cases.iter().enumerate() {
        // Short base path: the socket case is bounded by AF_UNIX path length.
        let base = fill_browser_tree(short_scratch(&format!("n{i}")));
        make(&base);
        assert_eq!(code(browser_digest(&base)), *want, "case {i}");
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[test]
fn device_and_mount_refusal_classes_on_existing_host_objects() {
    // Device: /dev/null, classified exactly as the walk classifies entries.
    let (dev, dm) = fsx::open_abs_dir(Check::Walk, "/dev").unwrap();
    assert_eq!(code(walk::classify_entry(dev.as_fd(), "null", dm.mnt_id())), "DEVICE");
    // Mount root: /proc seen from /.
    let (slash, sm) = fsx::open_abs_dir(Check::Walk, "/").unwrap();
    assert_eq!(code(walk::classify_entry(slash.as_fd(), "proc", sm.mnt_id())), "MOUNT_ROOT");
    // Mount crossing: opening /proc beneath / without crossing a mount.
    assert_eq!(fsx::open_dir_beneath(Check::Walk, slash.as_fd(), "proc").unwrap_err().code, "MOUNT_CROSSING");
    // A tree whose top is a mount root.
    let (proc, _) = fsx::open_abs_dir(Check::Walk, "/proc").unwrap();
    assert_eq!(code(walk::walk_browser_tree(proc.as_fd())), "MOUNT_ROOT");
    // A directory on another mount than the tree's.
    let base = browser_tree("br-mnt");
    let top = open_dir(&base);
    let other_mnt = sm.mnt_id() ^ 0xFFFF;
    assert_eq!(code(walk::classify_entry(top.as_fd(), "chrome-linux64", other_mnt)), "MOUNT_CROSSING");
}

#[test]
fn limits_are_admitted_before_any_byte_is_hashed() {
    // Root per-file limit (16 MiB) through a sparse file: refused in phase 1.
    let base = scratch("lim-root-file");
    make_pw_root(&base);
    sparse(&base.join("node_modules/playwright/big.bin"), 16_777_217);
    assert_eq!(code(walk::walk_playwright_root(open_dir(&base).as_fd())), "FINGERPRINT_FILE_TOO_LARGE");
    // Root total (64 MiB): five sparse 16 MiB files.
    let base = scratch("lim-root-total");
    make_pw_root(&base);
    for i in 0..5 {
        sparse(&base.join(format!("node_modules/playwright/t{i}.bin")), 16_777_216);
    }
    assert_eq!(code(walk::walk_playwright_root(open_dir(&base).as_fd())), "FINGERPRINT_TOTAL_TOO_LARGE");
    // Browser per-file limit after the OQ-2 amendment: 512 MiB admitted,
    // 512 MiB + 1 refused (sparse; admission only, nothing is read).
    let base = browser_tree("lim-br-at");
    sparse(&base.join("chrome-linux64/huge"), 536_870_912);
    let cands = walk::walk_browser_tree(open_dir(&base).as_fd()).unwrap();
    assert!(cands.iter().any(|c| c.path == "chrome-linux64/huge" && c.meta.size() == 536_870_912));
    let base = browser_tree("lim-br-over");
    sparse(&base.join("chrome-linux64/huge"), 536_870_913);
    assert_eq!(code(walk::walk_browser_tree(open_dir(&base).as_fd())), "FINGERPRINT_FILE_TOO_LARGE");
    // Browser total (1 GiB): three sparse 512 MiB files.
    let base = browser_tree("lim-br-total");
    for i in 0..3 {
        sparse(&base.join(format!("chrome-linux64/h{i}")), 536_870_912);
    }
    assert_eq!(code(walk::walk_browser_tree(open_dir(&base).as_fd())), "FINGERPRINT_TOTAL_TOO_LARGE");
}

#[test]
fn stream_hash_equals_portable_h_across_buffer_boundaries() {
    let mut buf = vec![0u8; HASH_BUFFER_BYTES];
    for n in [0usize, 1, 65_535, 65_536, 65_537, 3 * 65_536 + 7] {
        let data: Vec<u8> = (0..n).map(|i| (i % 251) as u8).collect();
        let got = walk::stream_h(&mut Cursor::new(&data), n as u64, &mut buf).unwrap();
        assert_eq!(got, h_bytes(&data), "size {n}");
    }
    // More or fewer bytes than the admitted size refuse.
    assert_eq!(code(walk::stream_h(&mut Cursor::new(vec![1u8; 10]), 9, &mut buf)), "FRESH_BYTES");
    assert_eq!(code(walk::stream_h(&mut Cursor::new(vec![1u8; 10]), 11, &mut buf)), "FRESH_BYTES");
}

#[test]
fn bytes_changed_after_admission_refuse_as_not_fresh() {
    // Appended after admission.
    let base = browser_tree("fresh-append");
    let top = open_dir(&base);
    let cands = walk::walk_browser_tree(top.as_fd()).unwrap();
    let p = proc();
    OpenOptions::new().append(true).open(base.join("chrome-linux64/chrome")).unwrap().write_all(b"!").unwrap();
    assert_eq!(code(walk::hash_candidates(top.as_fd(), &p, &cands)), "FRESH_BYTES");
    // Replaced by another inode after admission.
    let base = browser_tree("fresh-swap");
    let top = open_dir(&base);
    let cands = walk::walk_browser_tree(top.as_fd()).unwrap();
    write(&base, "chrome-linux64/chrome.new", b"\x7fELF synthetic");
    std::fs::rename(base.join("chrome-linux64/chrome.new"), base.join("chrome-linux64/chrome")).unwrap();
    assert_eq!(code(walk::hash_candidates(top.as_fd(), &p, &cands)), "FRESH_BYTES");
    // Replaced by a symlink after admission.
    let base = browser_tree("fresh-link");
    let top = open_dir(&base);
    let cands = walk::walk_browser_tree(top.as_fd()).unwrap();
    std::fs::remove_file(base.join("chrome-linux64/chrome")).unwrap();
    std::os::unix::fs::symlink("locales/en-US.pak", base.join("chrome-linux64/chrome")).unwrap();
    assert_eq!(code(walk::hash_candidates(top.as_fd(), &p, &cands)), "SYMLINK");
    // Replaced by a hard-linked file with the same bytes after admission.
    let base = browser_tree("fresh-hard");
    let top = open_dir(&base);
    let cands = walk::walk_browser_tree(top.as_fd()).unwrap();
    std::fs::hard_link(base.join("chrome-linux64/chrome"), base.join("chrome-linux64/chrome2")).unwrap();
    assert_eq!(code(walk::hash_candidates(top.as_fd(), &p, &cands)), "HARD_LINK");
}

/// R-B4-1 corrective: an entry that is no longer a regular file when the
/// read phase reaches it is refused from its `O_PATH` descriptor, before
/// anything is opened for reading. Observable proxy for "no `open` handler
/// ran": a writer blocked in open(2) on a FIFO is released only when some
/// process opens that FIFO for reading.
#[test]
fn non_regular_entry_swapped_in_after_admission_is_never_opened_for_reading() {
    use std::os::unix::fs::OpenOptionsExt;
    use std::time::Duration;
    let base = browser_tree("fifo-swap");
    let top = open_dir(&base);
    let cands = walk::walk_browser_tree(top.as_fd()).unwrap();
    let f = base.join("chrome-linux64/chrome");
    std::fs::remove_file(&f).unwrap();
    assert!(std::process::Command::new("mkfifo").arg(&f).status().unwrap().success());
    let (tx, rx) = std::sync::mpsc::channel();
    let wf = f.clone();
    let writer = std::thread::spawn(move || {
        let opened = OpenOptions::new().write(true).open(&wf).is_ok();
        tx.send(opened).unwrap();
    });
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(code(walk::hash_candidates(top.as_fd(), &proc(), &cands)), "FIFO");
    assert!(rx.recv_timeout(Duration::from_millis(500)).is_err(), "the walk opened the swapped-in FIFO for reading");
    // Release the writer ourselves (O_NONBLOCK reader).
    let _reader = OpenOptions::new().read(true).custom_flags(0o4000).open(&f).unwrap();
    assert!(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    writer.join().unwrap();
}

/// R-B4-1 corrective: a candidate whose name now resolves to a device node
/// is refused `DEVICE` from its `O_PATH` descriptor (no driver `open`).
/// Exercised read-only on the existing `/dev/null`; no device is created.
#[test]
fn device_reached_in_the_read_phase_is_refused_before_any_read_open() {
    let base = browser_tree("dev-swap");
    let regular = walk::walk_browser_tree(open_dir(&base).as_fd()).unwrap().remove(0).meta;
    let c = walk::Candidate { path: "null".into(), meta: regular };
    let (dev, _) = fsx::open_abs_dir(Check::Walk, "/dev").unwrap();
    let mut buf = vec![0u8; HASH_BUFFER_BYTES];
    assert_eq!(code(walk::hash_one(dev.as_fd(), &proc(), &c, &mut buf)), "DEVICE");
}

#[test]
fn streaming_hash_memory_does_not_grow_with_file_size() {
    // AC-OQ2-07 development evidence: hashing a 64 MiB file through the fixed
    // buffer raises peak RSS by far less than the file size.
    let base = browser_tree("mem");
    sparse(&base.join("chrome-linux64/big"), 67_108_864);
    let before = hwm_kib();
    let (entries, _) = walk::fingerprint_browser_tree_at(s(&base), &proc()).unwrap();
    let after = hwm_kib();
    assert!(entries.iter().any(|e| e.path == "chrome-linux64/big" && e.size == 67_108_864));
    println!("VmHWM before {before} KiB, after {after} KiB, growth {} KiB", after.saturating_sub(before));
    assert!(after.saturating_sub(before) < 8 * 1024, "peak RSS grew by {} KiB", after - before);
}

/// Read-only development measurement of the real qualified browser tree on
/// the WP2 VM (`QA_B4_BROWSER_PATH`). Ignored by default; the harness runs
/// it in release. Not a performance qualification (PQ-OQ2-1 stays OPEN).
#[test]
#[ignore]
fn real_browser_tree_walk_measurement() {
    let Ok(path) = std::env::var("QA_B4_BROWSER_PATH") else {
        skip("real browser tree (QA_B4_BROWSER_PATH unset)");
        return;
    };
    let t = std::time::Instant::now();
    let before = hwm_kib();
    let (entries, d) = walk::fingerprint_browser_tree_at(&path, &proc()).unwrap();
    let ms = t.elapsed().as_millis();
    let bytes: u64 = entries.iter().map(|e| e.size).sum();
    let largest = entries.iter().map(|e| e.size).max().unwrap();
    println!(
        "REAL_BROWSER_TREE files={} bytes={} largest={} digest={} elapsed_ms={} vmhwm_before_kib={} vmhwm_after_kib={}",
        entries.len(),
        bytes,
        largest,
        d,
        ms,
        before,
        hwm_kib()
    );
    if let Ok(n) = std::env::var("QA_B4_BROWSER_FILES") {
        assert_eq!(entries.len().to_string(), n);
    }
    if let Ok(n) = std::env::var("QA_B4_BROWSER_BYTES") {
        assert_eq!(bytes.to_string(), n);
    }
    assert!(largest > 16_777_216, "the real tree needs the OQ-2 per-file limit");
}
