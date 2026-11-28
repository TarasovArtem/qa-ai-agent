//! Shared test helpers. Fixtures live only in this test binary's scratch
//! directory below the crate's target directory (runner-owned; PD-B4-3
//! Option B). Real host locations are only read.

#![allow(dead_code)]

use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use qa_agent_controller_v1_linux::fsx;
use qa_agent_controller_v1_linux::refusal::Check;

static N: AtomicUsize = AtomicUsize::new(0);

/// A fresh scratch directory for one test.
pub fn scratch(tag: &str) -> PathBuf {
    let p = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("b4-{tag}-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// A fresh scratch directory with a short path below the system temporary
/// directory, for fixtures whose path length is bounded (an `AF_UNIX`
/// socket path is at most 108 bytes).
pub fn short_scratch(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("b4{tag}{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// Path as `&str`.
pub fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// True when the harness runs on the accepted WP2 VM (`QA_B4_VM=1`). VM-only
/// assertions are mandatory there and reported as skipped elsewhere.
pub fn on_vm() -> bool {
    std::env::var("QA_B4_VM").as_deref() == Ok("1")
}

/// Prints a skip line for a VM-only assertion.
pub fn skip(what: &str) {
    println!("SKIPPED off the WP2 VM: {what}");
}

fn status_field(key: &str) -> String {
    let t = std::fs::read_to_string("/proc/self/status").unwrap();
    t.lines().find(|l| l.starts_with(key)).unwrap().to_owned()
}

/// Effective uid of this process.
pub fn euid() -> u32 {
    status_field("Uid:").split_whitespace().nth(2).unwrap().parse().unwrap()
}

/// Peak resident set size (VmHWM) in KiB.
pub fn hwm_kib() -> u64 {
    status_field("VmHWM:").split_whitespace().nth(1).unwrap().parse().unwrap()
}

/// Writes `bytes` at `base/rel`, creating parents.
pub fn write(base: &Path, rel: &str, bytes: &[u8]) {
    let p = base.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, bytes).unwrap();
}

/// A synthetic A2.1 Playwright root: the three root files and files in
/// each of the three package trees, including a nested directory.
pub fn pw_files() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("playwright.config.js", b"module.exports = {};\n".to_vec()),
        ("package.json", b"{\"name\":\"t\"}\n".to_vec()),
        ("package-lock.json", b"{\"lockfileVersion\":3}\n".to_vec()),
        ("node_modules/@playwright/test/cli.js", b"#!/usr/bin/env node\n".to_vec()),
        ("node_modules/@playwright/test/package.json", b"{\"name\":\"@playwright/test\"}\n".to_vec()),
        ("node_modules/@playwright/test/index.js", vec![b'x'; 70_000]),
        ("node_modules/playwright/package.json", b"{\"name\":\"playwright\"}\n".to_vec()),
        ("node_modules/playwright/lib/a.js", b"a".to_vec()),
        ("node_modules/playwright-core/package.json", b"{\"name\":\"playwright-core\"}\n".to_vec()),
        ("node_modules/playwright-core/lib/server/b.js", vec![7u8; 200_000]),
        ("node_modules/playwright-core/lib/server/empty.js", Vec::new()),
    ]
}

/// Builds [`pw_files`] under `base`, plus files outside F that the walk
/// must ignore.
pub fn make_pw_root(base: &Path) {
    for (rel, b) in pw_files() {
        write(base, rel, &b);
    }
    write(base, "src/spec.ts", b"not in F");
    write(base, "node_modules/other/index.js", b"not in F");
    write(base, "node_modules/@playwright/other/x.js", b"not in F");
}

/// Opens a scratch directory as a descriptor (no symlink component).
pub fn open_dir(p: &Path) -> OwnedFd {
    fsx::open_abs_dir(Check::Walk, s(p)).unwrap().0
}
