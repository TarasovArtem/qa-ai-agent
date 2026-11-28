# WP3-B B4 evidence: Linux live filesystem and namespace checks

| Item | Value |
|---|---|
| Mission | R1-STAGE5-WP3-B-NEXT-4 IMPLEMENTATION |
| Authority | `OD-R1-STAGE5-WP3-B-NEXT-4-IMPLEMENTATION` and `OD-R1-STAGE5-WP3-B-NEXT-4-DESIGN-FINAL` (APPROVED); the `libc` fetch with dual provenance confirmed by the PO at preflight (PD-B4-2 P7); corrective `OD-R1-STAGE5-WP3-B-NEXT-4-C1` (APPROVED; §7); documentation corrective `OD-R1-STAGE5-WP3-B-NEXT-4-C2` (APPROVED; §8) |
| Base | `main` cb61d37934ede31a01d4af7ed20fab9d1e4c070a, tree 97a915100c63403a6e345f2a5c7af5f9f3ff237b |
| Design record | `B4-DESIGN-DECISION-RECORD-C1.md`, SHA-256 be18fbc701305212890fb563d4555c7dc7e3f9585b43c02d38ee8b99cb98722e (verified), with the input record eb5b0095 for the sections C1 leaves standing |
| Boundaries | PD-B4-1 revised (separate crate; portable crate unchanged); PD-B4-2 P1–P7; PD-B4-3 Option B (unprivileged testing only); RQ-5 = NO |
| Status | Development implementation. No qualification, runtime integration or execute change. **Execute DISABLED** |

## 1. What this crate is

A Linux-only library crate, `qa-agent-controller-v1-linux`, with no binary. It depends on the portable crate `qa-agent-controller-v1` by path and uses only that crate's public API: `fingerprint`, `grammar`, `enrollment`, `request`, `digest`. It never edits or re-implements the portable crate.

| Module | Contract clause | What it checks |
|---|---|---|
| `walk` | OD-06 §8.2; A2.1; A2.3 with its OQ-2 amendment (R1 amendment §20) | D-01 live walk. A metadata walk admits every limit before any byte is read, then hashing streams through a fixed 64 KiB buffer, and the portable `fingerprint::digest` computes the digest. It refuses symlinks, FIFOs, sockets, devices, hard links, mount roots, mount crossings, PPI-1 violations, and bytes that are not fresh. C1: the three A2.1 package directories are mandatory (`PACKAGE_TREE_MISSING`). The read phase opens each file `O_PATH` first, verifies a regular single-link file with the classified identity, and only then reads that same inode through `/proc/<self>/fd/<n>` beneath the verified N1 procfs anchor (R-B4-1 remediation) |
| `roots` | OD-06 §5.5 | M1, M2, M3, M4, overlap rules 1–3 using live ancestor identities, and the canonical comparison procedure including F1 on the retained dW and dR |
| `hostns` | OD-06 §5.6.1 | N1 procfs anchor, the N1 PID-namespace part, N2, N3, and the N5 cgroup2 anchor |
| `storage` | OD-06 §5.6.2, §5.6.3 | F1, F2, W1, W2, W3 (size bound and free space), W4, and the W5 structural part |
| `mountinfo` | OD-06 §5.6.3 W1 | A strict `/proc/<pid>/mountinfo` parser and the rule "exactly one mount of B's filesystem, root `/`, mount point B" |
| `refusal` | OD-06 §5.5, N6, F4, W6; A2.1 | Each failure is one fixed-code INELIGIBLE refusal that echoes no input. A missing primitive gives `PRIMITIVE_MISSING` and a permission failure gives `PERMISSION`; neither has a fallback |
| `fsx` | — | Safe helpers. `Meta` is accepted only when `statx` supplied the basic fields, `STATX_MNT_ID`, and `STATX_ATTR_MOUNT_ROOT` support (§5.5, N6). Also descriptor walks and bounded reads |
| `sys` | — | The only module with `unsafe` and the only one that names `libc`. It calls `openat2` (via `syscall`), `statx`, `fstatfs`, `fstatvfs`, `fdopendir`/`readdir64`/`closedir` and `errno`. Every descriptor is an `OwnedFd` opened with `O_CLOEXEC`, and every `unsafe` block carries a `// SAFETY:` invariant |

Production locations are compiled literals, each used by one entry function per check family: `/proc`, `/sys/fs/cgroup`, `/var/lib/qa-agent-controller-v1`, B = `/var/lib/qa-agent-workload-v1`. The check functions take descriptors and paths, so negative vectors run on scratch fixtures.

The following are not implemented here and belong to D-06b or later packages:
- N1's authenticated manager identity over the system bus;
- N5 `cgroup.events` reads and the cgroupDev/Ino readback;
- the journal-dependent W5 binding part;
- the §5.6.4 C5/C6 ordering and the P1S orchestration;
- `nativeSha256` and the version comparisons (the D-04 runtime part);
- the broker binary.

## 2. Dependency provenance (PD-B4-2, P1–P7)

| # | Result |
|---|---|
| P1 | `libc = "=0.2.169"` with `default-features = false`. Its only optional dependency, `rustc-std-workspace-core`, is not enabled. `Cargo.lock` holds exactly `hmac-sha256` 1.1.15, `libc` 0.2.169, and the two local crates, which `tests/guard.rs` enforces |
| P2 | Every symbol used was checked against the vendored source before use (x86_64 gnu): `statx`/`struct statx` with `stx_mnt_id`, `STATX_MNT_ID`, `STATX_ATTR_MOUNT_ROOT`, `STATX_BASIC_STATS`; `SYS_openat2` = 437, `open_how`, `RESOLVE_*`; `fstatfs`, `fstatvfs`/`statvfs.f_flag`, `ST_RDONLY/NOSUID/NODEV`; `PROC_SUPER_MAGIC`, `CGROUP2_SUPER_MAGIC`, `EXT4/XFS/BTRFS/F2FS` magics; `O_PATH/O_DIRECTORY/O_NOFOLLOW/O_NONBLOCK/O_NOCTTY/O_CLOEXEC`, `AT_EMPTY_PATH`, `AT_SYMLINK_NOFOLLOW`; `fdopendir`, `readdir64`, `closedir`, `__errno_location`, `makedev`. Two related notes are N-B4-01 and N-B4-03 |
| P3 | `rust-version` is 1.63, below Debian rustc 1.85.1. The crate builds `--locked --offline` with Debian 1.85.1 on the WP2 VM and with WSL 1.93.1 (§4) |
| P4 | The `.crate` SHA-256 `b5aba8db14291edd000dfcc4d620c7ebfb122c613afb886ca8803fa4e128a20a` equals the `Cargo.lock` checksum and the crates.io index `cksum` (not yanked). Second, independent provenance: Debian 13.8 (trixie) ships `rust-libc` **0.2.169-1**. Its `rust-libc_0.2.169.orig.tar.gz` is **byte-identical** to the `.crate`, and the extracted trees do not differ. The `.dsc`, orig and `debian.tar.xz` hashes match the trixie `Sources` stanza. `Sources.xz` matches the hash recorded in `InRelease`, and `InRelease` carries good signatures from the Debian 13/trixie archive and stable release keys (gpgv, keyring `debian-archive-keyring` 2025.1 taken from the WP2 VM, SHA-256 506b815c…). The Debian patches are all time64 changes for 32-bit targets; none applies to x86_64. The vendored tree is the unpatched upstream crate |
| P5 | `build.rs` was reviewed. It does no network access and no file access, and writes only `cargo:` directives. See **F-B4-01** for the processes it spawns |
| P6 | Licence `MIT OR Apache-2.0`. The vendored trees and their hashes are in `vendor/*/.cargo-checksum.json`, and the `libc` package checksum is b5aba8db…. The `hmac-sha256-1.1.15` directory is a byte-identical copy of the portable crate's (checked with `diff -r`). Any update needs a new PO decision |
| P7 | Fetched once on the operator host under the PO's preflight confirmation: the `.crate`, the three Debian source files, and the metadata needed to select and verify the version (trixie `InRelease`, `Sources.xz`, and the crates.io sparse-index entry for `libc`). Nothing else was fetched |

## 3. Findings, design notes and interpretations

| ID | Kind | Statement | Disposition |
|---|---|---|---|
| F-B4-01 | Finding (provenance, low) | The design record says `libc`'s `build.rs` "only emits cfg flags". In fact, on every target and at build time, it spawns `rustc --version` (through `RUSTC_WRAPPER` if set) and tries `emcc -dumpversion` from `PATH`. `freebsd-version` runs only with `LIBC_CI`. It does no network or file I/O, so P5 holds, but the build host's `PATH` must be trusted as it already is for `rustc`/`cargo`. `emcc` is absent on both build hosts | P5 met. **Accepted for development scope only** (final Security review; see §10) |
| F-B4-02 | Finding (design assumption; O-B4-P5) | The design assumed the root-owned browser tree is world-readable (record §4). On the WP2 VM, `chromium-1243` (305 files, 410,251,304 bytes, matching qualification) contains two root-only files, mode 0600: `chrome-linux64/rpm.deps` and `chrome-linux64/deb.deps`. An unprivileged walk is refused INELIGIBLE `PERMISSION` (errno 13), which is correct fail-closed behaviour | **Accepted for development scope only** (C1). O-B4-P5 stays OPEN: the positive real-tree walk and its timing and memory need the broker's privilege (WP7). The check is not weakened, no file is skipped, and no permission is changed |
| N-B4-01 | Design note | In the pinned `libc` (x86_64 gnu), `struct statfs` does not expose `f_flags`. W4 therefore reads `fstatvfs().f_flag`, which carries the `ST_*` bits OD-06 names; W3 uses `f_frsize`/`f_blocks`/`f_bavail` from the same call. `f_type` (W2, F1, F2, N1, N5) still comes from `fstatfs` | Same bits, kernel-filled |
| N-B4-02 | Design note | With both `O_PATH` and `O_NOFOLLOW`, `openat2` returns a descriptor to a trailing symlink itself, even under `RESOLVE_NO_SYMLINKS` (openat2(2)). Directory opens therefore use `O_PATH | O_DIRECTORY` with `RESOLVE_NO_SYMLINKS`, which refuses every symlink, trailing ones included, with `ELOOP`. File opens keep `O_NOFOLLOW` | Found and fixed in development; covered by tests |
| N-B4-03 | Design note | `libc::open_how` is `#[non_exhaustive]` in 0.2.169, so it is zero-initialized and then assigned. Its `u64`-only layout makes all-zero valid | Documented `SAFETY` invariant |
| I-B4-1 | Interpretation (resource bound, fail-closed) | The walk refuses a directory whose path is ≥300 bytes, because no admissible file can lie below it; more directories than the profile's file limit; and more than twice the file limit entries in one directory | **Approved as proposed** (C1): an implementation resource bound affecting availability only |
| I-B4-2 | Interpretation → resolved | Originally: a package tree that does not exist contributed no file | **Resolved by C1** (approved disposition): mandatory package-directory membership. Each of `node_modules/@playwright/test`, `node_modules/playwright` and `node_modules/playwright-core`, and every component leading to it, must exist as a plain directory on the root's mount. A missing one refuses `PACKAGE_TREE_MISSING`; a regular file in its place refuses `NOT_DIRECTORY`; any other type refuses by type. An empty but present directory is admitted and adds no file. **C2:** recorded normatively in R1 amendment A2.1 and §23 for client and broker alike (ARCH-B4-01), so the check now maps to A2.1 contract text |
| I-B4-3 | Interpretation (resource bound) | mountinfo reads are bounded at 1 MiB and `/proc/<pid>/cgroup` reads at 4096 bytes; larger content refuses | **Approved as proposed** (C1): affects availability only |
| I-B4-4 | Interpretation | Refusal code `MOUNT_CROSSING` covers every `EXDEV` from `RESOLVE_BENEATH | RESOLVE_NO_XDEV`, including a `..` escape, which M2 already rejects | **Approved as proposed** (C1): naming only; public mapping in WP4 (D-12) |
| I-B4-5 | Interpretation | Live `dev` is `makedev(stx_dev_major, stx_dev_minor)` in the glibc encoding, the same `st_dev` that `stat(2)` reports. The VM's real W reads 65025, equal to the WP2 provisioning `stat -c %d` record | **Approved as proposed** (C1). Equality with Node/Stage 4 output on a live root is carried to WP7 / O-B4-P4 |
| I-B4-6 | Interpretation | The A2.1 rule "a directory that is a mount root refuses" is also applied to the browser tree's top directory | **Approved as proposed** (C1): the strict reading |
| R-B4-1 | Residual → remediated | Between classification and the read open, an entry could be swapped. Before C1 the read phase opened the path `O_RDONLY` directly, so a device node swapped in would have its driver's `open` handler run before the identity check refused | **Remediated by C1** (approved method: `O_PATH` + procfs reopen). The read phase reopens the path beneath the tree as `O_PATH` only, which runs no `open` handler. It refuses by type, `HARD_LINK` or `FRESH_BYTES` unless the result is a regular single-link file with the classified identity. Only then does it open that same verified inode for reading through `/proc/<self>/fd/<n>` beneath the verified N1 procfs anchor; the magic link resolves to the inode, not to a path, so a later entry swap cannot change what is opened. The read descriptor's identity is checked again, then the existing fresh-bytes checks run. No device, FIFO or socket inode can be opened for reading. Residual: none known for this window; bind-mount alias vectors remain with WP7 |

## 4. Test evidence (unprivileged)

**Suites.**

| Suite | Tests | Covers |
|---|---|---|
| `tests/guard.rs` | 6 | Library-only layout; Linux-only guard; `unsafe` and `libc` only in `sys`; a `SAFETY` comment on every `unsafe` block; no execution, privilege, namespace, mount, bus or spawn identifier; the exact lock and vendor set |
| `tests/walk.rs` | 12 + 1 ignored (C1; 10 + 1 before) | Streamed digest equals the portable digest (root and browser); each refusal kind; mandatory package directories (C1); admission before hashing at the 16 MiB, 64 MiB, 512 MiB (OQ-2) and 1 GiB boundaries using sparse files; fresh-bytes cases (append, inode swap, symlink swap, hard link added after admission); a FIFO swapped in after admission refused without being opened for reading, and a device reached in the read phase refused from its `O_PATH` descriptor (C1, R-B4-1); stream-hash parity across buffer boundaries; bounded memory |
| `tests/roots.rs` | 7 | M1, M2, M3, M4, overlap 1–3, and the procedure order |
| `tests/host.rs` | 9 | N1, N2, N3 (fail-closed), N5, F1, F2, the mountinfo parser and W1 rule, W1–W5 on B, and `O_CLOEXEC` on every descriptor |

**Runs.**

| Host | Toolchain | Portable regression | This crate | Notes |
|---|---|---|---|---|
| WSL Ubuntu (development) | rustc/cargo 1.93.1 | **107/107** | **32/32**, 1 ignored, 0 warnings | VM-only assertions reported as skipped |
| WSL Ubuntu, after C1 | rustc/cargo 1.93.1 | Reused (portable crate byte-identical) | **34/34**, 1 ignored, 0 warnings | |
| WP2 VM, after C1 | rustc/cargo 1.85.1+dfsg1-1+deb13u1 | Reused (portable crate byte-identical) | **34/34**, 1 ignored, 0 warnings, `QA_B4_VM=1`, as `qarunner` (uid 1001) | RESULT PASS; snapshot unchanged; no network device; VM disk fully written (instance `wp2-r1-b4-c1-1`) |
| WP2 VM, Debian 13, kernel 6.12.118 (before C1) | rustc/cargo 1.85.1+dfsg1-1+deb13u1 | **107/107**, 0 warnings | **32/32**, 1 ignored, 0 warnings, with `QA_B4_VM=1` (VM-only assertions mandatory) | Run as `qarunner` (uid 1001) with no network device. Snapshot of W, B, B/workloads, lost+found, the state directory, `/opt/qa-agent`, `/etc`, `/etc/passwd`, `/etc/group` and `/etc/fstab` taken before and after: **unchanged**. VM disk fully written, 0 unwritten blocks. The harness footprint (cloud-init per-instance record, journal) follows the accepted pattern unchanged |

**On the VM (positive and fail-closed).**
- M1 passes on the real W (`/srv/qa-workspace`, root:root 0755).
- The procedure over the real W refuses at M3 `NOT_FOUND`, because no root is provisioned below W (O-B4-P4).
- M3 refuses `MOUNT_CROSSING` into B.
- F2 passes: an `O_PATH` open of the 0700 state directory works unprivileged, so O-B4-P5 is not triggered for F2.
- N5 passes, and `system.slice` is refused `NOT_MOUNT_ROOT`.
- W1, W2, W3 (size and free space) and W4 pass on B, each with its negative vector.
- W5 checks B, its entries, `lost+found` and `B/workloads` owners and modes, then refuses `PERMISSION` at the 0711 leaf listing (O-B4-P2).
- N1's PID-namespace part, N2 and N3 each refuse `PERMISSION`, errno 13 (O-B4-P1).
- Streaming a 64 MiB file adds 0 KiB to peak RSS (VmHWM 4024 KiB before and after).

**Mutation check (WSL).** Twelve targeted mutants (ten in B4, two in C1) were each killed by the intended test:

| Mutant | Killed by |
|---|---|
| `RESOLVE_NO_XDEV` removed | `m3_negative_vectors`, `device_and_mount_refusal_classes…` |
| Hard-link check removed | `root_walk_refusals`, `browser_walk_refuses…` |
| Pre-read identity check removed | `bytes_changed_after_admission…` |
| Unified-cgroup line count removed | `n5_cgroup2_anchor` |
| Mount alias rule removed | `mountinfo_parser_and_w1_rule` |
| Overlap rule 3 (ancestors) removed | `overlap_rules_one_to_three` |
| Walk mount-ID comparison removed | `device_and_mount_refusal_classes…` |
| `O_CLOEXEC` removed | `every_descriptor_is_close_on_exec` |
| M1 owner check removed | `m1_negative_vectors`, `procedure_fails_closed…` |
| Total admission removed | `limits_are_admitted_before_any_byte_is_hashed` |
| C1: read-open the inode before verifying it (R-B4-1 ordering regression) | `non_regular_entry_swapped_in_after_admission_is_never_opened_for_reading` |
| C1: a missing package tree silently skipped (I-B4-2 semantic revert) | `every_package_directory_is_mandatory` |

**Device-node fixture.** No device fixture was created; that needs `mknod`, which is O-B4-P3. The `DEVICE` refusal class is tested read-only through the walk's own classifier on `/dev/null`. The `MOUNT_ROOT` and `MOUNT_CROSSING` classes are tested on the `/proc` mount and on B.

## 5. Acceptance criteria AC-B4-01..12 (immutable; verbatim)

```text
AC-B4-01: Exact baseline verified.
AC-B4-02: The portable crate native/qa-agent-controller-v1/ is unchanged by B4: byte-identical to the baseline, or to the separately authorized OQ-2 change set if that merges first.
AC-B4-03: Linux code resides in a separate Linux-only library crate with no binary; unsafe is confined to its sys module.
AC-B4-04: Only the PO-approved vendored libc is added, with provenance P1–P7 recorded; the crate builds --locked --offline with WSL rustc and Debian rustc 1.85.1.
AC-B4-05: Each implemented check maps to an unambiguous OD-06 or A2 clause; a missing kernel primitive, permission or privilege yields INELIGIBLE with no fallback.
AC-B4-06: The D-01 live walk refuses symlink, FIFO, socket, hard link, mount crossing, mount root and PPI-1 violation in unprivileged tests, and its streamed digest equals the portable digest of the same bytes.
AC-B4-07: The §5.5 M1, M3, M4 and live overlap checks pass unprivileged positive and negative vectors on the accepted WP2 VM; vectors requiring operator provisioning are recorded as outstanding.
AC-B4-08: §5.6 N1 (procfs part), N5 (anchor), F1, F2, W1–W4, W3 and W5 (owners and modes) pass unprivileged positive and negative vectors on the accepted WP2 VM; checks requiring privilege are shown to fail closed and are recorded as outstanding.
AC-B4-09: The existing 107 regression tests pass.
AC-B4-10: All B4 tests run unprivileged as the runner account on the accepted WP2 VM, with no VM reconfiguration or persistent change.
AC-B4-11: The crate contains no execution capability, binary, process spawn, systemd or D-Bus call, setns, unshare, mount or privilege change.
AC-B4-12: Evidence and the readiness matrix are updated with every outstanding obligation (D-06b, O-B4-P1..P5, OQ-2 if unresolved); product, npm package and demo are unchanged; Execute DISABLED.
```

### Engineering crosswalk (evidence per criterion; acceptance is by independent review)

| AC | Evidence |
|---|---|
| AC-B4-01 | The base main and tree above, verified against the remote before work |
| AC-B4-02 | `git diff` of `native/qa-agent-controller-v1/` against the base is empty. Its file-tree hash is recorded in the candidate manifest |
| AC-B4-03 | Separate crate, `build = false`, no bin/example targets, `compile_error!` off Linux. `#![deny(unsafe_code)]` crate-wide, `#[allow(unsafe_code)]` only on `sys`, and `#![forbid(unsafe_code)]` in every other module (`tests/guard.rs`) |
| AC-B4-04 | §2 P1–P7. Builds `--locked --offline` on WSL 1.93.1 and Debian 1.85.1 |
| AC-B4-05 | §1 module-to-clause table. `Meta::accept` refuses when `STATX_MNT_ID` or `STATX_ATTR_MOUNT_ROOT` support is absent. `EACCES`/`EPERM` give `PERMISSION`, and `ENOSYS`/`EINVAL`/`E2BIG`/`EOPNOTSUPP` give `PRIMITIVE_MISSING`; both are INELIGIBLE with no fallback. The mandatory package-directory check (former I-B4-2) maps to A2.1 contract text after C2 (R1 amendment A2.1, §23; ARCH-B4-01). I-B4-1, I-B4-3, I-B4-4, I-B4-5 and I-B4-6 are recorded PO-approved dispositions (C1, §3), not claimed as clause text |
| AC-B4-06 | `tests/walk.rs`: symlink (file and directory), FIFO, socket, hard link, mount crossing, mount root and PPI-1 refusals. Streamed digest equals portable `compute` for the root and browser trees, and stream-hash parity holds across buffer boundaries. The device class is also covered via `/dev/null`. C1 adds mandatory package directories and the read-phase `O_PATH` refusal. Limitations are recorded in §7.3 |
| AC-B4-07 | `tests/roots.rs` on the VM. M1 passes on the real W, with negatives for owner, identity, writability, symlink and canonical form. M3/M4 positives run on a scratch tree, with negatives for symlink, missing, non-directory, escape, `/proc` crossing and B crossing. Overlap rules 1–3 are covered. The real-W end-to-end positive needs provisioning and is outstanding (O-B4-P4) |
| AC-B4-08 | `tests/host.rs` on the VM: N1 procfs part; N5 anchor; F1; F2; W1–W4; W3 size and free space; W5 owners, modes and entries, each with negative vectors. N1's PID-namespace part, N2, N3 and the W5 leaf listing are shown to fail closed with `PERMISSION` (O-B4-P1, O-B4-P2) |
| AC-B4-09 | 107/107 on WSL and on Debian 1.85.1 |
| AC-B4-10 | All runs as `qarunner` (uid 1001). Before/after snapshot unchanged, no VM reconfiguration, accepted harness pattern unchanged |
| AC-B4-11 | `tests/guard.rs` identifier scan, plus no binary or `main` |
| AC-B4-12 | This file (§6). Only `native/qa-agent-controller-v1-linux/` is added; the product (`scripts/ai`), npm package (`files` list) and demo are unchanged. Execute DISABLED |

## 6. Readiness matrix and outstanding obligations (all OPEN; nothing waived or claimed)

| Item | Status | Owner |
|---|---|---|
| D-01 live walk (portable-equivalent digest, refusals, streaming) | Implemented, with development evidence on synthetic trees | Review |
| D-06a (§5.5 M1–M4/overlap; N1 procfs, N2, N3, N5 anchor; F1, F2; W1–W4, W3, W5 structural) | Implemented. Privileged parts fail closed | Review |
| O-B4-P1 | Positive N1 PID-namespace equality, N2 and N3 need `PTRACE_MODE_READ` on PID 1. OPEN | WP7 |
| O-B4-P2 | W5 leaf count and names (listing the 0711 `B/workloads`). OPEN | WP7 |
| O-B4-P3 | D-01 device-node fixture through a full walk (needs `mknod`). OPEN; class covered via `/dev/null` | WP7 |
| O-B4-P4 | End-to-end §5.5 positive over the real W with a provisioned runner-owned root. OPEN | WP7 / operator |
| O-B4-P5 | Assumptions that proved privileged: **the real Chromium tree walk (F-B4-02)**. F2 did not trigger it. OPEN | WP7 |
| AC-OQ2-07 | Streaming hashing with bounded memory is implemented (fixed 64 KiB buffer; no whole-file read), with development evidence (0 KiB peak-RSS growth for a 64 MiB file). The real-tree measurement is outstanding under O-B4-P5. OPEN; development evidence accepted, qualification outstanding | WP7 |
| PQ-OQ2-1 | OPEN | WP7 |
| OQ-2 overall | OPEN | — |
| D-06b | N1 bus manager identity; N5 `cgroup.events` reads and readback; W5 binding part; C5/C6 ordering; P1S orchestration. OPEN | WP4/WP5 |
| D-02, D-04 runtime, D-05, D-07, D-08, D-09, D-10 (a)/(b), D-11, D-12, D-13, D-15 | OPEN | Later packages |
| L1, OQ-1, RQ-7, L2–L7, K-1, I1–I5, Q1–Q7, R-3, WP7 bind-mount alias vectors | OPEN | Later packages |
| R-B4-1 | Remediated by C1 (§3, §7); subject to review | Review |
| F-B4-01 | Security disposition accepted for development scope only; trusted build environment remains required | Development / later qualification |
| F-B4-02 | Accepted for development scope only; O-B4-P5 OPEN | WP7 |
| Execute | **DISABLED** | — |

## 7. Corrective C1 record (OD-R1-STAGE5-WP3-B-NEXT-4-C1)

### 7.1 Approved dispositions recorded

| Item | Disposition |
|---|---|
| I-B4-2 | Mandatory package-directory membership; implemented (§3) |
| R-B4-1 | Remediated by `O_PATH` + verified procfs reopen; implemented (§3) |
| I-B4-1, I-B4-3, I-B4-4, I-B4-5, I-B4-6 | Approved as proposed (§3); I-B4-5 Node/Stage 4 equality carried to WP7 / O-B4-P4 |
| F-B4-01 | Pending Security disposition |
| F-B4-02 | Accepted for development scope only; O-B4-P5 OPEN |
| AC-B4-06 | Limitations recorded in §7.3 |
| O-B4-P1..P5, AC-OQ2-07, PQ-OQ2-1 | OPEN |

### 7.2 Change scope

C1 changes only this crate:
- `src/walk.rs`: mandatory package directories; the read phase uses `O_PATH`, verification, then the procfs reopen. The public phase-2 functions now take the verified N1 `ProcAnchor`.
- `src/fsx.rs`: adds `open_path_beneath` and `reopen_read_via_proc`; documents `open_read_beneath` as procfs-only.
- `tests/walk.rs`.
- This file.

Unchanged:
- `src/sys.rs`: no new `unsafe`; the existing `openat2` wrapper is reused.
- All other modules and test suites, `Cargo.toml`, `Cargo.lock` and `vendor/`.
- The portable crate, which stays byte-identical to the base.

The procfs reopen uses empty resolution flags, because `RESOLVE_BENEATH`, `RESOLVE_NO_XDEV` and `RESOLVE_NO_SYMLINKS` each forbid the magic-link jump it relies on. This is safe because:
- the starting descriptor is the verified procfs mount root (N1);
- the components `<pid>` and `fd` are kernel-generated procfs directories;
- the final magic link resolves to the inode of a descriptor this process already verified.

No other open in the crate uses empty resolution flags.

### 7.3 AC-B4-06 acceptance limitations (recorded)

1. Every positive walk ran on synthetic, runner-owned trees, not on the real Chromium tree (O-B4-P5) or a real Playwright install below W (O-B4-P4).
2. Mount crossing and mount root were shown against existing mounts only: `/proc` from `/`, B from `/var/lib`, a `/proc` top directory, and a forged mount ID passed to the classifier. Bind-mount alias vectors stay with WP7.
3. The device class is outside AC-B4-06's list. It was exercised on `/dev/null`: through the classifier, and through the read phase's `O_PATH` refusal (C1). There is no full-walk device fixture (O-B4-P3).
4. FIFO and socket fixtures were created unprivileged. Sockets use a short `/tmp` path, because a socket path is limited to 108 bytes.
5. Fresh-bytes refusal is shown for changes made in sequence between the phases. Truly concurrent races were not exercised. The C1 read path makes a device, FIFO or socket inode unopenable for reading in any interleaving.
6. Digest parity was shown on synthetic files up to 200 KB and on a streamed 64 MiB sparse file. The 512 MiB and 1 GiB limits were tested at admission only.
7. Interpretations I-B4-1, I-B4-6 and the C1 package rule are built into the walk.
8. The walk tests run in debug builds; the release build is compiled but not exercised by tests.

## 8. Corrective C2 record (OD-R1-STAGE5-WP3-B-NEXT-4-C2): ARCH-B4-01

| Item | Value |
|---|---|
| Finding | ARCH-B4-01 (MINOR): the approved I-B4-2 rule (mandatory package-directory membership) was implemented in `src/walk.rs` but not recorded in the governing A2.1 text, so for that check AC-B4-05 ("each implemented check maps to an unambiguous OD-06 or A2 clause") was not met |
| Corrective | Documentation only. R1 amendment A2.1 rule 2 now requires `node_modules/@playwright/test`, `node_modules/playwright` and `node_modules/playwright-core`, and every directory on the path to them, to exist as directories on the root's mount. A missing one, or one that is not a directory, refuses with the A2.1 semantics: the client exits 4; the broker returns INELIGIBLE 5. §23 records the delta. Rule 1, the existing A2.1 refusals and the OD-06 §8.2 required members are unchanged |
| Client and broker | The rule binds both, as every A2.1 rule does. The broker side is this crate. The repository has no client A2.1 fingerprint implementation yet; it must implement the rule when it is delivered |
| Consistency with the code | The A2.1 text describes the C1 behaviour exactly: `PACKAGE_TREE_MISSING` for a missing directory; `NOT_DIRECTORY` or a type refusal otherwise; an empty package directory admitted |
| AC-B4-05 | The package-directory check now maps to A2.1 text. The remaining interpretations are PO-approved dispositions (C1) |
| Unchanged | No source, test, vector, lock or vendor file. Portable crate byte-identical. Implementation and regression evidence reused (§4): no Rust rebuild was needed for a documentation change |
| Still open | F-B4-01 pending Security; F-B4-02 development scope only; O-B4-P1..P5, AC-OQ2-07, PQ-OQ2-1, D-06b and every other deferred requirement OPEN; Execute DISABLED |

## 9. Reproduce

```sh
cd native/qa-agent-controller-v1-linux
cargo build --locked --offline && cargo build --release --locked --offline
cargo test --locked --offline                      # on the WP2 VM: QA_B4_VM=1 cargo test ...
cd ../qa-agent-controller-v1 && cargo test --locked --offline   # 107 regression tests
```

## 10. B4 post-merge lifecycle record (2026-11-28)

- PO authority: `OD-R1-STAGE5-WP3-B-NEXT-4-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-4-CLOSURE`.
- [PR #294](https://github.com/TarasovArtem/qa-ai-agent/pull/294), reviewed HEAD `69a730dd37d69c9a61fd6c8019e69cf8a8226b51`; reviewed TREE `64dd438c0910154d2f4a5989d536ef22d39d3e12`.
- Standard two-parent merge `c488d9082285faf953160a36d3037d5f8d4af6b7`; parents `cb61d37934ede31a01d4af7ed20fab9d1e4c070a` and the reviewed HEAD. Merge tree equals reviewed tree.
- Architecture and Security APPROVED on the reviewed HEAD; ARCH-B4-01 resolved, AC-B4-05 satisfied, R-B4-1 accepted at component level. AC-B4-01..12 accepted within their documented development-scope limitations.
- F-B4-01 accepted for development scope only; trusted build-host compiler, wrapper, executable search path and environment remain required. No risk waiver or reproducible-build certification. F-B4-02 remains accepted for development scope only.
- [Exact-head CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46160151616) 7/7 SUCCESS; [fresh automatic push-event CI on exact merge SHA](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46161199883) 7/7 SUCCESS. Merge topology and CI independently verified via GitHub.
- B4: COMPLETE_ON_MAIN for the authorized development slice only. Earlier corrective records document historical states; this record supplies the final dispositions.
- All outstanding obligations in §6 remain OPEN, except the completed F-B4-01 review disposition. O-B4-P1..P5, AC-OQ2-07, PQ-OQ2-1, OQ-2 overall, D-06b and later obligations remain OPEN. Future client A2.1 integration remains outstanding. No runtime qualification or full WP3 completion is established.
- Full WP3 INCOMPLETE; further implementation and WP4–WP9 NOT AUTHORIZED; Execute DISABLED.
