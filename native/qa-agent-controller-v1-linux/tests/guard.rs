//! Structural guards (AC-B4-03, AC-B4-04, AC-B4-11; B4 design §2 isolation
//! rules 1, 2, 3 and 5).

use std::path::Path;

const CRATE: &str = env!("CARGO_MANIFEST_DIR");

fn src_files() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = std::fs::read_dir(Path::new(CRATE).join("src"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .map(|p| (p.file_name().unwrap().to_str().unwrap().to_owned(), std::fs::read_to_string(&p).unwrap()))
        .collect();
    v.sort();
    v
}

/// Source with `//` comments removed (doc comments describe what the crate
/// does not do and would otherwise trip the token scan).
fn code_only(src: &str) -> String {
    src.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n")
}

fn has_word(hay: &str, word: &str) -> bool {
    hay.match_indices(word).any(|(i, _)| {
        let before = hay[..i].chars().next_back();
        let after = hay[i + word.len()..].chars().next();
        let w = |c: Option<char>| c.map(|c| c.is_alphanumeric() || c == '_').unwrap_or(false);
        !w(before) && !w(after)
    })
}

#[test]
fn src_layout_is_a_library_only() {
    let names: Vec<String> = src_files().into_iter().map(|(n, _)| n).collect();
    assert_eq!(
        names,
        ["artifacts.rs", "fsx.rs", "hostns.rs", "lib.rs", "mountinfo.rs", "refusal.rs", "roots.rs", "storage.rs", "sys.rs", "walk.rs"]
    );
    for p in ["src/main.rs", "src/bin", "build.rs", "examples", "benches"] {
        assert!(!Path::new(CRATE).join(p).exists(), "{p} must not exist");
    }
    let toml = std::fs::read_to_string(Path::new(CRATE).join("Cargo.toml")).unwrap();
    assert!(!toml.contains("[[bin]]") && !toml.contains("[[example]]"));
    for k in ["build = false", "autobins = false", "autoexamples = false"] {
        assert!(toml.contains(k), "{k}");
    }
    for (name, src) in src_files() {
        assert!(!has_word(&code_only(&src), "main"), "{name}: no main");
    }
}

#[test]
fn linux_only_compile_guard() {
    let lib = std::fs::read_to_string(Path::new(CRATE).join("src/lib.rs")).unwrap();
    assert!(lib.contains("#[cfg(not(target_os = \"linux\"))]\ncompile_error!("));
    assert!(lib.contains("#![deny(missing_docs, rust_2018_idioms, unsafe_code)]"));
    assert!(lib.contains("#[allow(unsafe_code)]\npub mod sys;"));
}

#[test]
fn unsafe_and_libc_are_confined_to_sys() {
    for (name, src) in src_files() {
        let code = code_only(&src);
        if name == "sys.rs" {
            continue;
        }
        assert!(!has_word(&code, "unsafe"), "{name}: unsafe outside sys");
        assert!(!code.contains("libc::") && !has_word(&code, "libc"), "{name}: libc outside sys");
        if name != "lib.rs" {
            assert!(src.contains("#![forbid(unsafe_code)]"), "{name}: missing forbid(unsafe_code)");
        }
    }
}

#[test]
fn every_unsafe_block_in_sys_has_a_safety_invariant() {
    let sys = std::fs::read_to_string(Path::new(CRATE).join("src/sys.rs")).unwrap();
    assert!(sys.contains("#![deny(unsafe_op_in_unsafe_fn)]"));
    let lines: Vec<&str> = sys.lines().collect();
    let mut blocks = 0;
    for (i, l) in lines.iter().enumerate() {
        let code = l.split("//").next().unwrap_or("");
        if has_word(code, "unsafe") {
            assert!(!code.contains("unsafe fn") && !code.contains("unsafe impl"), "line {}: no unsafe fn/impl", i + 1);
            blocks += 1;
            let window = &lines[i.saturating_sub(8)..i];
            assert!(window.iter().any(|w| w.trim_start().starts_with("// SAFETY:")), "line {}: no SAFETY comment", i + 1);
        }
    }
    assert!(blocks > 0);
}

#[test]
fn no_execution_privilege_namespace_mount_bus_or_spawn_calls() {
    // Whole identifiers (case-insensitive) that must not appear in code.
    const FORBIDDEN: [&str; 32] = [
        "setns", "unshare", "chroot", "pivot_root", "mount", "umount", "umount2", "sys_mount", "move_mount",
        "fsmount", "setuid", "setgid", "seteuid", "setegid", "setresuid", "setresgid", "setgroups", "capset",
        "prctl", "fork", "vfork", "execv", "execve", "execvp", "posix_spawn", "command", "spawn", "dbus", "systemd",
        "ptrace", "kill", "exit",
    ];
    for (name, src) in src_files() {
        let code = code_only(&src).to_lowercase();
        for f in FORBIDDEN {
            assert!(!has_word(&code, f), "{name}: forbidden `{f}`");
        }
        assert!(!code.contains("std::net") && !code.contains("process::child"), "{name}");
    }
}

#[test]
fn dependency_lock_is_exactly_the_approved_budget() {
    let lock = std::fs::read_to_string(Path::new(CRATE).join("Cargo.lock")).unwrap();
    let names: Vec<&str> = lock.lines().filter_map(|l| l.strip_prefix("name = ")).collect();
    assert_eq!(
        names,
        ["\"hmac-sha256\"", "\"libc\"", "\"qa-agent-controller-v1\"", "\"qa-agent-controller-v1-linux\""]
    );
    assert!(lock.contains(
        "name = \"libc\"\nversion = \"0.2.169\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"b5aba8db14291edd000dfcc4d620c7ebfb122c613afb886ca8803fa4e128a20a\""
    ));
    assert!(lock.contains(
        "name = \"hmac-sha256\"\nversion = \"1.1.15\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"1ad320b3b96fb2a455a0726d16efe0a5afdbd34b71dea5bc53b05ea057714d4e\""
    ));
    let vendor: Vec<String> = std::fs::read_dir(Path::new(CRATE).join("vendor"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    assert_eq!(vendor, ["hmac-sha256-1.1.15", "libc-0.2.169"]);
}
