# WP3-B evidence — slice B1: enrollment and compatibility records

| Item | Value |
|---|---|
| Work package | R1 Stage 5 WP3-B, slice B1 (OD-R1-STAGE5-WP3-B-NEXT-1) |
| Base | `main` f93c76d6dcff7c56a963b4e1835faa604604901e, tree a465da20fa45cbab5515244b8569249451384e90 |
| Branch | `feature/r1-stage5-wp3-b-next-1` (local candidate; the PR head identifies the delivered revision) |
| Design inputs | OD-06 §5.2, §5.4, §5.5, §8.2, §11.1; amendment A1, A2, A7.3, A8; existing JavaScript definitions named in §2 |
| Status | Development evidence only. **No runtime qualification is claimed.** Execute stays DISABLED; the crate has no binary and no execution capability |
| Delivery | OD-R1-STAGE5-WP3-B-NEXT-1-DELIVERY: one consolidated commit a5124c005cfe5ab8b0c4a08a42187fb49dd7e93a (PR #284). Corrective C1: OD-R1-STAGE5-WP3-B-NEXT-1-C1, commit b4c1ef31da6b025641e8f47fee314b691d13be2d (§9). Corrective C2: OD-R1-STAGE5-WP3-B-NEXT-1-C2, documentation only (§10) |

## 1. Scope and owner decisions

B1-01..06 were not defined in the repository. Before implementation the PO adopted the proposed component set and decided two §5.2 ambiguities (2026-11-27). The acceptance criteria are the authoritative AC-B1-01..13 recorded under OD-R1-STAGE5-WP3-B-NEXT-1-C2 (below). These decisions are recorded here:

| ID | Decision |
|---|---|
| PO-B1-1 | B1-01..06 as listed below (component scope). The acceptance criteria are not part of this decision: see "Authoritative acceptance criteria" |
| PO-B1-2 | Enrollment `roots[].root` is the same record as the CREATE request root: `{platform:"linux", path, dev, ino, digest}` |
| PO-B1-3 | Workspace: enforce only the literal rules ("/", controller artifact locations, A7.3 prefixes). "System directory" and per-account home checks stay runtime items, OPEN |
| PO-B1-C1-1 | (C1, ARCH-B1-01) OD-06 §8.2 required fingerprint membership is enforced for both frameworks, as the literal members named by §8.2 and its adapter table; the closure stays profile-enumerated (runtime) |
| PO-B1-C1-2 | (C1, ARCH-B1-01) The fixed Cypress config is exactly root `cypress.config.js` (§2.1 conventional root); other variants do not satisfy the requirement |

### Component scope (PO-B1-1), verbatim

```text
B1-01 Compatibility record (OD-06 5.4): closed
      {schemaVersion:1, product{name:"qa-ai-agent",
      version SemVer<=64}, contractVersion = compiled
      literal, brokerSha256 H, profileDigest H}
B1-02 compatibilityDigest = H(execution-compatibility
      domain, E(record)); compare with enrollment
B1-03 Enrollment document (5.2): strict JSON <=1 MiB,
      exact keys; caller; workspace; roots<=64 {root,
      projectId, outputDir, framework, sutNames<=32,
      fingerprint via existing verify_enrolled};
      5.5 data rules M2 + overlap rules 1-2 (path bytes)
B1-04 Qualification (5.2, A1): builds, node path/
      version/sha, frameworkProfiles<=2, workloadStorage;
      R1 profile = exactly one playwright entry
B1-05 profileDigest = H(execution-profile domain,
      E(qualification)); compare with record
B1-06 Request/record agreement (5.4 data part):
      request contractVersion + subject.product = record
Not in B1: live checks (C1a, M1/M3/M4, live builds,
      broker self-digest), reason mapping (D-12), disk I/O
```

The B1-03 text names "M2 + overlap rules 1-2". The implementation also enforces overlap rule 3 on enrolled identities and the I-5 derived checks. Architecture resolved this as R-C1-1 (§7).

### Authoritative acceptance criteria (OD-R1-STAGE5-WP3-B-NEXT-1-C2)

These are the exact authoritative definitions (ARCH-B1-03). They replace the AC text recorded at delivery and in C1, which was incorrect, and no status, mapping or interpretation in this document amends them. Status is reported separately in the §8 engineering-check crosswalk.

```text
AC-B1-01: Exact baseline verified.
AC-B1-02: Models conform to unambiguous OD-06 requirements.
AC-B1-03: Existing schemas and data formats unchanged.
AC-B1-04: Existing canonical encoding infrastructure reused.
AC-B1-05: A8 dependency budget preserved.
AC-B1-06: Existing 65 regression tests pass.
AC-B1-07: New applicable synthetic tests pass.
AC-B1-08: WSL and Debian Rust 1.85.1 builds pass.
AC-B1-09: Portability and security boundaries preserved.
AC-B1-10: No runtime capabilities.
AC-B1-11: Product, npm package and demo unchanged.
AC-B1-12: Evidence and readiness matrix updated.
AC-B1-13: Execute DISABLED.
```

Module placement: B1-01, B1-02 and B1-06 in `compatibility`; B1-03 and B1-04 in `enrollment`; B1-05 in `enrollment` and `compatibility`.

Excluded (runtime or later): reading `enrollment.json`/`compatibility.json`; owner/mode/ancestor checks; §5.5 M1, M3, live M4 and live ancestor identities; comparison of qualification with live host builds; broker self-digest; framework/root/profile agreement at C7; mapping of internal error codes to public reasons (D-12).

## 2. Normative mapping

| Rule | Source | Implementation | Tests |
|---|---|---|---|
| Record keys exactly `{schemaVersion:1, product{name:"qa-ai-agent", version}, contractVersion, brokerSha256, profileDigest}` | §5.4 | `validate_compatibility_record` | `closed_record_schema` |
| `product.version` exact SemVer, ≤64 ASCII, no range or tag | §5.4 | existing `grammar::is_exact_semver` | `closed_record_schema` |
| Record `contractVersion` equals the compiled literal | §5.4 | `Closed::literal(CONTRACT_VERSION)` | `closed_record_schema` |
| `compatibilityDigest` over the record (§11.1 encoding) | §5.4, §11.1 | `h_value(domains::COMPATIBILITY, record)` | `golden_record_validates_with_js_digest`, `digest_is_canonical_and_covers_every_field` |
| Canonical record bytes match the enrollment `compatibilityDigest` | §5.4 | `check_enrollment_binding` | `enrollment_binding` |
| `profileDigest` equals the digest recomputed over the enrollment qualification ("stale qualification") | §5.4, §5.2, §11.1 | `validate_qualification` + `check_enrollment_binding` | `golden_enrollment_validates_with_js_profile_digest`, `profile_digest_is_canonical_and_covers_every_field`, `enrollment_binding` |
| Request `contractVersion` and `subject.product.{name,version}` equal the record | §5.4 | `check_request_agreement` (the literals are fixed by both closed schemas; the version is compared) | `request_record_agreement` |
| Enrollment strict JSON ≤1048576 bytes; exact keys; `schemaVersion` 1; `enabled` boolean; `compatibilityDigest` `H` | §5.2 | `ENROLLMENT_LIMITS`, `validate_enrollment` | `document_size_and_strict_json`, `closed_schema_at_every_level` |
| `caller` uid/gid 1..4294967294; account ≤64 `[A-Za-z0-9_-]+` | §5.2 | `parse_caller`, `grammar::is_account` | `caller_rules` |
| `workspace` canonical absolute ≤4096 (§4.2 path rules); not "/"; not a controller artifact or its ancestor; not at or beneath an A7.3 path; dev/ino decimal | §5.2, A7.3, A8; PO-B1-3 | `parse_workspace` | `workspace_literal_rules`, `system_and_account_home_directories_are_not_data_rules` |
| `roots` ≤64, exact keys | §5.2 | `parse_roots` | `root_count_bounds`, `closed_schema_at_every_level` |
| `roots[].root` | §5.2 "§4 root"; PO-B1-2 | existing request `parse_root` (shared) | `root_placement_and_overlap` |
| `projectId`: existing project ID grammar | §5.2; JS `isValidId` (`scripts/ai/generation/primitives.js`) | `grammar::is_project_id` (UTF-16 length 1..128, ECMAScript trim rule, no `[\x00-\x1F\x7F]`) | `project_id_mirrors_js_is_valid_id` |
| `outputDir`: configured canonical relative ≤300 bytes, safe segments, no `..` | §5.2; JS `isSafeRelativePath`, `pathsOverlap`, `PROTECTED_OUTPUT_PREFIXES` | `grammar::is_enrolled_output_dir` | `output_dir_mirrors_safe_relative_path_and_protected_prefixes` |
| `framework` literal; `sutNames` ≤32 unique SUT names | §5.2, §9.1, §4.2 | `parse_roots`, `parse_sut_names` | `framework_sut_names_and_fingerprint` |
| `fingerprint` (§8 fingerprint) | §8.2, A2.1 | existing `fingerprint::verify_enrolled` (Playwright: A2.1 membership; Cypress: §8.2 envelope paths, I-4) | `framework_sut_names_and_fingerprint`, `cypress_roots_require_the_od06_8_2_members` |
| Required fingerprint membership ("Broker checks exact required membership"): Playwright `playwright.config.js`, `package.json`, `package-lock.json`, `node_modules/@playwright/test/package.json`, `node_modules/@playwright/test/cli.js`; Cypress `cypress.config.js`, `package.json`, `package-lock.json`, `node_modules/cypress/package.json`, `node_modules/cypress/bin/cypress` | §8.2 (required list and adapter table), A2.1, §2.1; PO-B1-C1-1/2 | `fingerprint::PLAYWRIGHT_REQUIRED`, `CYPRESS_REQUIRED`, `TreeProfile::required_files` | `refuses_missing_required_files_and_foreign_paths`, `cypress_roots_require_the_od06_8_2_members` |
| M2: every root is W + "/" + segments, R ≠ W | §5.5 | `parse_roots` | `root_placement_and_overlap` |
| Overlap rules 1–2 on path bytes; rule 3 on enrolled identities | §5.5 | `parse_roots` | `root_placement_and_overlap` |
| `qualification` exact keys; `profileVersion` "od06-linux-v1"; builds ≤256 ASCII, no controls; `nodePath` absolute canonical ≤4096; `nodeVersion` exact 22.x.y; `nodeSha256` `H` | §5.2 | `validate_qualification` | `qualification_scalar_rules` |
| `frameworkProfiles` ≤2 unique; paths ≤4096 absolute; versions ≤256 (UTF-8 bytes, no character-set rule); hashes `H`; adapters `od06-cypress-v1`/`od06-playwright-v1` | §5.2 | `parse_profile`, `version_within_limit` | `framework_profile_rules` |
| `workloadStorage` exactly `{fsType ext4/xfs/f2fs, maxBytes 2^30..2^40, minFreeBytes 2^26..maxBytes}` | §5.2 | `parse_workload_storage` | `workload_storage_bounds` |
| R1: exactly one profile, playwright / `od06-playwright-v1` | A1 (§5.4 overlay; "enrollment validation") | `check_r1_profile` | `r1_profile_requires_exactly_one_playwright_profile` |

## 3. Interpretations

I-1, I-4 and I-5 are ACCEPTED (Architecture). I-2, I-3 and I-6..I-9 remain review items.

| ID | Interpretation | Why |
|---|---|---|
| I-1 | Builds: printable ASCII (`0x20..0x7E`), at most 256 bytes. Profile versions (`packageVersion`, `nativeVersion`, `browserVersion`): at most 256 UTF-8 bytes, with no character-set restriction. Empty is not refused for either | "builds<=256 ASCII/no controls" applies to builds only; "versions<=256" states only a length (revised by C1, ARCH-B1-02). The unit is UTF-8 bytes, as for every other OD-06 length bound, and it is the stricter reading. No minimum length is stated |
| I-2 | `nativePath` and `browserPath` use the same canonical absolute path rule as `nodePath` | "paths<=4096 absolute"; a non-canonical path could not be verified as the qualified location |
| I-3 | `frameworkProfiles` are unique by `framework`; `adapterVersion` must be the adapter of that framework | "<=2 unique"; two frameworks, one adapter each |
| I-4 | Cypress roots are schema-valid (A1 keeps the literal). `TreeProfile::CypressRoot` paths follow the OD-06 §8.2 envelope (root limits, existing safe relative path rule, ≤300 bytes, order, `H`, digest), and the §8.2 required literal members must be present (revised by C1, ARCH-B1-01; PO-B1-C1-1/2) | A2 defines the file set F for Playwright only and R1 defers Cypress, so path membership beyond the envelope stays undefined; required membership comes from §8.2 itself |
| I-5 | Two derived checks: enrolled root `dev` equals workspace `dev`; a root must not carry the workspace's own dev/ino | M1 + M4 make the first necessary; rule 3 with W as an ancestor gives the second |
| I-6 | `outputDir` also may not overlap the fixed protected prefixes; equality with the target's configured value and the context-dependent overlaps are runtime checks | A configured `output.dir` can never overlap the fixed prefixes |
| I-7 | Compatibility record parser bound: 262144 bytes, depth 12 (implementation limit) | OD-06 sets no size for `compatibility.json` |
| I-8 | Controller artifact locations: the broker path (A8) and the four §5.2 directories. The `sudoers.d` rule location is not a compiled literal in OD-06 and is not listed | PO-B1-3: literal rules only |
| I-9 | `compatibilityDigest` and `profileDigest` are computed over the parsed, validated objects (CRS-1), so file formatting and key order do not matter | "over this record (§11.1 encoding)"; "hashes qualification (§11)" |

## 4. Test evidence

| Run | Toolchain | Result |
|---|---|---|
| WSL Ubuntu (development), B1 a5124c00 | rustc/cargo 1.93.1 | `cargo build`, `cargo build --release`, `cargo test` with `--locked --offline`: 0 warnings; **88 passed, 0 failed** (65 existing + 23 new) |
| Accepted WP2 VM, B1 a5124c00 (no network device; F-WZ disk flags; new cloud-init instance, no reconfiguration) | Debian rustc/cargo 1.85.1+dfsg1-1+deb13u1 | Same commands as the runner: 0 warnings; **88 passed, 0 failed**; VM disk still 0 unwritten blocks afterwards |
| WSL Ubuntu (development), C1 | rustc/cargo 1.93.1 | Same commands: 0 warnings; **88 passed, 0 failed** |
| Accepted WP2 VM, C1 (instance `wp2-r1-b1-c1-1`; only `lo`; no reconfiguration) | Debian rustc/cargo 1.85.1+dfsg1-1+deb13u1 | Same commands as the runner: 0 warnings; **88 passed, 0 failed**; VM disk still 0 unwritten blocks afterwards |

New suites: `tests/compatibility.rs` (5) and `tests/enrollment.rs` (18), with helpers in `tests/b1_common/`. Golden vectors `tests/vectors/b1-*` (the record, the enrollment, and both digests) were written by the repository's own JavaScript `encodeValue`/`digest`; the Rust tests read the same bytes. All fixture values are synthetic.

C1 vectors: before deriving anything, the generator reproduced the published WP3-A fingerprint digest `sha256:1c1aa7dc…` (encoder parity). It then wrote `tests/vectors/fp-playwright-root.h`, `fp-playwright-root-browser-domain.h` and `fp-cypress-root.h`, and the regenerated `b1-enrollment.json` (whose Playwright root now carries the required entrypoint). It refused to proceed unless `b1-profile.h`, `b1-compatibility.h` and `b1-compatibility-record.json` came out byte-identical: `profileDigest` `sha256:99790619…` and `compatibilityDigest` `sha256:3cd57603…` are unchanged.

## 5. Dependencies and invariants

- `Cargo.toml`, `Cargo.lock`, `vendor/` and `.cargo/` unchanged: `hmac-sha256` 1.1.15 is the only dependency (A8).
- No `unsafe`, FFI, OS-specific API, process, file, network or environment access; no binary.
- `tests/portability.rs` was amended: four exact data names (`"systemdBuild"`, `"sudoBuild"`, `systemd_build`, `sudo_build`) are exempt from the guarded-word scan, in `enrollment.rs` only. They are OD-06 §5.2 qualification key names, not capabilities. Every other use of the guarded words still fails. Disposition: F-B1-01 (§7).
- `request.rs`: the root-record validation moved into `parse_root` (crate-private, shared with the enrollment); request behaviour unchanged (14/14 request tests).
- `fingerprint.rs`: new `TreeProfile::CypressRoot` (I-4). C1 (ARCH-B1-01) makes the §8.2 required literal members mandatory for both root profiles. A Playwright root now also needs `node_modules/@playwright/test/package.json` and `cli.js`, so this deliberately tightens WP3-A behaviour. Membership, limits, ordering, domains and the canonical format are unchanged, and the browser tree is unchanged.
- OD-04, OD-06, RC-07, RC-08, the wire contract, product, demo, npm package and CI unchanged.

## 6. Updated WP3 readiness matrix

| # | WP3 requirement (amendment WP3 row) | Status after B1 |
|---|---|---|
| 1 | Framing | Portable part done (WP3-A); runtime I/O D-09 OPEN |
| 2 | Strict JSON parser | Done (WP3-A) |
| 3 | L1 fuzzing | OPEN (D-10; method decision) |
| 4 | C1a integrity gate | **Portable enrollment schema done (B1-03)**; runtime integrity, ownership, effective root, argv and caller checks OPEN |
| 5 | A3 caller authentication | OPEN (runtime; crate-structure decision O-1) |
| 6 | A3 negative vectors on the VM | OPEN |
| 7 | Enrollment/compatibility (§5.4) | **Data part done (B1-01..06)**; broker self-digest, live builds, reading the fixed files and C7 profile agreement OPEN |
| 8 | §5.5/§5.6 checks | **§5.5 data rules done (B1-03)**; live M1/M3/M4, ancestor identities and §5.6 OPEN (D-06) |
| 9 | Fingerprint (A2) | Portable done (WP3-A); Cypress profile (B1); §8.2 required literal members for both frameworks (C1); profile-enumerated closure, live walk D-01 and OQ-2 OPEN |
| 10 | Unit tests | Portable scope done: 88/88 (WSL and Debian 1.85.1) |
| 11 | Architecture + Security review | WP3-A done. B1 Architecture: ARCH-B1-01 and ARCH-B1-02 RESOLVED (C1); ARCH-B1-03 corrected in C2, pending Architecture confirmation; R-C1-1 resolved; I-1, I-4, I-5 ACCEPTED. B1 Security review (including F-B1-01) PENDING |
| 12 | Debian build of record | Compile and test only (dev and release profiles); reproducible build D-11 OPEN |

D-03: the portable part (enrollment and §5.4 schemas, `profileDigest`/`compatibilityDigest` binding, product-version equality) is implemented by B1; its runtime part stays OPEN. All other D-items, OQ-1, OQ-2, RQ-7, L5, L6, K-1, I5 and Q1–Q7 remain OPEN; OQ-3 and RV-1 NOT_A_FINDING. "System directory"/home checks for the workspace are OPEN (PO-B1-3).

## 7. Findings disposition

| ID | Finding | Disposition |
|---|---|---|
| F-B1-01 | The portability guard (`tests/portability.rs`) refuses the bare guarded words anywhere in `src/`, but OD-06 §5.2 requires the qualification keys `systemdBuild` and `sudoBuild`. The guard was amended with a file-scoped exemption for exactly four tokens in `enrollment.rs` (§5); assembling the names to evade the scan was rejected | **Accepted for independent review** (OD-R1-STAGE5-WP3-B-NEXT-1-DELIVERY). This is **not a security waiver**. **Security review PENDING**: it decides whether the exemption stands, and no guarded capability is permitted by it |
| ARCH-B1-01 | Mandatory fingerprint membership under OD-06 §8.2 was not enforced: Cypress roots required nothing, and Playwright roots required only the three A2.1 root files | **RESOLVED** (C1, §9): §8.2 required literal members for both frameworks; affected regression tests corrected |
| ARCH-B1-02 | I-1 applied the build-specific "ASCII/no controls" rule to profile versions, for which §5.2 states only "versions<=256" | **RESOLVED** (C1, §9): versions are limited to ≤256 UTF-8 bytes only; builds unchanged |
| ARCH-B1-03 (MINOR) | The evidence record carried incorrect AC-B1-01..13 definitions. C1 had reproduced the drafted list adopted at implementation instead of the authoritative criteria | **Corrected in C2** (§10): §1 holds the authoritative definitions exactly; §8 crosswalk rebuilt. Pending Architecture confirmation |
| R-C1-1 | The B1-03 text names "M2 + overlap rules 1-2", while `parse_roots` also enforces overlap rule 3 on enrolled identities and the I-5 derived checks | **RESOLVED by Architecture** (I-5 ACCEPTED); no code change |

### OD-R1-STAGE5-WP3-B-C1-AC07: existing regression-test amendments

Recorded separately from the acceptance criteria.

| Amendment | Tests | Disposition |
|---|---|---|
| C1 ARCH-B1-01 fingerprint corrections (with the shared `synthetic_root`/`required` fixtures) | `digest_matches_js_reference_and_is_input_order_independent`, `refuses_missing_required_files_and_foreign_paths`, `limits_root_profile`, `total_limit_is_enforced_before_hashing`, `total_limit_exact_boundary` | **APPROVED** (five fingerprint-test amendments) |
| Portability guard exemption for four §5.2 data names in `enrollment.rs` | `library_source_is_portable_and_capability_free` | **Subject to Security disposition F-B1-01** (pending) |

## 8. Engineering-check crosswalk

This section maps each authoritative criterion (§1) to the checks that evidence it, at the C2 revision. It does not redefine any criterion. Evidence from C1 is reused only because C2 changes no source, test, vector or dependency file (§10).

| AC | Engineering checks | Status at C2 |
|---|---|---|
| AC-B1-01 Exact baseline verified | Implementation base f93c76d6/tree a465da20; delivery a5124c00 (parent f93c76d6); C1 baseline a5124c00/af9e22b5; C2 baseline b4c1ef31/e6220920. Each was checked locally and on the remote before change | MET |
| AC-B1-02 Models conform to unambiguous OD-06 requirements | §2 normative mapping (OD-06 §5.2, §5.4, §5.5, §8.2, §11.1; A1, A2, A7.3, A8); ARCH-B1-01 and ARCH-B1-02 RESOLVED; ambiguous text decided by PO-B1-2/3 and PO-B1-C1-1/2 or recorded as I-1..I-9 | MET. I-1, I-4, I-5 ACCEPTED; I-2, I-3, I-6..I-9 remain review items |
| AC-B1-03 Existing schemas and data formats unchanged | OD-04, OD-06 and the wire/request schema unchanged (request tests 14/14); CRS-1 encoder and digest domains unchanged; fingerprint canonical object `{algorithm, files}` unchanged; `profileDigest` 99790619… and `compatibilityDigest` 3cd57603… byte-identical across C1. C1 enforces required membership; it adds no key or format | MET |
| AC-B1-04 Existing canonical encoding infrastructure reused | `canonical` and `digest::h_value`, `fingerprint::verify_enrolled` and the request `parse_root` reused; golden vectors written by the repository's JS encoder, with parity against the WP3-A digest (§4) | MET |
| AC-B1-05 A8 dependency budget preserved | `Cargo.toml`, `Cargo.lock`, `vendor/`, `.cargo/` unchanged since base; `hmac-sha256` 1.1.15 the only dependency | MET |
| AC-B1-06 Existing 65 regression tests pass | 65/65 pass in WSL 1.93.1 and on Debian 1.85.1 (§4). Amendments are recorded in OD-R1-STAGE5-WP3-B-C1-AC07 (§7) | MET. The portability-guard amendment remains subject to F-B1-01 |
| AC-B1-07 New applicable synthetic tests pass | 23/23 B1 tests (5 compatibility, 18 enrollment) pass; all fixtures synthetic | MET |
| AC-B1-08 WSL and Debian Rust 1.85.1 builds pass | WSL rustc 1.93.1 and Debian rustc 1.85.1+dfsg1-1+deb13u1 (accepted WP2 VM): dev and release builds and tests, `--locked --offline`, 0 warnings, 88/88 (§4, C1 runs) | MET |
| AC-B1-09 Portability and security boundaries preserved | `#![forbid(unsafe_code)]`; no `std::fs`/`net`/`process`/`env`/`os` in `src/`; portability guard passes; fail-closed checks unchanged or tightened (C1) | MET, subject to Security disposition F-B1-01 for the guard amendment |
| AC-B1-10 No runtime capabilities | Library crate only, no binary target; no I/O, process, network or credential code | MET |
| AC-B1-11 Product, npm package and demo unchanged | All changed paths are under `native/qa-agent-controller-v1/`. The npm `files` allowlist (`package.json`) contains only `scripts/ai/**`, so the package is unaffected; no product or demo path changed | MET |
| AC-B1-12 Evidence and readiness matrix updated | This document: §6 readiness matrix, §7 dispositions, this crosswalk, §9 and §10 | MET |
| AC-B1-13 Execute DISABLED | No execution capability exists in the crate; product execute state untouched | MET |

## 9. Corrective C1 (OD-R1-STAGE5-WP3-B-NEXT-1-C1)

Baseline: PR #284 head a5124c005cfe5ab8b0c4a08a42187fb49dd7e93a, tree af9e22b589a69c5a55a01f089cff6b7f5a9b174a.

- **ARCH-B1-01.** `fingerprint::PLAYWRIGHT_REQUIRED` and `CYPRESS_REQUIRED` hold the §8.2 required literal members, and `TreeProfile::required_files` applies them in `validate_entries` and `compute`, so `verify_enrolled` enforces them too. `GenericRoot` is renamed `CypressRoot`. The executable JS/reporter closure, the Playwright/core files and the static config imports are profile-enumerated, so they stay runtime broker checks.
  - Corrected regression tests: the WP3-A synthetic Playwright root gains `node_modules/@playwright/test/cli.js`. Count, total and boundary arithmetic were re-derived (194 → 246 fixture bytes; 4093 → 4091 padding entries; 4089 → 4088 large entries; boundary file 16777022 → 16776970). The JS digests were regenerated, and every required member is tested for absence.
  - The B1 Cypress test is replaced by `cypress_roots_require_the_od06_8_2_members`.
- **ARCH-B1-02.** `version_within_limit` applies only "versions<=256" (UTF-8 bytes) to `packageVersion`, `nativeVersion` and `browserVersion`; the build rule is unchanged. I-1 is revised.
- **ARCH-B1-03.** C1 separated the status into §8 and removed the reworded B1 table. However, the AC text it recorded was not the authoritative set, so it did not resolve the finding. C2 corrects it (§10).
- Unchanged: schemas, CRS-1, digest domains, `profileDigest`, `compatibilityDigest`, limits, dependencies, the portability guard and F-B1-01, I-2, I-3, I-5..I-9, and every deferred item in §6.

## 10. Corrective C2 (OD-R1-STAGE5-WP3-B-NEXT-1-C2)

Baseline: PR #284 head b4c1ef31da6b025641e8f47fee314b691d13be2d, tree e62209206cd0394a276c59fcfb315f5df4e0a1a5. Documentation only: this file is the only changed path.

- ARCH-B1-03 (MINOR): §1 now holds the exact authoritative AC-B1-01..13, replacing the incorrect definitions, and the §8 crosswalk is rebuilt against them.
- OD-R1-STAGE5-WP3-B-C1-AC07 is recorded separately (§7): five fingerprint-test amendments APPROVED; the portability guard amendment remains subject to Security disposition F-B1-01.
- R-C1-1 is recorded as resolved by Architecture. I-1, I-4 and I-5 are ACCEPTED, and ARCH-B1-01 and ARCH-B1-02 are RESOLVED. The affected status statements in §3, §6 row 11, §7 and §9 are corrected.
- Evidence reuse: source, tests, vectors and dependency inputs are byte-identical to C1 (b4c1ef31), so the C1 WSL and Debian 88/88 runs (§4) apply unchanged. Rust builds and tests were not rerun.
- Unchanged and still OPEN: F-B1-01 Security review, I-2, I-3, I-6..I-9, every deferred item in §6. Execute DISABLED.

## 11. Post-merge lifecycle record (2026-11-27)

- PO authority: `OD-R1-STAGE5-WP3-B-NEXT-1-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-1-CLOSURE` APPROVED.
- [PR #284](https://github.com/TarasovArtem/qa-ai-agent/pull/284): B1 portable scope MERGED / POST-MERGE CERTIFIED. Reviewed HEAD `a9f1bb11a7e5af4b52c6fd88ffabf0c230b5e10a`, TREE `37422e538af88f961049f2b504d41622cbc241e2`.
- Supplied exact-head Architecture and HEAVY Security verdicts APPROVED; ARCH-B1-01..03, R-C1-1 and F-B1-01 RESOLVED; I-1..I-9 ACCEPTED. This supersedes pending review statements in earlier sections for this exact implementation only. No waiver.
- Exact-head [PR CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46022234985) 7/7 SUCCESS. Merge `2df4dfdeaa745a6c7b0b1696ca4278d36d4969eb`, STANDARD_TWO_PARENT; parents `f93c76d6dcff7c56a963b4e1835faa604604901e` and reviewed HEAD; merge TREE equals reviewed TREE. Fresh automatic [push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46026550328) on exact merge SHA/main, attempt 1, 7/7 SUCCESS. GitHub identities and CI verified by PM.
- Accepted reported WSL and Debian builds and 88/88 tests (65 regression + 23 new); no Rust job in repository CI, no independent rerun. All AC-B1-01..13 accepted for B1 scope, including F-B1-01 disposition.
- All deferred requirements retain their existing OPEN dispositions, including runtime D-03, OQ-1/OQ-2/RQ-7, L5/L6/K-1, carried Security I5, Q1–Q7. OQ-3 and RV-1 remain NOT_A_FINDING. Full WP3 INCOMPLETE; no runtime qualification, execution activation, or release approval. Further WP3-B implementation and WP4–WP9 require separate authority. Execute DISABLED; TPR SUSPENDED / NOT RELEASED; Issue #199 OPEN; WIP = 1.

## 12. Slice B2: portable execution binding (OD-R1-STAGE5-WP3-B-NEXT-2)

| Item | Value |
|---|---|
| Authority | OD-R1-STAGE5-WP3-B-NEXT-2 (APPROVED) |
| Base | `main` 3f846729a40d9676021cc37f2f7b7953d4364865, tree 098416df940677a1662f2c12db1de153b45c93e1 (B1 merged and closed, §11) |
| Branch | `feature/r1-stage5-wp3-b-next-2` (local candidate; delivery needs separate PO authorization) |
| Objective | The portable, inert data-model subset of D-04 ("Stage 4 root-identity-v1 digest, `bindingDigest` reconstruction from Stage 4 evidence", `WP3A-EVIDENCE.md`) |
| Design inputs | OD-06 §4.2, §4.3 items 2–3, §8.1, §11.1; amendment A2.2; Stage 4 approval/apply contract §17.2 (`root-identity-v1`) and its implementation `scripts/ai/cli/stage4-principal.js`; Stage 4 `review-record-v2` principal envelope (`scripts/ai/cli/review-record-v2.js`) |
| Status | Development evidence only. **No runtime qualification is claimed.** No validation result is execution authority. Execute stays DISABLED |

### 12.1 Components and owner decisions

Components (mission text): B2-01 root identity data model conforming to Stage 4; B2-02 closed execution binding data model; B2-03 reuse existing CRS-1 canonical infrastructure; B2-04 data consistency and integrity validation only; B2-05 synthetic unit tests and canonical parity evidence; B2-06 update evidence and readiness matrix.

| ID | Decision (2026-11-27) |
|---|---|
| PO-B2-1 | `binding.root` is the OD-06 §4.2 root record `{platform:"linux", path, dev, ino, digest}` (the existing crate `parse_root`, the same record as the CREATE request root and the B1 enrollment root), not the Stage 4 `repositoryRoot {method, digest}` object |
| PO-B2-2 | The Stage 4 `root-identity-v1` digest check is standalone (`root_identity::verify`), used by the B2 binding and agreement checks. The existing request and enrollment validators, fixtures and tests are unchanged; wiring the check into them is an open integration item |

### 12.2 Acceptance criteria (immutable, as issued)

```text
AC-B2-01: Exact baseline verified.
AC-B2-02: Models conform to unambiguous OD-06 requirements.
AC-B2-03: Existing Stage 4 formats unchanged.
AC-B2-04: Existing canonical infrastructure reused.
AC-B2-05: A8 dependency budget preserved.
AC-B2-06: Existing 88 regression tests pass.
AC-B2-07: New applicable synthetic tests pass.
AC-B2-08: WSL and Debian builds pass.
AC-B2-09: No runtime capabilities or new execution authority.
AC-B2-10: Evidence and readiness matrix updated.
AC-B2-11: Product, npm package and demo unchanged.
AC-B2-12: Execute DISABLED.
```

Status is reported only in the §12.7 crosswalk.

### 12.3 Normative mapping

| Rule | Source | Implementation | Tests (`tests/binding.rs`) |
|---|---|---|---|
| `rootIdentity` = `{identityVersion:1, platform, rootPath, dev, ino}`; digest = `H("qa-ai-agent:repository-root-binding:v1:", E(rootIdentity))`; POSIX `rootPath` is the native path as returned | Stage 4 §17.2 step 1.3 and step 3; OD-06 §4.2 "digest=H matching Stage 4 root-identity-v1"; §11.1 "Existing Stage 4 domains/bytes unchanged" | `root_identity::{identity_value, digest, verify}`, `digest::domains::REPOSITORY_ROOT_BINDING` | `stage4_root_identity_golden_parity`, `root_identity_covers_every_field` |
| `binding` exactly the 21 keys, every key required, no other key | §11.1 | `binding::BINDING_KEYS`, `validate_binding` | `closed_schema_at_every_level` |
| `projectId` existing generation ID grammar; `runId`, `packageOrdinal` §4.2; `product` `{name:"qa-ai-agent", version}`; review/apply IDs ID; digests `H`; targets §4; framework literal; `timeoutMs` 1000..600000 | §11.1, §4.2 | existing `grammar::*`, request `parse_root` and `parse_targets` (shared, behaviour unchanged), `request::limits::TIMEOUT_MS` | `field_grammars_reuse_existing_rules` |
| `principal` is the exact Stage 4 OS-local envelope `{method:"os-local-account-v1", principal ("os-account-v1:" + valid ID), uid, profileDigest, platform, assurance:"LOCAL_ACCOUNT_ATTRIBUTION"}`; win32: uid null and profileDigest `H`; otherwise uid safe integer ≥1 and profileDigest null | §11.1 "principal exact Stage 4 OS-local envelope"; Stage 4 `review-record-v2` reviewer rules | `binding::parse_principal` | `principal_is_the_exact_stage4_envelope_for_the_linux_root` |
| `root.digest` matches Stage 4 `root-identity-v1` | §4.2 | `root_identity::verify` in `validate_binding` | `root_must_be_root_identity_v1_consistent` |
| `bindingDigest` = `H("qa-ai-agent:execution-binding:v1:", E(binding without bindingDigest))` | §11.1 | existing `digest::h_value_excluding` via `compute_binding_digest` | `golden_binding_validates_with_js_digest`, `digest_is_canonical_and_covers_every_field` |
| Request carries the binding's `bindingDigest`; shared request fields equal | §4.2 subject, §4.3 item 3, §8.1 item 7 | `check_request_agreement` | `request_agreement` |
| Binding `profileDigest` is the §5.4 record's | §11.1 | `check_record_agreement` | `compatibility_record_agreement` |
| Binding root is an enrolled root; enrolled `framework` and `fingerprint.digest` agree | §4.3 item 2, §4.2 framework agreement, amendment A2.2 | `check_enrollment_agreement` | `enrollment_agreement` |

### 12.4 Interpretations for review

| ID | Interpretation | Why |
|---|---|---|
| I-B2-1 | `binding.root` is the §4.2 root record | PO-B2-1 |
| I-B2-2 | The `root-identity-v1` check is standalone; `validate_request` and enrollment parsing still check only the digest format | PO-B2-2; avoids changing existing behaviour, fixtures and the 88 tests |
| I-B2-3 | `binding.product.version` uses the exact SemVer grammar of the request and §5.4, not the looser Stage 4 `review-record-v2` product regex | §4.2 requires the "exact enrolled version", and a binding must agree with the request (§4.3 item 3); the looser grammar could never yield an agreeing binding |
| I-B2-4 | The principal envelope is validated exactly as Stage 4 does for every Stage 4 platform; a valid envelope whose platform is not `linux` is then refused (`BINDING_PRINCIPAL_PLATFORM`) | §4.2 root platform is the literal `linux`; §8.1 item 4 rechecks "caller principal/root" together |
| I-B2-5 | Request agreement compares `bindingDigest` and every field the request shares with the binding (subject, root, framework, targets, timeout); `environment` is request-only and not bound | §4.3 item 3, §8.1 item 7; §11.1 key list has no environment |
| I-B2-6 | Enrollment agreement also requires the enrolled `projectId` to equal the binding's | Derived: an enrolled root belongs to one project (§5.2). Stricter, fail-closed |
| I-B2-7 | Binding intake bound: the §4.2 frame limits (262144 bytes, depth 12) | Implementation limit; OD-06 sets no binding size |
| I-B2-8 | `bindingDigest` is computed over the parsed, validated value (CRS-1), so key order and formatting do not matter | As I-9 for B1 |
| I-B2-9 | Stage 4 `rootPath` for a §4.2 record is its `path` unchanged | Stage 4 §17.2 step 1.3 (POSIX path used as returned); the record platform is `linux` |

### 12.5 Test and parity evidence

| Run | Toolchain | Result |
|---|---|---|
| WSL Ubuntu (development) | rustc/cargo 1.93.1 | `cargo build`, `cargo build --release`, `cargo test` with `--locked --offline`: 0 warnings; **99 passed, 0 failed** (88 existing + 11 new) |
| Accepted WP2 VM (instance `wp2-r1-b2-1`; only `lo`; F-WZ disk flags; no reconfiguration) | Debian rustc/cargo 1.85.1+dfsg1-1+deb13u1 | Same commands as the runner: 0 warnings; **99 passed, 0 failed**; VM disk still 0 unwritten blocks afterwards |

Canonical parity: the vectors `tests/vectors/b2-*` were written by the repository's own JavaScript.
- The generator first reproduced the published Stage 4 golden `sha256:23082e5b…` with `stage4-principal.rootDigest`.
- It derived the binding root digest with the same function and the principal with `resolvePrincipal`.
- It computed `bindingDigest` with CRS-1 `encodeValue`/`digest`.
- The Rust tests reproduce the Stage 4 golden serialization byte for byte and match the JS root and binding digests.
- The existing B1 vectors were read, not rewritten.

### 12.6 Invariants

- `Cargo.toml`, `Cargo.lock`, `vendor/` and `.cargo/` unchanged: `hmac-sha256` 1.1.15 is the only dependency (A8).
- No `unsafe`, FFI, OS-specific API, process, file, network or environment access; no binary; portability guard passes unchanged.
- `request.rs`: the targets validation moved into `parse_targets` (crate-private, shared with the binding); request behaviour is unchanged (14/14 request tests).
- No existing test, fixture or vector changed. The new error kinds (`RootIdentity`, `Binding`) and codes are internal; mapping them to public reasons stays D-12.
- OD-04, OD-06, the Stage 4 formats and domains, the wire contract, product, demo, npm package (its `files` allowlist covers only `scripts/ai/**`) and CI are unchanged.

### 12.7 Engineering-check crosswalk (B2)

| AC | Engineering checks | Status |
|---|---|---|
| AC-B2-01 Exact baseline verified | `origin/main` = 3f846729…, tree 098416df…, checked before branching; the branch starts at that commit | MET |
| AC-B2-02 Models conform to unambiguous OD-06 requirements | §12.3 mapping. The one material ambiguity (`binding.root` shape) was decided by PO-B2-1 before implementation; the other readings are recorded as I-B2-1..9 | MET; I-B2-1..9 for review |
| AC-B2-03 Existing Stage 4 formats unchanged | No Stage 4 file changed; the Stage 4 domain and `rootIdentity` bytes are reproduced, not redefined (golden parity) | MET |
| AC-B2-04 Existing canonical infrastructure reused | `canonical::encode`, `digest::h_value` and `h_value_excluding`, request `parse_root` and `parse_targets` and the existing grammars | MET |
| AC-B2-05 A8 dependency budget preserved | Dependency inputs unchanged | MET |
| AC-B2-06 Existing 88 regression tests pass | 88/88 pass unchanged (WSL; Debian §12.5) | MET |
| AC-B2-07 New applicable synthetic tests pass | 11/11 in `tests/binding.rs` | MET |
| AC-B2-08 WSL and Debian builds pass | §12.5: WSL rustc 1.93.1 and Debian rustc 1.85.1, dev and release, `--locked --offline`, 0 warnings | MET |
| AC-B2-09 No runtime capabilities or new execution authority | Library only; functions return data or a refusal; module docs state that no result is execution authority | MET |
| AC-B2-10 Evidence and readiness matrix updated | This section and §12.8 | MET |
| AC-B2-11 Product, npm package and demo unchanged | All changes are under `native/qa-agent-controller-v1/` | MET |
| AC-B2-12 Execute DISABLED | No execution capability; product state untouched | MET |

### 12.8 Updated WP3 readiness (after B2)

| WP3 / deferred item | Status after B2 |
|---|---|
| D-04 Stage 4 root-identity-v1 and `bindingDigest` | **Portable subset done (B2)**: data-only `root-identity-v1` digest, closed binding, `bindingDigest`, request/record/enrollment agreements. **OPEN**: reconstruction from fixed Stage 4 evidence (§8.1 items 1–7, §4.3 item 3); live realpath/lstat of the root (Stage 4 §17.2 steps 1–2); wiring `root_identity::verify` into request and enrollment validation (PO-B2-2) |
| #4 C1a integrity gate, #5–#6 A3, #8 live §5.5/§5.6 (D-06), #9 live walk (D-01), #3 L1 fuzzing (D-10), #12 reproducible build (D-11), D-12 reason mapping | OPEN, unchanged |
| Runtime D-03, OQ-1, OQ-2, RQ-7, L5, L6, K-1, carried Security I5, Q1–Q7 | OPEN, unchanged; OQ-3 and RV-1 NOT_A_FINDING |

Full WP3 is INCOMPLETE. No runtime qualification, execution activation or release approval is claimed.

## 13. B2 post-merge lifecycle record (2026-11-27)

- PO authority: `OD-R1-STAGE5-WP3-B-NEXT-2-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-2-CLOSURE` APPROVED.
- [PR #286](https://github.com/TarasovArtem/qa-ai-agent/pull/286): B2 portable scope MERGED / POST-MERGE CERTIFIED. Reviewed HEAD `d43faeed2aaf8627afe4927dcbae1fc08d32617c`, TREE `d7b404665cc3a1ec8763ee63556fc986d4dd5bbf`.
- Supplied exact-head Architecture and HEAVY defensive Security verdicts APPROVED; B2-01..06 and AC-B2-01..12 accepted; PO-B2-1/2 conformant; I-B2-1..9 ACCEPTED; no confirmed findings. This supersedes pending B2 review statements in §12. No waiver.
- Exact-head [PR CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46034350062) 7/7 SUCCESS. Merge `f88a63aeed01a095b8f72806c82d6ac45596292f`, STANDARD_TWO_PARENT; parents `3f846729a40d9676021cc37f2f7b7953d4364865` and reviewed HEAD; merge TREE equals reviewed TREE. Fresh automatic [push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46036908786) on exact merge SHA/main, 7/7 SUCCESS. GitHub identities and CI verified by PM.
- Accepted reported WSL and Debian builds and 99/99 tests (88 existing + 11 new), canonical parity; no Rust job in repository CI, no independent rerun.
- D-04 runtime and all other deferred requirements retain their existing OPEN dispositions (§12.8). Full WP3 INCOMPLETE. No runtime qualification, execution activation or release approval. Further WP3-B implementation and WP4–WP9 require separate authority. Execute DISABLED; TPR SUSPENDED / NOT RELEASED; Issue #199 OPEN; WIP = 1 during closure.

## 14. Slice B3: parser robustness and L1 verification (OD-R1-STAGE5-WP3-B-NEXT-3)

| Item | Value |
|---|---|
| Authority | OD-R1-STAGE5-WP3-B-NEXT-3 (APPROVED) |
| Base | `main` ecec4ef5cb20c3bdee900d03c0f5eea6917e667c, tree d9811dad6361962b75cf408e21d09e2fdc244b10 (B2 merged and closed, §13) |
| Branch | `feature/r1-stage5-wp3-b-next-3` (local candidate; delivery needs separate PO authorization) |
| Objective | Defensive robustness evidence for D-10 / L1: the P0 frame parser (`wire`) and the strict JSON parser (`json`) of the portable library |
| Obligation | Amendment A8: "Fuzzing of the P0 frame parser and the strict JSON parser is still required for L1"; Q2: "L1 by the memory-safe parser (A8) plus fuzzing"; OD-06 §19.1 L1 |
| Status | Development evidence only. **L1 is not closed** (§14.8). No runtime capability. Execute stays DISABLED |

### 14.1 Components and method decision

Components (mission text): B3-01 establish an A8-compatible verification method; B3-02 defensive P0 framing robustness assessment; B3-03 defensive strict JSON robustness assessment; B3-04 regression verification; B3-05 evidence and readiness matrix update.

Preflight: no approved fuzzing method existed. D-10 recorded the tool choice as pending, and neither the WSL host nor the accepted WP2 VM had any fuzzer: no cargo-fuzz, AFL++, honggfuzz, clang or libFuzzer runtime. Coverage-guided fuzzing would need a toolchain-budget extension.

| ID | Decision (2026-11-27) |
|---|---|
| PO-B3-1 | Method: an in-tree, test-only, **std-only** robustness harness on the existing Debian rustc. It uses a deterministic seeded PRNG, grammar-based generation and byte-level havoc mutation, and needs no dependency or toolchain change. It is black-box (not coverage-guided), so L1 is recorded as PARTIAL, not closed |

### 14.2 Acceptance criteria (immutable, as issued)

```text
AC-B3-01: Exact baseline verified.
AC-B3-02: Verification method complies with A8.
AC-B3-03: P0 framing robustness evidence recorded.
AC-B3-04: Strict JSON robustness evidence recorded.
AC-B3-05: Existing 99 regression tests pass.
AC-B3-06: Production dependency budget preserved.
AC-B3-07: Portability preserved.
AC-B3-08: D-10 evidence and readiness matrix updated.
AC-B3-09: No new runtime capabilities.
AC-B3-10: Execute DISABLED.
```

Status is reported only in the §14.7 crosswalk.

### 14.3 Harness

Files: `tests/robustness/mod.rs` (shared), `tests/robustness_json.rs` (4 tests) and `tests/robustness_wire.rs` (4 tests). No `src/` file changed.

- **Generator.** SplitMix64, seeded. Fixed default seeds `0x5EED0001..3` run in every `cargo test`. `QA_ROBUSTNESS_ITERATIONS` and `QA_ROBUSTNESS_SEEDS` scale a campaign. Every failure report names the seed, the iteration and the input bytes (hex), so every case is reproducible.
- **Strict JSON (B3-03)**, `json::parse_strict`:
  - **Positive.** A random value (depth 0..12, Unicode across all planes, controls, quotes, boundary integers, unique keys) is serialized with random whitespace and escape spellings. The parse must equal the model exactly.
  - **Negative.** A planted defect must yield its exact code: BOM, raw NUL, escaped NUL, invalid UTF-8 (lone continuation, overlong, encoded surrogate, beyond U+10FFFF, truncated), lone or mis-ordered surrogate escapes, raw control characters, floats and exponents, `-0`, unsafe integers, leading zero, bad literals, bad escapes, trailing commas, missing colons, non-string keys, a duplicate key spelled with an escape, trailing content, depth limit+1. This exercises 12 of the 13 codes. The 13th, `JSON_TOO_LARGE`, is covered by the size-boundary test.
  - **Boundaries.** Exactly 262144 bytes and depth 12 are accepted; one more byte or level is refused. 100000 nested containers are refused without deep recursion.
  - **Havoc.** Arbitrary mutations of valid documents and of random bytes must never panic and must refuse only with known `Json` codes. Every accepted input must satisfy every strict rule (size, no BOM, no raw NUL, valid UTF-8, depth, unique keys, NUL-free strings, safe integers), parse deterministically and round-trip through the CRS-1 canonical encoder.
- **P0 framing (B3-02)**, `wire::decode_client_frame` and `decode_broker_frame`:
  - every result is structurally consistent (`consumed`, `needed`, limits, payload slice);
  - **prefix consistency**: a shorter prefix is always `Incomplete`; an oversize or unknown header is refused as soon as its deciding bytes are present and for any longer buffer, so an oversize frame can never be truncated into a shorter valid one;
  - **chunking invariance** of frame streams under random split points (including 1-byte chunks), checked against a one-shot decode, with a bounded buffer;
  - an encode/decode round trip at 0, 1, limit−1 and limit, with limit+1 refused;
  - **the root P0 path**: a mutated client frame goes through strict JSON to the closed CREATE request (`parse_request`); refusals may only be `Json` or `Schema` kinds.

### 14.4 Results

| Run | Toolchain | Result |
|---|---|---|
| WSL, `cargo test` (debug, default seeds) | rustc/cargo 1.93.1 | `--locked --offline`, 0 warnings; **107 passed, 0 failed** (99 existing unchanged + 8 new) |
| WSL, extended campaign (release) | rustc/cargo 1.93.1 | `QA_ROBUSTNESS_ITERATIONS=200000`, seeds 1592459265, 1592459266, 1592459267, 42, 20261127 (5 seeds distinct from the defaults): **all 8 robustness tests pass**, 268 s. About 1,000,000 iterations per target; 1,000,000 positive documents parsed to their model; about 3,000,000 frames reassembled; 0 panics |
| Accepted WP2 VM (instance `wp2-r1-b3-1`; only `lo`; F-WZ disk flags; no reconfiguration) | Debian rustc/cargo 1.85.1+dfsg1-1+deb13u1 | `cargo build`, `cargo build --release`, `cargo test` as the runner: 0 warnings; **107 passed, 0 failed**. Release campaign `QA_ROBUSTNESS_ITERATIONS=50000`, default seeds: **pass**, 0 panics. VM disk still 0 unwritten blocks |

Refusal classes exercised in the WSL extended campaign:
- JSON negative: all 12 planted classes (each 10870 to 182518 times).
- JSON havoc: 28856 accepted inputs, all invariant-checked, plus 12 refusal codes.
- Wire: 39004 complete, 123952 incomplete, 465086 `WIRE_FRAME_TOO_LARGE` and 371958 `WIRE_UNKNOWN_KIND`.
- P0 path: 5015 requests accepted, 664272 refused as JSON and 58794 refused by the schema.

The Debian campaign shows the same classes at 3×50000 iterations.

**Oracle sensitivity (mutation check).** Each defect below was planted in a throwaway copy of the crate, never in the candidate, and the harness ran against it:
- **Killed (7):**
  - M1: no raw-NUL precheck;
  - M2: depth limit off by one;
  - M3: no duplicate-key check;
  - M4: no safe-integer bound;
  - M5b: a lone high surrogate decodes to U+FFFD;
  - M6: client frame limit off by one;
  - M7: broker length checked after buffering.
- **Survived (1):** M5 (removing the explicit lone-low-surrogate arm) is *equivalent*: `char::from_u32` refuses surrogates with the same code, so behaviour does not change.

Records: operator-local `~/r1-wp3b-b3/` (`campaign-wsl/`, `debian/`, `mutants/results.txt`).

### 14.5 Findings

No confirmed defect. Observations from the assessment:
- **B3-O1.** Both parsers keep a fixed check order. For JSON: size, BOM, raw NUL and UTF-8 before parsing. For frames: header complete, then length against the limit, before any payload is needed. Container recursion is bounded by `max_depth`, and decoding is zero-copy, so memory is bounded by the input buffer.
- **B3-O2.** Lone low surrogates are refused twice (explicit arm and `char::from_u32`); this is defence in depth, not a defect.

### 14.6 Invariants

- `Cargo.toml`, `Cargo.lock`, `vendor/` and `.cargo/` unchanged: `hmac-sha256` 1.1.15 is the only dependency (A8). No dev-dependency was added.
- No `src/` change; no `unsafe`, FFI, OS-specific API, process, file, network or environment access in the library. The harness reads two optional environment variables in test code only.
- No existing test, fixture or vector changed; the portability guard passes unchanged.
- OD-04, OD-06, product, demo, npm package and CI unchanged.

### 14.7 Engineering-check crosswalk (B3)

| AC | Engineering checks | Status |
|---|---|---|
| AC-B3-01 Exact baseline verified | `origin/main` = ecec4ef5…, tree d9811dad…, checked before branching; the branch starts there | MET |
| AC-B3-02 Verification method complies with A8 | PO-B3-1: std-only, test-only harness built with the existing Debian `rustc`/`cargo`; no rustup, nightly, crate or system package; `--locked --offline` | MET |
| AC-B3-03 P0 framing robustness evidence recorded | §14.3–§14.4: wire and P0-path campaign, prefix consistency, chunking invariance, limits, mutation check M6/M7 | MET |
| AC-B3-04 Strict JSON robustness evidence recorded | §14.3–§14.4: positive, negative, boundary and havoc campaign, mutation check M1–M5b | MET |
| AC-B3-05 Existing 99 regression tests pass | 99/99 unchanged pass in WSL and on Debian (within 107/107) | MET |
| AC-B3-06 Production dependency budget preserved | Dependency inputs unchanged; no dev-dependency | MET |
| AC-B3-07 Portability preserved | No `src/` change; portability guard passes; Debian rustc 1.85.1 build and tests pass | MET |
| AC-B3-08 D-10 evidence and readiness matrix updated | This section and §14.8 | MET |
| AC-B3-09 No new runtime capabilities | Test files only | MET |
| AC-B3-10 Execute DISABLED | No execution capability; product state untouched | MET |

### 14.8 D-10 / L1 disposition and readiness

| Item | Status after B3 |
|---|---|
| D-10 L1 fuzzing of the P0 frame parser and the strict JSON parser | **PARTIAL.** A method is established (PO-B3-1), and a reproducible std-only black-box campaign with strong oracles is recorded (§14.4): no defect, all non-equivalent mutants killed. **OPEN:** (a) the PO decision on whether this black-box campaign satisfies the A8 "fuzzing" requirement, or whether a coverage-guided campaign (needing a toolchain-budget extension) is required; (b) the WP8 CI fuzz job (amendment WP8 row) |
| L1 (OD-06 §19.1; Q2 "memory-safe parser (A8) plus fuzzing") | **OPEN.** The memory-safe parser part is in place (`#![forbid(unsafe_code)]`, A8 Rust). The fuzzing part is PARTIAL (D-10). The process-level prechecks are runtime (WP4+). The disposition belongs to WP7 qualification (Q2) |
| All other WP3 and deferred items | OPEN, unchanged (§12.8, §13) |

Full WP3 is INCOMPLETE. No runtime qualification, execution activation or release approval is claimed.

## 15. B3 post-merge lifecycle record (2026-11-27)

- PO authority: `OD-R1-STAGE5-WP3-B-NEXT-3-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-3-CLOSURE` APPROVED.
- [PR #288](https://github.com/TarasovArtem/qa-ai-agent/pull/288): bounded B3 test/documentation scope MERGED / POST-MERGE CERTIFIED. Reviewed HEAD `d34737ba20aa1720275d247c10a0cedf5d1b20a0`, TREE `de919d83350ba8e9bcee92186a776ee938324b9b`.
- Supplied exact-head Architecture and HEAVY defensive Security verdicts APPROVED; AC-B3-01..10 accepted; no confirmed findings. A8 compliance accepted for bounded B3 only; no risk waiver or final qualification.
- Exact-head [PR CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46044273049) 7/7 SUCCESS. Merge `7d726b6b0c8d7d709a121f2ac2588e835de5aa8a`, STANDARD_TWO_PARENT; parents `ecec4ef5cb20c3bdee900d03c0f5eea6917e667c` and reviewed HEAD; merge TREE equals reviewed TREE. Fresh automatic [push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46046420379) on exact merge SHA/main, 7/7 SUCCESS. GitHub identities and CI verified by PM.
- Accepted reported WSL and Debian builds and 107/107 tests and bounded robustness evidence; no Rust job in repository CI, no independent rerun. Finite campaigns do not establish exhaustive assurance or runtime qualification.
- D-10 remains PARTIAL: final method/evidence disposition and WP8 CI integration remain outstanding. L1 remains OPEN; runtime and qualification obligations preserved. All other deferred requirements retain existing dispositions. Full WP3 INCOMPLETE; further implementation requires separate authority; WP4–WP9 NOT AUTHORIZED. Execute DISABLED; TPR SUSPENDED / NOT RELEASED; Issue #199 OPEN; WIP = 1 during closure.

## 16. Slice B5: data-only A3/C1a policy consistency (OD-R1-STAGE5-WP3-B-NEXT-5)

| Item | Value |
|---|---|
| Authority | `OD-R1-STAGE5-WP3-B-NEXT-5-IMPLEMENTATION` (APPROVED); B5 preflight and scope approved by the PO; B5-01..06 and AC-B5-01..12 supplied by the PO at implementation preflight |
| Base | `main` db0fa40020e8c214249f932e61e69dcb80710181, tree 040069a3d6fc65920ebdafde5bc827b9c8920d9a |
| Inputs | OD-06 §4.3 item 1, §5.1, §5.2, §5.4; amendment A3 (A3.1–A3.4, §4.3 A3 negative vectors), A8; readiness matrix §6, §12.8, §14.8 |
| Status | Development implementation. Data only. **D-02 PARTIAL.** No authentication, runtime integration or execute change. **Execute DISABLED** |

### 16.1 Components (as issued)

```text
B5-01: Data-only A3/C1a observation models.
B5-02: Data-only authentication policy consistency checks.
B5-03: Data-only integrity policy consistency checks.
B5-04: Reuse existing enrollment and compatibility models.
B5-05: Synthetic acceptance and refusal tests.
B5-06: Evidence record and readiness matrix.
```

| Component | Delivered |
|---|---|
| B5-01 | `src/observation.rs`: `Provenance::Synthetic` (the only provenance this crate can express) and `SyntheticConsistency`, a dataless result marker. `src/caller.rs`: `CallerObservation`, which covers euid, ruid, the argv count, fd 0 and fd 1 (type, `SO_DOMAIN`, `SO_TYPE`, `SO_PEERCRED`), the fd 0 pidfd, the three item 5 environment values and the item 6 policy flag. `src/integrity.rs`: `ArtifactObservation` for the §5.2 components. Every observed field is an `Option` |
| B5-02 | `caller::check_caller`: A3.2 items 1–6, in order |
| B5-03 | `integrity::check_artifacts`: the §5.2 table as `ARTIFACT_RULES`. `check_broker_self_digest`: §5.4. `check_c1a`: artifact integrity, then the caller check. `check_compatibility_integrity`: the B1 binding plus the broker self-digest |
| B5-04 | The B1 `Enrollment` and `Caller` (enrolled uid, gid and account), `CompatibilityRecord` and `check_enrollment_binding` are reused unchanged. Tests use the B1 vectors |
| B5-05 | `tests/b5_policy.rs`: 15 tests |
| B5-06 | This section |

Error kinds `Caller` and `Integrity` are added to `error.rs`. No existing module, test or vector changed.

### 16.2 Acceptance criteria (immutable, as issued)

```text
AC-B5-01: Exact baseline verified.
AC-B5-02: Implemented policy checks map to unambiguous
          OD-06 and A3 requirements.
AC-B5-03: Existing enrollment and compatibility models reused.
AC-B5-04: Missing, inconsistent or invalid observations
          cannot establish policy acceptance.
AC-B5-05: Data-only acceptance grants no authentication
          status or execution authority.
AC-B5-06: Applicable synthetic acceptance and refusal
          tests pass.
AC-B5-07: Existing 107 portable and 34 Linux regression
          tests pass.
AC-B5-08: WSL and Debian Rust 1.85.1 builds pass.
AC-B5-09: Existing dependency budget preserved.
AC-B5-10: No privileged operation, executable broker,
          runtime integration or new execution capability.
AC-B5-11: Evidence and readiness matrix updated;
          outstanding qualification obligations preserved.
AC-B5-12: Product, npm package and demo unchanged;
          Execute DISABLED.
```

### 16.3 Normative mapping

| Check (code) | Source text |
|---|---|
| `CALLER_NOT_ROOT`, `CALLER_ARGV` | A3.2 item 1: "euid = ruid = 0 and argv is empty"; OD-06 §4.3 item 1 "effective root, zero argv" |
| `CALLER_FD_NOT_SOCKET`, `CALLER_FD_NOT_UNIX_STREAM` | A3.2 item 2: "fd 0 and fd 1 are each `S_ISSOCK`, with `SO_DOMAIN = AF_UNIX` and `SO_TYPE = SOCK_STREAM`" |
| `CALLER_PEER_MISMATCH`, `CALLER_PEER_PID`, `CALLER_PEER_IDENTITY` | A3.2 item 3: "`SO_PEERCRED` on fd 0 and fd 1 returns the same pid, which is > 1, and uid/gid equal to the enrolled `caller.uid`/`caller.gid`" |
| `CALLER_PIDFD_DEAD`, `CALLER_PIDFD_IDENTITY` | A3.2 item 4: "a pidfd of a live process whose real and effective uid equal `caller.uid`" |
| `CALLER_ENV_ABSENT`, `CALLER_ENV_MISMATCH` | A3.2 item 5: the three variables "are present and equal the enrolled caller (a consistency cross-check only; never sufficient on its own)"; OD-06 §5.1 "never ordinary SUDO_UID as account proof". They are checked only after items 1–4 pass |
| `CALLER_POLICY_UNQUALIFIED` | A3.2 item 6: "The effective sudo policy is qualified (A3.3)" |
| All caller codes | A3.2: "Failure of any of these → REFUSED/CALLER_REFUSED (exit 5)". Mapping internal codes to public reasons stays D-12 (WP4) |
| `INTEGRITY_TYPE`, `INTEGRITY_OWNER`, `INTEGRITY_MODE`, `INTEGRITY_FILE_CAPABILITY`, `INTEGRITY_ANCESTORS`, `INTEGRITY_LIBRARIES` | OD-06 §5.2 table: Broker "root:root 0755, regular/non-symlink/no setuid or file capability, protected ancestors/libraries"; "/etc/qa-agent-controller-v1 / enrollment.json root:root 0700 / 0600"; "/usr/local/share/qa-agent-controller-v1 / compatibility.json root:root 0755 / 0644, regular/non-symlink, protected ancestors"; "sudoers.d exact rule root:root 0440, protected parent"; "/var/lib/qa-agent-controller-v1 root:root 0700". OD-06 §4.3 item 1: "Artifact/config/state integrity"; §5.2 "Runner-controlled/replaced broker/config invalid" |
| `INTEGRITY_BROKER_DIGEST_FORMAT`, `INTEGRITY_BROKER_DIGEST` | OD-06 §5.4: "brokerSha256 equals the digest the broker computes over its own fixed installed artifact" |
| `check_compatibility_integrity` | OD-06 §5.4 data agreements (B1 `check_enrollment_binding`) plus the line above |
| `check_c1a` order | A3.2 authenticates "before reading any enrollment-dependent or protected state beyond the C1a integrity checks"; the caller comparison uses the enrolled caller of the integrity-checked enrollment |

### 16.4 Interpretations for review (each is fail-closed)

| ID | Interpretation |
|---|---|
| I-B5-1 | A3.2 item 5 "equal" means exact string equality: the uid and gid variables must equal the canonical decimal form of the enrolled integer (`1001`; not `01001` or `+1001`), and the user variable must equal the enrolled account byte for byte |
| I-B5-2 | A3.2 item 4 does not say the pidfd process must be the `SO_PEERCRED` pid. The model does not carry a pidfd pid and does not compare it. Binding the peer further (for example its start time) is the open RQ-1 |
| I-B5-3 | The item 6 policy flag is an input established only by A3.3 qualification. This crate never derives it, and an absent flag refuses |
| I-B5-4 | §5.2 permissions such as "0755" are exact permission bits including set-id and sticky bits (`st_mode & 0o7777`), as in B4 W5. Any set-id or sticky bit therefore refuses |
| I-B5-5 | Type requirements: the broker and compatibility record are regular files (stated). `enrollment.json` must be a regular file because it is read through a no-follow open of a fixed data location (OD-06 §4.3 item 2). The configuration, compatibility and state locations must be directories (the rows name directories). The invocation rule's type is not constrained beyond owner, mode and protected parent, because §5.2 names no type and no file name for it |
| I-B5-6 | C1a artifact set: the §5.2 rows above. B and `B/workloads` are §5.6.3 (W1–W5, B4). The journal, claim and tombstone files are the protected store (WP4). The state location's filesystem type is F2 (B4) |
| I-B5-7 | `check_broker_self_digest` and `check_compatibility_integrity` implement §5.4 agreements that OD-06 places at CREATE step C7, not in C1a. Placing them is WP4 |

### 16.5 Test evidence

| Run | Portable crate | B4 Linux crate (unchanged; built against the changed portable crate) |
|---|---|---|
| WSL Ubuntu, rustc/cargo 1.93.1 | **122/122** (107 existing + 15 B5), 0 warnings; debug and release builds | **34/34**, 1 ignored, 0 warnings |
| WP2 VM, Debian 13, rustc/cargo 1.85.1+dfsg1-1+deb13u1, as `qarunner` (uid 1001), instance `wp2-r1-b5-1` | **122/122**, 0 warnings; debug and release builds | **34/34**, 1 ignored, 0 warnings. RESULT PASS; snapshot unchanged; no network device |

The 15 B5 tests cover:
- acceptance of a consistent observation, with a dataless result;
- A3.2 items 1–6, including every A3 negative vector that can be expressed as data:
  - spoofed environment values;
  - a direct root invocation;
  - fd 0 or fd 1 as a pipe, regular file, character device (tty, pty or `/dev/null`), block device, directory or symlink;
  - other socket domains and types;
  - different peers;
  - pid ≤ 1;
  - a socket from another uid;
  - a non-enrolled caller;
  - a dead pidfd;
  - a peer whose real or effective uid differs, as in another user namespace;
  - an unqualified policy;
- every missing observation (14 cases);
- the order of the A3.2 items;
- the §5.2 table rows;
- artifact acceptance and 23 refusal cases, including missing, duplicated and absent components;
- the broker self-digest and the B1 binding order;
- the C1a composition order;
- a source scan showing that no B5 module defines an authentication or authority result.

Ten targeted mutants were each killed by the intended test:
- pid > 1 weakened;
- peer equality removed;
- the fd 1 identity check removed;
- a missing pidfd treated as a pass;
- the user check removed;
- an absent policy flag treated as a pass;
- the mode masked to 0o777;
- the file-capability check removed;
- duplicate observations allowed;
- the C1a order swapped.

The A3 negative vectors that need a real process, socket or `sudo` configuration remain runtime obligations (§16.7):
- `sudo -E` and any option;
- a relaying `use_pty` or I/O log;
- passing a socket with `SCM_RIGHTS`;
- user-namespace mapping as a live effect;
- the rule that every refusal happens before any protected-store read or write.

### 16.6 Invariants

- The dependency budget is unchanged: `Cargo.toml`, `Cargo.lock` and `vendor/` are untouched, and the lock still holds only `hmac-sha256` 1.1.15.
- The B4 Linux crate is unchanged.
- The crate-wide portability guard (no OS, process, filesystem, environment, network, FFI, `unsafe` or `sudo`/`systemd`/`dbus` token) applies to the new modules unchanged; its exemptions were not extended.
- No binary, no runtime integration, no kernel-backed observation and no privileged operation.
- No result type represents authentication or authority (`b5_sources_define_no_authentication_or_authority_result`).
- Product (`scripts/ai`), npm package (`files` list) and demo are unchanged.
- **Execute DISABLED.**

### 16.7 Updated WP3 readiness (after B5)

| WP3 / deferred item | Status after B5 |
|---|---|
| #4 C1a integrity gate | **Data part done (B5):** §5.2 artifact integrity rules and the C1a order over synthetic observations; enrollment and compatibility schema (B1). **OPEN:** observing the live artifacts (descriptor-opened, no-follow fstat, file capability, ancestors and libraries), the runtime placement as the first step of P1 and as R1a |
| #5 A3 caller authentication | **Data part done (B5):** A3.2 items 1–6 over synthetic observations. **OPEN:** kernel observation (`fstat` of fd 0/1, `SO_DOMAIN`/`SO_TYPE`, `SO_PEERCRED`, `SO_PEERPIDFD` and pidfd liveness/uids, the environment), C1a/R1a placement, RQ-1 |
| #6 A3 negative vectors on the VM | OPEN (runtime and A3.3 qualification) |
| #7 Enrollment/compatibility (§5.4) | Data part done (B1); **broker self-digest agreement done as data (B5)**. **OPEN:** computing the installed broker digest, live builds equal qualification, reading the fixed files, C7 placement |
| D-02 | **PARTIAL:** portable data models and policy checks done (B5); runtime part OPEN (WP4) |
| D-04, D-05, D-06b, D-07..D-13, D-15, L1, OQ-1, RQ-7, L2–L7, K-1, I1–I5, Q1–Q7, R-3, O-B4-P1..P5, AC-OQ2-07, PQ-OQ2-1 | OPEN, unchanged |
| F-B4-01 | Accepted for development scope only (B4 lifecycle record in `native/qa-agent-controller-v1-linux/B4-EVIDENCE.md`). The trusted build-host compiler, wrapper, executable search path and environment remain required. No risk waiver and no reproducible-build certification |

Full WP3 is INCOMPLETE. No authentication, runtime qualification, execution activation or release approval is claimed.

### 16.8 Engineering-check crosswalk (B5)

| AC | Evidence |
|---|---|
| AC-B5-01 | The base above, verified locally and on the remote before work |
| AC-B5-02 | §16.3 maps every code to its quoted OD-06 or A3 text. The interpretations are §16.4 (for review) |
| AC-B5-03 | B5-04: the B1 `Enrollment`/`Caller`, `CompatibilityRecord` and `check_enrollment_binding` are reused, and the tests use the B1 vectors |
| AC-B5-04 | Every observed field is `Option`, and an absent one refuses. The 14 caller cases and the artifact cases cover missing, inconsistent and invalid observations, and mutants show that treating absence as a pass is caught |
| AC-B5-05 | `SyntheticConsistency` is a dataless marker accepted by no API; the source scan finds no authentication or authority result type; the module documentation says so |
| AC-B5-06 | 15/15 B5 tests on WSL and on Debian |
| AC-B5-07 | The 107 existing portable tests and the 34 Linux tests pass on WSL and on Debian |
| AC-B5-08 | Debug and release builds and tests `--locked --offline` with WSL 1.93.1 and Debian 1.85.1 |
| AC-B5-09 | Lock, manifest and vendor directory unchanged; the portability guard's lock assertion passes |
| AC-B5-10 | Data-only modules under the portability guard; no binary; the Debian run as the unprivileged runner |
| AC-B5-11 | §16.7, with the outstanding obligations preserved |
| AC-B5-12 | Only `native/qa-agent-controller-v1/` changed; Execute DISABLED |

### 16.9 Delivery record (OD-R1-STAGE5-WP3-B-NEXT-5-DELIVERY)

- The six implementation and test files (`src/caller.rs`, `src/error.rs`, `src/integrity.rs`, `src/lib.rs`, `src/observation.rs`, `tests/b5_policy.rs`) are byte-identical to the tested candidate manifest `2afe6f02`.
- This file differs from that manifest by documentation only: the F-B4-01 status in §16.7 is corrected from "OPEN" to its recorded B4 disposition, and this §16.9 is added.
- No implementation, test, vector, dependency, B4 or contract change. The tested results in §16.5 are reused, not rerun.

## 17. B5 post-merge lifecycle record (2026-11-28)

- PO authority: `OD-R1-STAGE5-WP3-B-NEXT-5-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-5-CLOSURE`.
- [PR #296](https://github.com/TarasovArtem/qa-ai-agent/pull/296), reviewed HEAD `bf7562a483c0b7345a0102278287c85dadbf78c2`, reviewed TREE `e693cf9436210e5b0a15e48e56bc0cb68306640c`.
- Standard two-parent merge `e2ff9713c5f0a7e40fea71c9144eafcc491e7886`; parents `db0fa40020e8c214249f932e61e69dcb80710181` and the reviewed HEAD. Merge tree equals reviewed tree.
- Architecture and Security APPROVED on the reviewed HEAD, no confirmed findings; B5-01..06 and AC-B5-01..12 accepted within the data-only development scope. I-B5-1..7 accepted within that scope, without changing the governing contract.
- Supplied regression evidence: WSL/Debian 122/122 portable tests and 34/34 Linux tests (one ignored); 10/10 targeted mutation checks. Reused, not rerun.
- [Exact-head PR CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46164630220) 7/7 SUCCESS; [fresh automatic push-event CI on exact merge SHA](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46166291772) 7/7 SUCCESS. Merge topology and CI verified via GitHub; repository CI does not build the Rust crates.
- B5 COMPLETE_ON_MAIN for the authorized data-only development slice only. D-02 remains PARTIAL. Synthetic consistency is not authentication or execution authority.
- All runtime and qualification obligations in §16.7 retain their OPEN dispositions, including RQ-1, C1a/R1a placement, A3 qualification, C7 runtime integration and public reason mapping. F-B4-01 retains its accepted development-scope disposition and trusted build-environment requirements.
- Full WP3 INCOMPLETE; further implementation and WP4–WP9 NOT AUTHORIZED; Execute DISABLED.

## 18. B6 consolidated readiness record (2026-11-28)

- Baseline `ab597a141098893e84cbf8726406760c0e6c2e0b`, tree `864dcb4181096a7fe6cc19a9375651ffeee32fd3`.
- PO authorities: `OD-R1-STAGE5-WP3-B-NEXT-6-READINESS`, `OD-R1-STAGE5-WP3-B-NEXT-6-DESIGN-RESOLUTION`, `OD-R1-STAGE5-WP3-B-NEXT-6-DESIGN-C1`, `OD-R1-STAGE5-WP3-B-NEXT-6-DESIGN-PARTIAL-ACCEPTANCE`, `OD-R1-STAGE5-WP3-B-NEXT-6-DESIGN-C2`, `OD-R1-STAGE5-WP3-B-NEXT-6-CLOSURE-DELIVERY`.
- B6 read-only readiness assessment accepted. B1–B5 development evidence reused. No new implementation, tests, qualification or risk waiver.
- D-10(a) Option A APPROVED: existing B3 std-only black-box method and development evidence accepted. No toolchain expansion. D-10 overall PARTIAL; D-10(b), L1 and Q2 OPEN.
- C1 design record reported SHA-256 `e04bb91261c6f9f73a11a5d045eb66d038fc34575fbf841caf020ae26025c30a`: targeted Security assessment returned CHANGES_REQUIRED. C2 record reported SHA-256 `3b94ad0609a7397232e05801d2ac95657b432815a0a1d99ff0d418cf70228bd1`: PM partial assessment only; no fresh Security approval claimed.
- PO-X2: approved sequencing direction; mandatory verification preserved across WP3/WP4/WP7. PO-X3: additive identity requirements accepted conditionally; RQ-1 OPEN. PO-X4a: protection requirements accepted in principle, enforcement assurance OPEN. PO-X4b: mandatory live comparisons preserved; unresolved sources and grammars OPEN. PO-X4c: Option 5c, G6 OPEN without waiver. PO-X5: D-04 ownership split approved; D-04a/B7 fixture amendments require scoped implementation authority. No normative amendment is enacted by this record.

| Gate | Current disposition |
|---|---|
| G1 — A3 runtime authentication | BLOCKED in relevant portions; PO-X1 and identity assurance unresolved; RQ-1 OPEN |
| G2 — A3 VM verification | OPEN; all mandatory verification retained under approved sequencing direction, normative amendment outstanding |
| G3 — Live C1a integrity | OPEN; enforcement assurance and integration outstanding |
| G4 — Live compatibility | OPEN; evidence sources, grammars, integration outstanding |
| G5 — D-04 integration | OPEN; D-04a/b WP3, D-04c broker WP4 and client WP6 |
| G6 — Qualified fingerprint closure | OPEN, Option 5c, no waiver |
| G7 — Consolidated WP3 acceptance | PENDING; no WP3 closure |

- B7-A root identity consistency is a proposed next slice only; no implementation authority issued. Original B7 criteria remain proposed, not accepted as met. Other B7 portions remain blocked or outstanding.
- WP4 entry NOT MET; E1–E8 remain subject to their applicable dispositions and separate authority. D-02 PARTIAL; D-03/D-04 runtime and all other deferred obligations remain OPEN. OQ-2 overall OPEN, AC-OQ2-07 and PQ-OQ2-1 OPEN. F-B4-01 and F-B4-02 retain development-scope dispositions.
- Full WP3 INCOMPLETE; WP4–WP9 NOT AUTHORIZED; Execute DISABLED.

## 19. Slice B7A: D-04a/D-04b root-identity consistency (OD-R1-STAGE5-WP3-B-NEXT-7A)

| Item | Value |
|---|---|
| Authority | `OD-R1-STAGE5-WP3-B-NEXT-7A-IMPLEMENTATION` (APPROVED); D-04 split PO-X5 (§18) |
| Base | `main` 8bc5e513bcce4cba94afd1b84f9c5fc305de919a, tree 01f50afcd30a70f089784ecd94824c69104ba837 |
| Inputs | OD-06 §4.2 ("digest=H matching Stage 4 root-identity-v1"), §5.5, §8.1 item 6; Stage 4 root-identity-v1 (`root_identity`, B2); PO-B2-2; B4 §5.5 walk |
| Status | Development implementation. No authentication, runtime integration, qualification or execute change. **Execute DISABLED** |

### 19.1 Scope (as issued)

```text
B7A-01: D-04a request root-identity consistency.
B7A-02: D-04a enrollment root-identity consistency.
B7A-03: D-04b defensive live root-identity consistency.
B7A-04: Necessary, individually documented regression
        fixture amendments.
B7A-05: Unprivileged development verification.
B7A-06: Evidence and readiness records.
```

| Item | Delivered |
|---|---|
| B7A-01 | `request::validate_request` calls the approved `root_identity::verify` on the CREATE root **after every existing schema rule**. RECONCILE has no root and is unaffected |
| B7A-02 | `enrollment::validate_enrollment` calls `root_identity::verify` on every `roots[].root`, after every existing schema, placement and overlap rule |
| B7A-03 | Linux crate `roots::live_root_identity(dR, walked_path, claimed)`: the claimed path is the walked path; the claimed dev and ino are dR's live values; the claimed digest equals root-identity-v1 of (walked path, live dev, live ino). `root_procedure` applies it to every enrolled root right after M4. New refusal clause `Check::RootIdentity` |
| B7A-04 | FA-1..FA-9 (§19.3) |
| B7A-05 | WSL and the WP2 VM as the runner (§19.4) |
| B7A-06 | This section |

### 19.2 Acceptance criteria (immutable, as issued)

```text
AC-B7A-01: Exact baseline verified.
AC-B7A-02: D-04a root-identity consistency is enforced
in request validation using the existing approved
root-identity model.
AC-B7A-03: D-04a root-identity consistency is enforced
in enrollment validation using the same governing rules.
AC-B7A-04: D-04b live root identity is assessed against
the existing approved identity and filesystem requirements.
AC-B7A-05: Missing, inconsistent or unavailable identity
evidence cannot establish successful consistency.
AC-B7A-06: Existing canonical formats, digest algorithms,
dependency budget and unrelated validation behavior
remain unchanged.
AC-B7A-07: Applicable synthetic and unprivileged
development tests pass.
AC-B7A-08: Existing 122 portable and 34 Linux regression
tests pass; every necessary fixture amendment is
individually identified, authorized and documented.
AC-B7A-09: WSL and Debian Rust 1.85.1 builds pass using
the approved offline dependency set.
AC-B7A-10: No authentication mechanism, execution authority,
broker binary, privileged operation or VM change is added.
AC-B7A-11: Evidence and readiness records distinguish
development acceptance from runtime integration
and qualification.
AC-B7A-12: D-04c and all other outstanding obligations
remain OPEN; product, npm package and demo unchanged;
Execute DISABLED.
```

### 19.3 Regression fixture amendments (B7A-04; each necessary, individually identified)

Each amendment exists only because a fixture carried a placeholder digest, or deliberately changed a root's path, dev or ino for an unrelated rule. That was valid under the former format-only check and is now refused by D-04a. No assertion about any other rule was removed or weakened.

**Independent digest values.** Every literal value inserted was computed independently by the repository's Stage 4 JavaScript (`scripts/ai/cli/stage4-principal.js` `rootDigest`, Node 22.23.3) and by `root_identity::digest`, and the two agree. In each run the JavaScript first reproduced the published Stage 4 golden `sha256:23082e5b…`.

| ID | File | Change | Why necessary |
|---|---|---|---|
| FA-1 | `tests/vectors/b1-enrollment.json` | `roots[0].root.digest`: placeholder `sha256:6666…6666` → `sha256:b6aaf1898a7b339232d349409e48c51f63acbce91c1e0f6f389403fbb1872745` (JS = Rust = the existing B2 JS vector `b2-root.h`) | The placeholder is not this record's root identity. B1 profile and compatibility digests do not cover the root, so they are unchanged |
| FA-2 | `tests/common/mod.rs` `valid_create()` | `root.digest`: placeholder `h('a')` → `sha256:ad56c9f7901f93cc481cf0bdb600fef1fc32d7a901d6bf64f707a5dc97c66cb9` (JS = Rust) | Shared CREATE fixture |
| FA-3 | `tests/b1_common/mod.rs` | New helper `reseal_root`, which recomputes a root record's digest with the approved function (same approach as B2 `binding.rs` `root_value`) | Lets fixtures that move a root stay internally consistent |
| FA-4 | `tests/enrollment.rs` | `with_workspace`, `root_at` and the `root_path` closure reseal the root they move or create | Their tests check workspace, placement, overlap and count rules, not identity. Refusal cases are unchanged, because those rules run first |
| FA-5 | `tests/request.rs` `root_identity_grammar` | The ino-`0` acceptance case carries its digest `sha256:449c906e120aaec08df4c4585a1d024ebde66c45c8e8fd9e193dcb601b514e1d` (JS = Rust). **Added:** the same change without the digest is refused (`ROOT_IDENTITY_MISMATCH`) | Grammar acceptance of ino `0` is preserved |
| FA-6 | `tests/binding.rs` `request_agreement` | The tampered-root-digest case is asserted on `validate_request` (same kind and code, `RootIdentity`/`ROOT_IDENTITY_MISMATCH`). **C1 (ARCH-B7A-01):** the direct B2 assertion is restored: a validly parsed `CreateRequest` whose root digest is then altered in memory is refused by `check_request_agreement` itself with the same kind and code | The refusal now also happens one layer earlier. The B2 agreement's own root-identity check stays directly covered |
| FA-7 | `tests/binding.rs` `enrollment_agreement` | "Not enrolled" now uses a different, internally consistent root identity (ino `262146`, resealed) instead of FA-1's former placeholder | The B2 test relied on the placeholder to make the binding's root absent |
| FA-8 | `tests/request.rs` `input_limits_exact_boundaries` | The 4096-byte path and 20-digit dev acceptance cases are resealed | They test length limits, not identity |
| FA-9 | `tests/robustness_wire.rs` P0 oracle | Besides `Json` and `Schema`, the oracle also accepts exactly `RootIdentity`/`ROOT_IDENTITY_MISMATCH`, tallied separately | A random byte mutation inside `root.path`, `dev` or `ino` now produces this refusal. Any other kind or code still fails the oracle. Panics are still caught |

### 19.4 Test evidence

| Run | Portable crate | Linux crate |
|---|---|---|
| WSL, rustc/cargo 1.93.1 | **127/127** (122 existing, with FA-1..FA-9, + 5 B7A), 0 warnings | **35/35** (34 + 1 B7A), 1 ignored, 0 warnings |
| WP2 VM, Debian 13, rustc/cargo 1.85.1+dfsg1-1+deb13u1, as `qarunner`, instance `wp2-r1-b7a-1` | **127/127**, 0 warnings; debug and release builds | **35/35**, 1 ignored, 0 warnings. RESULT PASS; snapshot unchanged; no network device; disk fully written |

New tests:
- `tests/b7a_root_identity.rs`:
  - independent JS parity of every fixture digest;
  - the request rule: each of path, dev and ino changed, and a foreign or placeholder digest;
  - the request precedence of four pre-existing schema refusals, and RECONCILE unaffected;
  - the enrollment rule, including a second root;
  - the enrollment precedence of placement, device, grammar and qualification refusals.
- Linux `tests/roots.rs` `live_root_identity_d04b`: positive on a scratch tree; stale digest; claimed path other than the walked path; claimed dev or ino other than live, each with a self-consistent digest; another walked directory.

Targeted mutants:

| Mutant | Killed by |
|---|---|
| Request check removed | `request_root_identity_is_enforced`, `request_agreement`, `root_identity_grammar` |
| Enrollment check removed | `enrollment_root_identity_is_enforced` |
| Only the first enrolled root checked | `enrollment_root_identity_is_enforced` |
| Request check moved before the schema rules | `request_schema_refusals_keep_precedence` |
| D-04b path check removed | `live_root_identity_d04b` |
| D-04b dev/ino check removed | `live_root_identity_d04b` |
| D-04b digest check removed | `live_root_identity_d04b` |
| D-04b call removed from `root_procedure` | **Survives**; see F-B7A-01 |

### 19.5 Interpretations for review

| ID | Interpretation |
|---|---|
| I-B7A-1 | The D-04a check runs after every existing rule of the validator, so every pre-existing refusal keeps its code (AC-B7A-06). A record that passes every other rule and carries an inconsistent digest is refused |
| I-B7A-2 | The refusal reuses the existing approved model error (`ErrorKind::RootIdentity`, `ROOT_IDENTITY_MISMATCH`). Mapping to public reasons stays D-12 (WP4) |
| I-B7A-3 | D-04b's `rootPath` is the canonical path the §5.5 walk resolved (descriptor walk, no symlink, no mount crossing). That is the Stage 4 §17.2 "resolved native path" for a canonical root. dev and ino are the live `statx` values with the glibc `makedev` encoding (I-B4-5) |
| I-B7A-4 | `root_procedure` applies D-04b to enrolled roots. The CREATE request root is bound to the enrolled root by the B2 agreements; integrating the request in intake is D-04c/WP4. `live_root_identity` accepts any claimed record for that use |

### 19.6 Findings

| ID | Finding | Disposition |
|---|---|---|
| F-B7A-01 | The D-04b call inside `root_procedure` cannot be exercised unprivileged. The procedure's positive path needs a root-owned W with a provisioned runner-owned root below it (O-B4-P4), so a mutant removing that call survives. The check itself is fully covered | Recorded. The wiring rests on review; positive procedure evidence stays WP4/WP7 under O-B4-P4 |

### 19.7 Invariants

- Canonical formats, the root-identity-v1 algorithm and domain, every other digest, the dependency budget (`Cargo.toml`, `Cargo.lock`, `vendor/` of both crates) and every unrelated validation rule are unchanged.
- Golden vectors `b2-*`, `fp-*`, `crs1-*`, `b1-profile.h` and `b1-compatibility.h` are unchanged; only FA-1 changes a vector, the one placeholder value.
- No authentication mechanism, execution authority, binary, privileged operation, VM change or new runtime capability. The B4 guard tests pass.
- Product, npm package and demo are unchanged. **Execute DISABLED.**

### 19.8 Readiness after B7A (development acceptance only)

| Item | Status |
|---|---|
| D-04a | **Development implementation done** (request and enrollment validation). Runtime integration in intake order belongs to WP4 |
| D-04b | **Development implementation done** (`live_root_identity`, procedure wiring). Positive procedure evidence over the real W is O-B4-P4 (WP4/WP7) |
| D-04c | **OPEN**: broker reconstruction from fixed data (OD-06 §4.3 item 3) in WP4; client Stage 4 reconstruction (§8.1 items 1–7) in WP6 |
| G5 | D-04a and D-04b development done; D-04c OPEN |
| G1, G2, G3, G4, G6, G7 | Unchanged (§18): G1 BLOCKED in parts; G6 OPEN (Option 5c, no waiver); G7 PENDING |
| All other deferred obligations (D-02 PARTIAL, D-03/D-05..D-13/D-15, OQ-1, OQ-2, RQ-1..RQ-7, L1–L7, I1–I5, K-1, R-3, Q1–Q7, O-B4-P1..P5, AC-OQ2-07, PQ-OQ2-1, D-10(b)) | OPEN, unchanged |

Full WP3 is INCOMPLETE. No runtime integration, qualification, authentication, execution activation or release approval is claimed.

### 19.9 Engineering-check crosswalk (B7A)

| AC | Evidence |
|---|---|
| AC-B7A-01 | The base above, verified on the remote before work |
| AC-B7A-02 | B7A-01 via `root_identity::verify` (B2 model); `request_root_identity_is_enforced` |
| AC-B7A-03 | B7A-02, same function and rule; `enrollment_root_identity_is_enforced` |
| AC-B7A-04 | B7A-03 against the B4 walk's dR (no-follow, no mount crossing, accepted `statx`); `live_root_identity_d04b` |
| AC-B7A-05 | Path, dev/ino and digest each refuse independently. Live values come only from an accepted `statx` (missing fields refuse at `Meta::accept`). No fallback |
| AC-B7A-06 | §19.7; precedence tests; mutant `req_check_first` killed |
| AC-B7A-07 | 5 portable and 1 Linux new tests pass on WSL and Debian |
| AC-B7A-08 | 122 and 34 existing tests pass; FA-1..FA-9 in §19.3 |
| AC-B7A-09 | §19.4, `--locked --offline` on both hosts |
| AC-B7A-10 | §19.7; guard tests; the Debian run as the unprivileged runner |
| AC-B7A-11 | §19.8 separates development acceptance from runtime integration and qualification |
| AC-B7A-12 | §19.8; Execute DISABLED |

### 19.10 Corrective C1 (OD-R1-STAGE5-WP3-B-NEXT-7A-C1): ARCH-B7A-01

| Item | Value |
|---|---|
| Finding | ARCH-B7A-01 (MINOR; AC-B7A-08): FA-6 moved the tampered-root assertion to `validate_request`, so the root-identity branch of the B2 `check_request_agreement` was no longer exercised directly |
| Corrective | Test and evidence only. `tests/binding.rs` `request_agreement` keeps the FA-6 `validate_request` assertion, and adds a direct assertion: a validly parsed `CreateRequest` whose `root.digest` is altered in memory is refused by `check_request_agreement` with `RootIdentity`/`ROOT_IDENTITY_MISMATCH`. The FA-6 row in §19.3 is updated |
| Verification | The portable `binding` suite and the full portable regression on WSL (rustc 1.93.1). A mutant removing `root_identity::verify` from `check_request_agreement` is detected by the restored assertion. No production code, Linux crate, fixture, vector, dependency or contract change, so the Linux and Debian results in §19.4 are reused |
| Unchanged | AC-B7A-01..12, FA-1..FA-5 and FA-7..FA-9, I-B7A-1..4, F-B7A-01 (development-scope limitation), O-B4-P4 and D-04c OPEN, and every deferred obligation |

## 20. B7-A post-merge lifecycle record (2026-11-28)

- PO authority: `OD-R1-STAGE5-WP3-B-NEXT-7A-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-7A-CLOSURE`.
- [PR #299](https://github.com/TarasovArtem/qa-ai-agent/pull/299), reviewed HEAD `a4861b728c4ffa2ad1e32407552fd6421a02a566`, reviewed TREE `3bcc6c84265b6ced776f652b0035af736a8a52e8`.
- Standard two-parent merge `f90a75034cf8845a3dbdadf199e85d4a009b1226`; parents `8bc5e513bcce4cba94afd1b84f9c5fc305de919a` and the reviewed HEAD. Merge tree equals reviewed tree.
- Architecture and Security APPROVED on the reviewed HEAD; ARCH-B7A-01 resolved in C1, FA-1..FA-9 and I-B7A-1..4 accepted. AC-B7A-01..12 accepted within the documented development scope.
- Supplied development evidence: portable 127/127, Linux 35/35 (one ignored), WSL and Debian build evidence. C1 WSL portable regression and targeted verification reported; unchanged Debian and Linux evidence reused. No full-procedure qualification claim.
- [Exact-head PR CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46181624536) 7/7 SUCCESS; [fresh automatic push-event CI on exact merge SHA](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46183193324) 7/7 SUCCESS. Merge topology and CI verified via GitHub; repository CI does not build the Rust crates.
- B7-A COMPLETE_ON_MAIN for the authorized development slice only. D-04a/b accepted within that scope; D-04c broker (WP4) and client (WP6) remain OPEN; D-04 and G5 PARTIAL.
- F-B7A-01 accepted by Architecture and Security for development scope only; full-procedure evidence under O-B4-P4 remains OPEN. No waiver or qualification acceptance.
- D-02 PARTIAL; G1–G4, G6 and G7 retain their dispositions, including G6 OPEN without waiver. All other deferred runtime and qualification obligations remain OPEN. Full WP3 INCOMPLETE; remaining B7 and WP4–WP9 NOT AUTHORIZED; Execute DISABLED.

## 21. Slice B7B: §5.2 artifact metadata observation (OD-R1-STAGE5-WP3-B-NEXT-7B)

| Item | Value |
|---|---|
| Authority | `OD-R1-STAGE5-WP3-B-NEXT-7B-IMPLEMENTATION` (APPROVED), under the final approved B7B design: C-1b (isolated Linux-side development observation type), C-2 (existing unambiguous requirements only; interpretation subject to review), C-3 (**DEFERRED** without waiver), C-4 (guard registration only), C-5 (metadata-only boundary) |
| Base | `main` ed0af57688b1d9a2f8242729cdd467d49eb31a05, tree e9dc6d96f193f32dfdad865fa14e0e72148fa54a |
| Inputs | OD-06 §5.2 table, §4.3 item 2, §8.2 ("Native/Node/broker ancestors root-owned/non-writable"); B4 `fsx` primitives; B5 `integrity` rules |
| Status | Development observation only. **G3 PARTIAL.** NA-3 OPEN. No runtime integration, qualification or execute change. **Execute DISABLED** |

### 21.1 Scope (B7B-01..06, final approved design)

| Item | Delivered |
|---|---|
| B7B-01 | Observes the §5.2 type, owner, group, exact permission bits, and ancestor ownership and permissions of the fixed-path components (`ARTIFACT_RULES` paths) |
| B7B-02 | `artifacts::observe_component_at` / `observe_fixed_artifacts` build B5 `ArtifactObservation` inputs. `check_development_observations` applies the **unchanged** B5 `check_artifacts`. An unobserved property stays `None`, so its row refuses |
| B7B-03 | Reuses the B4 `fsx` primitives (`meta_at` no-follow beneath the parent descriptor; `Meta::accept`) and one **additive** `fsx::open_abs_dir_with_ancestors`, the same no-symlink walk from `/` that also returns every directory's metadata. The portable crate source and tests are **not modified** |
| B7B-04 | C-1b: `DevelopmentArtifactObservation` is a Linux-side type whose fields can be read but not constructed outside the module. The B5 input keeps the portable crate's only provenance label (`Synthetic`); the label is never upgraded or presented as a trusted runtime fact. The result is the non-authoritative `SyntheticConsistency` |
| B7B-05 | Unprivileged tests on WSL and the WP2 VM as the runner (§21.4) |
| B7B-06 | This section |

### 21.2 Acceptance criteria (mandatory, as issued)

```text
AC-B7B-01: Exact baseline verified.
AC-B7B-02: Each implemented observation maps to an unambiguous OD-06 §5.2 row and property; every interpretation, including the protected-ancestor reading, is recorded separately for review.
AC-B7B-03: Artifact observations use the accepted B4 descriptor primitives (descriptor-anchored, no symlink, accepted statx) and the B5 artifact rules unchanged; the portable crate source and tests are not modified.
AC-B7B-04: A missing, unavailable or inconsistent observation, a symlink, a wrong type, owner, group or mode, or an undeterminable property yields refusal with no fallback.
AC-B7B-05: Observations are held in a Linux-side type distinct from trusted runtime facts and from authority; no observation or check result grants authentication status, integrity acceptance for execution, or execution authority.
AC-B7B-06: File capability (deferred), protected libraries (NA-3) and the invocation-rule location remain unobserved and cause the affected §5.2 rows to refuse; no requirement is narrowed.
AC-B7B-07: Only statx metadata of the §5.2 fixed locations and their ancestors is observed; no file content, protected broker state, directory listing or extended attribute is read, and no trusted-loading enforcement, binary, process spawn by the crate, new unsafe code, privilege, namespace, mount, systemd or D-Bus capability is added.
AC-B7B-08: Applicable synthetic and unprivileged observation tests pass on WSL and on the accepted WP2 VM as the runner account.
AC-B7B-09: The existing 127 portable and 35 Linux regression tests pass; the only guard-test change registers the new module and is documented.
AC-B7B-10: WSL and Debian Rust 1.85.1 builds pass with the approved offline dependency set; no dependency change.
AC-B7B-11: Evidence and readiness records distinguish development observation from runtime integration and qualification, and preserve the NA-3, PO-X1, RQ-1, G6, D-02 and D-04 dispositions.
AC-B7B-12: Product, npm package and demo unchanged; Execute DISABLED.
```

### 21.3 Normative mapping

| §5.2 text | Observed property | How |
|---|---|---|
| "root:root" (every row) | `uid`, `gid` | No-follow `statx` of the entry beneath its parent directory descriptor |
| Exact permissions (0755; 0700/0600; 0755/0644; 0700) | `mode` (`st_mode & 0o7777`, B5 I-B5-4) | Same |
| "regular/non-symlink" (broker, record); the directory rows | `kind` (a symlink is reported as `Symlink`, never followed) | Same |
| "protected ancestors" (broker, record) | `protected_ancestors` | Owner and permission bits of every directory from `/` to the parent, on the no-symlink walk (I-B7B-1) |
| "no … file capability" | `file_capability` | **Not observed (C-3 deferred)**; the broker row refuses |
| "protected … libraries" | `protected_libraries` | **Not observed (NA-3)**; the broker row refuses |
| "sudoers.d exact rule" | — | **No fixed location in OD-06**; unobserved (`NO_FIXED_LOCATION`); the row refuses |

The guard-test change (C-4) adds `artifacts.rs` to the pinned `src/` list in `tests/guard.rs`, and nothing else. The other guard tests (`unsafe` only in `sys`, `libc` only in `sys`, no forbidden identifiers, exact lock and vendor set) apply to the new module unchanged and pass.

### 21.4 Test evidence

| Run | Portable crate (unchanged) | Linux crate |
|---|---|---|
| WSL, rustc/cargo 1.93.1 | 127/127 (reused unchanged source; rerun in the VM run) | **42/42** (35 existing + 7 B7B), 1 ignored, 0 warnings |
| WP2 VM, Debian 13, rustc/cargo 1.85.1+dfsg1-1+deb13u1, as `qarunner`, instance `wp2-r1-b7b-1` | **127/127**, 0 warnings | **42/42**, 1 ignored, 0 warnings. RESULT PASS; snapshot unchanged; no network device; disk fully written |

New tests (`tests/artifacts.rs`):
- `observer_records_only_statx_metadata`: observed values equal `symlink_metadata`; capability and libraries `None`.
- `refusals_for_runner_owned_symlinked_mistyped_and_missing_components`: owner; symlink entry; directory instead of file; missing (`NOT_FOUND`); symlink in the ancestor walk (`SYMLINK`); non-canonical path.
- `root_owned_stand_ins_pass_or_refuse_by_the_unchanged_b5_rules`: `/etc/passwd`, `/root` and `/usr/bin` pass their rows; wrong exact mode refuses.
- `broker_row_refuses_while_file_capability_is_deferred`: a root:root 0755 regular stand-in, selected per host from candidates (on WSL `/usr/bin/env` is a symlink and is correctly skipped), refuses as `INTEGRITY_OBSERVATION_MISSING`. A synthetic capability answer still refuses, for NA-3.
- `protected_ancestor_reading`: synthetic metadata, plus a real chain through world-writable `/tmp`.
- `fixed_artifacts_are_observed_metadata_only_and_refused_when_absent`: the invocation rule has `NO_FIXED_LOCATION`, and the check refuses. On the VM, the state directory's own metadata is observed as root:root 0700 with protected ancestors; nothing inside it is read.
- `observer_source_is_metadata_only_and_non_authoritative`: a source scan for read, list, extended-attribute and authority identifiers.

Targeted mutants:

| Mutant | Killed by |
|---|---|
| Ancestor owner check removed | `protected_ancestor_reading`, `observer_records_only_statx_metadata` |
| Ancestor permission check removed | `protected_ancestor_reading` |
| Empty ancestor chain accepted | `protected_ancestor_reading` |
| Capability assumed absent | `broker_row_refuses_while_file_capability_is_deferred`, `observer_records_only_statx_metadata` |
| Symlink reported as regular | `refusals_for_runner_owned_symlinked_mistyped_and_missing_components` |
| Libraries assumed protected | `broker_row_refuses_while_file_capability_is_deferred`, `observer_records_only_statx_metadata` |

### 21.5 Interpretations for review

| ID | Interpretation |
|---|---|
| I-B7B-1 | "Protected ancestors" means every directory from `/` to the parent is owned by uid 0 and has no group or other write bit (OD-06 §8.2 "root-owned/non-writable"; the same reading as B4 M1 for W). The directory group is not constrained, and a sticky world-writable directory (for example `/tmp`) is not protected |
| I-B7B-2 | The entry is observed with a no-follow `statx` beneath its parent's descriptor, so a symlinked entry is reported as `Symlink` and never followed; a symlink in an ancestor makes the walk fail |
| I-B7B-3 | A failed or unavailable observation leaves the affected fields `None`. The unchanged B5 rule then refuses (`INTEGRITY_OBSERVATION_MISSING`) with no separate fallback. The fixed failure code is kept on the development type for diagnosis |
| I-B7B-4 | Under C-1b the portable B5 input carries the portable crate's only provenance label. The Linux-side type, not the label, marks development observations, and nothing treats the result as authority |
| I-B7B-5 | For the state location, only the directory entry's own `statx` metadata is observed (C-5, as F2 does); nothing inside it is opened, listed or read |

### 21.6 Findings

None confirmed. Design note: as C-1b intends, the B5 result type and input label remain the B5 names, and the development nature of the data is carried by `DevelopmentArtifactObservation` and this record.

### 21.7 Readiness after B7B (development observation only)

| Item | Status |
|---|---|
| G3 (live C1a integrity) | **PARTIAL.** Metadata observation of type, owner, group, mode and ancestors is done for the fixed-path components. OPEN: file capability (C-3, deferred, no waiver); protected libraries and lifetime-wide trusted loading (NA-3 L-1..L-5); invocation-rule location (contract gap); positive evidence on the real installed artifacts (broker D-13, configuration, record; WP4/WP7); C1a/R1a placement (WP4); protected-store files (WP4) |
| G1, G2, G4, G5, G6, G7 | Unchanged: G1 BLOCKED in parts (PO-X1, RQ-1 outstanding); G5 and D-04 PARTIAL (D-04c OPEN); G6 OPEN (Option 5c, no waiver); G7 PENDING |
| D-02 | PARTIAL, unchanged |
| All other deferred obligations | OPEN, unchanged |

Full WP3 is INCOMPLETE. No runtime integration, qualification, authentication, integrity acceptance for execution, execution activation or release approval is claimed.

### 21.8 Engineering-check crosswalk (B7B)

| AC | Evidence |
|---|---|
| AC-B7B-01 | The base above, verified on the remote before work |
| AC-B7B-02 | §21.3; interpretations in §21.5 |
| AC-B7B-03 | B4 `meta_at` and `Meta::accept`; additive `open_abs_dir_with_ancestors`; B5 rules called unchanged; portable source and tests untouched |
| AC-B7B-04 | Refusal tests (owner, type, symlink, missing, ancestor symlink, non-canonical, mode) |
| AC-B7B-05 | `DevelopmentArtifactObservation` (C-1b); non-authoritative result; source scan |
| AC-B7B-06 | `broker_row_refuses_while_file_capability_is_deferred`; invocation rule `NO_FIXED_LOCATION` |
| AC-B7B-07 | `observer_source_is_metadata_only_and_non_authoritative`; no `sys.rs` change; guard tests pass |
| AC-B7B-08 | 7 new tests on WSL and Debian |
| AC-B7B-09 | 127 and 35 existing tests pass; guard change registration only |
| AC-B7B-10 | §21.4; no dependency change |
| AC-B7B-11 | §21.7 |
| AC-B7B-12 | Only the six allowed files changed; Execute DISABLED |

## 22. B7-B post-merge lifecycle record (2026-11-29)

**Disposition:** COMPLETE_ON_MAIN / POST-MERGE CERTIFIED — authorized development observation scope only. PO authorities: `OD-R1-STAGE5-WP3-B-NEXT-7B-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-7B-CLOSURE`.

| Evidence | Verified identity / disposition |
|---|---|
| Implementation PR | [#301](https://github.com/TarasovArtem/qa-ai-agent/pull/301) |
| Reviewed HEAD | `3b547926300013d4094547cc57cc6035e26f889e` |
| Reviewed and merged TREE | `02472385f9cda3f29c38716df79461f1cf56c3f1` |
| Merge | `6750f4826636e8f6e350de42c5e3546c0dd57886`; STANDARD_TWO_PARENT; first parent `ed0af57688b1d9a2f8242729cdd467d49eb31a05`, second parent reviewed HEAD |
| Architecture / Security | ARCHITECTURE_APPROVED / SECURITY_APPROVED; B7B-01..06, AC-B7B-01..12 and I-B7B-1..5 accepted for the authorized development scope; no confirmed findings |
| Exact-head CI | [46189807842](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46189807842), 7/7 SUCCESS |
| Fresh automatic post-merge push CI | [46275030524](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46275030524), exact merge SHA, 7/7 SUCCESS |
| Native evidence | Portable 127/127, Linux 42/42 plus one ignored, reported mutation verification 6/6; reused as reviewed, not rerun. GitHub CI does not build/test the Rust crates. |

The metadata-only, non-authoritative development boundary remains unchanged. Section 21.7 and all earlier deferred obligations retain their dispositions. G3 PARTIAL; C-3 DEFERRED without waiver; NA-3 L-1..L-5, invocation-rule location, real installed-artifact evidence, C1a/R1a placement and protected-store integrity OPEN. G1 partly BLOCKED (PO-X1/RQ-1 outstanding); G2/G4 OPEN; D-02 and D-04/G5 PARTIAL; D-04c OPEN (WP4/WP6); G6 OPEN under Option 5c without waiver; G7 PENDING. D-10 PARTIAL; all outstanding evidence and qualification requirements remain open as recorded. No runtime authentication, execution-integrity acceptance, qualification, activation or release approval is claimed. Full WP3 INCOMPLETE; further implementation and WP4–WP9 NOT AUTHORIZED; Execute DISABLED; WIP = 1.

## 23. Slice B7C: artifact digest and §5.4 compatibility consistency (OD-R1-STAGE5-WP3-B-NEXT-7C)

| Item | Value |
|---|---|
| Authority | `OD-R1-STAGE5-WP3-B-NEXT-7C-DESIGN-FINAL` and `OD-R1-STAGE5-WP3-B-NEXT-7C-IMPLEMENTATION` (both APPROVED). F-B7C-PRE-01 (inputs missing at the first issue) was resolved by the PO supplying the approved requirements |
| Base | `main` bb53dd3c897b94ad8bba752da94f52a5cb77b8a7, tree 90b0d6fe089a40de426acc0c142aa46ab4b2577e |
| Design | Tests and evidence only. Reuse the existing B1/B5 interfaces and digest algorithms; no new production interface; portable production source, Linux crate, existing tests and golden vectors unchanged; synthetic fixtures only; no runtime integration or live artifact acquisition |
| Delta | `tests/b7c_compatibility.rs` (new, 9 tests, SHA-256 `5dbcf0d4c7050b93e6d56bc77aa1295027a53e0a5e1602a4bb37f6e02fcd1536`) and this section |
| Status | Development evidence only. **G4 OPEN.** No authentication, trusted runtime fact, qualification or execution authority. **Execute DISABLED** |

### 23.1 Scope (B7C-01..06, approved)

| Item | Approved scope | Delivered |
|---|---|---|
| B7C-01 | Requirement-to-evidence mapping of applicable OD-06 §5.4 requirements | §23.4 |
| B7C-02 | Digest consistency verification using predefined synthetic byte fixtures | Two fixed fixtures with digests computed outside the crate; published SHA-256 known answers; compatibility and profile digests recomputed from canonical bytes |
| B7C-03 | Verification of existing compatibility agreement interfaces | `check_enrollment_binding`, `check_request_agreement` (B1); `check_broker_self_digest`, `check_compatibility_integrity` (B5), all unchanged |
| B7C-04 | Verification of refusals for mismatching, malformed and missing mandatory data | §23.6 |
| B7C-05 | Unprivileged development tests and baseline regression verification | §23.6 |
| B7C-06 | Evidence record, acceptance crosswalk and G4 readiness update | This section; §23.9, §23.10 |

### 23.2 Acceptance criteria (as issued)

```text
AC-B7C-01: Exact baseline commit and tree are verified before work.
AC-B7C-02: Every delivered test and evidence claim maps to an applicable OD-06 requirement. No new normative interpretation is introduced.
AC-B7C-03: Existing B1/B5 interfaces, SHA-256 algorithms, digest domains, canonical formats and golden vectors remain unchanged.
AC-B7C-04: Synthetic consistency tests demonstrate refusal for applicable missing, malformed and mismatching required values without fallback.
AC-B7C-05: Tests use synthetic data and predefined fixtures only. No result establishes authentication, trusted runtime facts, qualification or execution authority.
AC-B7C-06: All outstanding live compatibility sources, grammars, comparisons and integration obligations remain OPEN. G4 is not declared complete.
AC-B7C-07: No production code, runtime integration, privileged operation, executable capability or live artifact acquisition is introduced.
AC-B7C-08: All new applicable B7C development tests pass on WSL and the accepted Debian WP2 VM as the unprivileged runner.
AC-B7C-09: Existing 127 portable and 42 Linux regression tests pass. The existing ignored Linux test retains its disposition.
AC-B7C-10: Both approved Rust toolchains remain supported. Dependency manifests, lockfiles and vendor trees are unchanged.
AC-B7C-11: Evidence §23 records requirements, test results, limitations, acceptance crosswalk and unchanged deferred obligations.
AC-B7C-12: Only the two authorized files change. Product, npm package and demo remain unchanged. Execute remains DISABLED.
```

### 23.3 STOP conditions (as issued) and outcome

```text
STOP-01: MAIN or TREE differs from the approved baseline.
STOP-02: A production source or existing test change is required.
STOP-03: A new public interface is required.
STOP-04: A digest algorithm, domain, schema or golden vector change is required.
STOP-05: A dependency or toolchain change is required.
STOP-06: Access to real protected artifacts, privilege or runtime integration is required.
STOP-07: A contradiction with the governing contract is identified.
STOP-08: Completion requires an unresolved PO-X1, RQ-1 or PO-X4b decision.
STOP-09: A regression failure or confirmed defect requires changes outside the authorized scope.
STOP-10: The development-only and non-authoritative boundary cannot be preserved.
```

None triggered. The base was verified on the remote before work (STOP-01). The approved scope needed no production, existing-test, interface, digest, dependency, privilege or runtime change (STOP-02..06). Nothing contradicting OD-06 was found (STOP-07). One underspecified point is recorded as OPEN in §23.7 L-1 and was not resolved by B7C. The delivered scope needs no PO-X1, RQ-1 or PO-X4b decision; the live comparisons that do need them remain OPEN (STOP-08). There were no regression failures or confirmed defects (STOP-09), and every result is the non-authoritative `SyntheticConsistency` or a fixed-code refusal (STOP-10).

### 23.4 Requirement-to-evidence mapping (OD-06 §5.4)

| §5.4 requirement (contract text) | Existing interface | B7C evidence (`tests/b7c_compatibility.rs`) | Status |
|---|---|---|---|
| "One authoritative closed record … no list and no fallback entry" | `validate_compatibility_record`, `parse_compatibility_record` (B1) | `missing_and_malformed_mandatory_record_data_refuse` (each key missing; a list of records; concatenated records; duplicate key; truncated bytes) | Data rule evidenced. The fixed-path read is OPEN (live) |
| Table: schemaVersion 1; product exactly {name, version}; contractVersion literal; brokerSha256 H; profileDigest H | Same (B1) | Same test (missing keys, null, uppercase or unprefixed digests); B1 `closed_record_schema` reused | Data rule evidenced |
| "compatibilityDigest = H with domain "qa-ai-agent:execution-compatibility:v1:" over this record (§11.1 encoding)"; §11.1 "H = SHA-256 of ASCII domain prefix + canonical bytes" | `digest::h_domain`, `h_value`, `h_bytes` | `compatibility_and_profile_digests_are_domain_prefixed_sha256_of_canonical_bytes`: SHA-256 of prefix ‖ E(record) equals the golden B1 value; other or missing domains differ. `h_bytes_is_unchanged_sha256_on_published_known_answers`: FIPS 180-2 known answers | Evidenced, golden vectors unchanged |
| profileDigest: "H of enrollment qualification (§5.2/§11.1 domain)" | `validate_qualification` (B1) | Same test: SHA-256 of the profile prefix ‖ E(qualification) equals the golden B1 value | Evidenced |
| Broker validation: "canonical record bytes match enrollment compatibilityDigest" | `check_enrollment_binding` (B1) | `record_binding_is_checked_before_the_broker_digest_with_no_fallback`; `missing_and_malformed_mandatory_record_data_refuse` (enrollment side) | Data agreement evidenced. C7 placement OPEN |
| "record contractVersion equals the compiled literal" | Record schema literal (B1) | B1 `closed_record_schema` (reused); no change | Data rule evidenced |
| "brokerSha256 equals the digest the broker computes over its own fixed installed artifact (descriptor-opened, no-follow, §5.2 owner checks)" | `check_broker_self_digest`, `check_compatibility_integrity` (B5) | `broker_digest_agreement_on_synthetic_artifact_bytes`, `record_binding_is_checked_before_the_broker_digest_with_no_fallback`, `consistency_results_carry_no_data_or_authority` | **Comparison only, over synthetic fixtures.** The self-read of the installed artifact and the derivation over its bytes (L-1) are OPEN |
| "profileDigest equals the digest recomputed over the current enrollment qualification" | `check_enrollment_binding` (B1) | `node_sha256_is_bound_only_through_the_profile_digest` (a nodeSha256 change makes the record stale; a fresh record agrees) | Data agreement evidenced |
| "live host builds equal qualification" | None | None | **OPEN** (§23.5) |
| "Then request contractVersion and subject.product.{name,version} must equal the record exactly" | `check_request_agreement` (B1), closed request schema | `request_carries_only_the_two_compared_values` | Data agreement evidenced |
| "Never trusted from the request: broker digest, profile, qualification state, pair selection or any "compatible" assertion; request carries only the two compared values" | Closed request schema | Same test: `brokerSha256`, `profileDigest`, `compatibilityDigest` and `compatible` keys are refused | Evidenced for the request schema |
| Authority and persistence (operator copy at install/upgrade/requalification); release approval of records; placement at C7 and never on RECONCILE; client advisory check | None in this crate | None | **OPEN** (WP4/WP6, release approval) |

§11.1 and the §5.4 text are the only sources. Every row repeats existing B1/B5 behaviour; B7C adds no interpretation.

### 23.5 Compatibility field dispositions (as approved)

| Field | Disposition | B7C evidence |
|---|---|---|
| nodeSha256 | Synthetic consistency evidence only | Fixture digest accepted by the qualification grammar; bound through profileDigest; missing or malformed values refused |
| brokerSha256 | Existing B5 agreement evidence only | `check_broker_self_digest` / `check_compatibility_integrity` over fixture digests |
| osBuild / kernelBuild | OPEN pending accepted grammars | None |
| sudoBuild / nodeVersion | BLOCKED pending source decisions | None |
| systemdBuild | WP5 | None |
| brokerBuild | WP8/WP4 | None |
| All mandatory live comparisons | Outstanding | None |

### 23.6 Test evidence

| Run | Portable crate | Linux crate (unchanged) |
|---|---|---|
| WSL, rustc/cargo 1.93.1 | **136/136** (127 existing + 9 B7C), 0 warnings | **42/42**, 1 ignored, 0 warnings |
| WP2 VM, Debian 13, kernel 6.12.118, rustc/cargo 1.85.1+dfsg1-1+deb13u1, as `qarunner` (uid 1001), instance `wp2-r1-b7c-2`, final candidate bytes | **136/136**, 0 warnings, debug and release builds `--locked --offline` | **42/42**, 1 ignored, 0 warnings. RESULT PASS; snapshot unchanged; no network device (`lo` only) |

The ignored test is `real_browser_tree_walk_measurement` (`tests/walk.rs`), a B4 development measurement. Its disposition is unchanged, and PQ-OQ2-1 stays OPEN. An earlier VM run, `wp2-r1-b7c-1`, on the same tests before a doc-comment-only edit had identical results.

New tests:
- `h_bytes_is_unchanged_sha256_on_published_known_answers`: the FIPS 180-2 SHA-256 examples (empty, "abc", the 448-bit message) in the existing `sha256:` lowercase H format.
- `synthetic_artifact_fixtures_have_independently_computed_digests`: the two predefined fixtures equal digests computed outside the crate (`sha256sum`): broker fixture `sha256:fb6a6715…214f54`, Node fixture `sha256:0b439524…e1cac7`. One-bit, truncated, extended, empty and cross-fixture variants differ.
- `compatibility_and_profile_digests_are_domain_prefixed_sha256_of_canonical_bytes`: §5.4 and §11.1 over the unchanged B1 golden vectors.
- `broker_digest_agreement_on_synthetic_artifact_bytes`:
  - A coherent synthetic set passes.
  - Mismatching artifact bytes refuse as `INTEGRITY_BROKER_DIGEST`.
  - Ten malformed observed values refuse as `INTEGRITY_BROKER_DIGEST_FORMAT`: empty, unprefixed, uppercase, wrong algorithm label, short, long, trailing newline and leading space.
- `record_binding_is_checked_before_the_broker_digest_with_no_fallback`:
  - The enrollment binding refuses first (`COMPATIBILITY_DIGEST_MISMATCH`), even when the broker digest agrees.
  - A record replaced after enrollment refuses.
  - There is no second record or default.
- `node_sha256_is_bound_only_through_the_profile_digest`: stale and fresh records; missing nodeSha256 (`SCHEMA_KEY_SET`) and malformed values (Enrollment `SCHEMA_GRAMMAR`/`SCHEMA_TYPE`).
- `missing_and_malformed_mandatory_record_data_refuse`:
  - Each mandatory record key is refused when missing (`SCHEMA_KEY_SET`).
  - Malformed digests (`SCHEMA_GRAMMAR`) and null values (`SCHEMA_TYPE`) are refused.
  - Lists of records are refused.
  - Malformed bytes are refused as Json errors.
  - A missing or malformed enrollment `compatibilityDigest` is refused.
- `request_carries_only_the_two_compared_values`: product version mismatch; contract literal; refusal of broker digest, profile, compatibility digest and "compatible" keys in the request.
- `consistency_results_carry_no_data_or_authority`: `SyntheticConsistency` is zero-sized; refusals carry only a fixed kind and code.

Targeted mutants (operator-local copy, original source restored; each run `--no-fail-fast`):

| Mutant | Killed by |
|---|---|
| M1 broker digest mismatch accepted | `broker_digest_agreement…`, `record_binding…`, `consistency_results…` |
| M2 observed digest format unchecked | `broker_digest_agreement…` |
| M3 broker digest checked before the binding | `record_binding…` |
| M4 enrollment binding skipped | `record_binding…` |
| M5 profileDigest comparison removed | `node_sha256_is_bound…` |
| M6 uppercase hex accepted as H | `broker_digest_agreement…` |
| M7 record digest under the profile domain | `compatibility_and_profile_digests…` |
| M8 `h_bytes` with an extra prefix byte | six tests, including the known-answer test |
| M9 record digest omitting brokerSha256 | `compatibility_and_profile_digests…`, `record_binding…` |

9/9 killed. No mutant survived.

### 23.7 Limitations

- **L-1 (OPEN, not resolved by B7C).** §5.4 defines brokerSha256 as "H of the installed broker artifact bytes", and §11.1 defines H with an ASCII domain prefix. Neither names a domain for raw artifact bytes. The fixture digests are H-format test values from the existing `h_bytes` primitive, and the agreement checks compare H strings only. B7C adopts no derivation for the live broker or Node digest; that stays with the live self-digest work (G3/G4, WP4/WP8).
- The fixtures are synthetic stand-ins and are not executables. No installed broker, Node, record or enrollment was read, and no live host build was observed or compared.
- The B1 golden `brokerSha256` (`sha256:5…5`) remains a placeholder and is not an artifact digest.
- No C7 placement, RECONCILE behaviour, client advisory check, operator installation or release approval is exercised.

### 23.8 Findings

None confirmed. L-1 is recorded OPEN as an underspecification for the live work, not as a defect in the delivered scope.

### 23.9 Readiness after B7C (development evidence only)

| Item | Status |
|---|---|
| G4 (live compatibility) | **OPEN.** Synthetic data agreements are evidenced: record schema and digest, enrollment binding, profile staleness, broker digest comparison, request agreement and request exclusion. OPEN: live sources and the derivation over artifact bytes (L-1); osBuild/kernelBuild grammars; sudoBuild/nodeVersion sources (BLOCKED); systemdBuild (WP5); brokerBuild (WP8/WP4); all mandatory live comparisons; C7 placement and integration (WP4); client check (WP6); release approval of records |
| G1 | PARTIALLY BLOCKED (PO-X1, RQ-1 outstanding) |
| G2 | OPEN |
| G3 | PARTIAL (§21.7) |
| G5 | PARTIAL; D-04c OPEN |
| G6 | OPEN, no waiver |
| G7 | PENDING |
| D-02 / D-04 / D-10 | PARTIAL |
| PO-X4b | Mandatory live comparisons preserved; unresolved sources and grammars OPEN |
| All other deferred obligations | Unchanged |

Full WP3 is INCOMPLETE and WP4–WP9 are NOT AUTHORIZED. No runtime integration, authentication, trusted runtime fact, qualification, execution activation or release approval is claimed. Execute is DISABLED.

### 23.10 Acceptance crosswalk (B7C)

| AC | Evidence |
|---|---|
| AC-B7C-01 | The base above, verified on the remote (`git ls-remote`) before the branch was created |
| AC-B7C-02 | §23.4 (every test maps to §5.4 or §11.1 text); no interpretation adopted (L-1 left OPEN) |
| AC-B7C-03 | No `src/`, vector, manifest or existing test change; golden B1 values reproduced; M7–M9 show the tests detect digest drift |
| AC-B7C-04 | §23.6 refusal tests; binding-first order without fallback (M3, M4) |
| AC-B7C-05 | Synthetic fixtures and B1 vectors only; `SyntheticConsistency` is zero-sized |
| AC-B7C-06 | §23.5, §23.9: G4 OPEN |
| AC-B7C-07 | Test file only; no `src/` change; no file read beyond test vectors compiled in; no process, privilege or network |
| AC-B7C-08 | 9 new tests on WSL and on the WP2 VM as `qarunner` |
| AC-B7C-09 | Portable 127 existing + 9; Linux 42, 1 ignored (unchanged disposition) |
| AC-B7C-10 | 1.93.1 (WSL) and 1.85.1 (Debian) `--locked --offline`; `Cargo.toml`, `Cargo.lock` and `vendor/` unchanged |
| AC-B7C-11 | This section |
| AC-B7C-12 | Only the two allowed files changed; Execute DISABLED |

## 24. B7-C post-merge lifecycle record (2026-11-30)

**Disposition:** COMPLETE_ON_MAIN / POST-MERGE CERTIFIED — development evidence only. PO authorities: `OD-R1-STAGE5-WP3-B-NEXT-7C-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-7C-CLOSURE`.

| Evidence | Verified identity / disposition |
|---|---|
| Implementation PR | [#303](https://github.com/TarasovArtem/qa-ai-agent/pull/303) |
| Reviewed HEAD | `adf485bc6ab21d01561d24f2a02dc9b9b63b44de` |
| Reviewed and merged TREE | `60d048bd45b998e49da6d4963fe21a2709045674` |
| Merge | `99ddc05d40186b03f5f44bef6942ebaef440e9fe`; STANDARD_TWO_PARENT; first parent `bb53dd3c897b94ad8bba752da94f52a5cb77b8a7`, second parent reviewed HEAD |
| Independent review | LIGHT_DELTA_APPROVED; AC-B7C-01..12 satisfied for development evidence only; no confirmed findings |
| Exact-head CI | [46378473218](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46378473218), 7/7 SUCCESS |
| Fresh automatic post-merge push CI | [46382915935](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46382915935), exact merge SHA, 7/7 SUCCESS |
| Native evidence | Portable 136/136, Linux 42/42 plus one ignored, reported mutation verification 9/9; reused as reviewed, not rerun. GitHub CI does not build/test Rust crates. |

Section 23.7 limitations and §23.9 readiness dispositions remain binding. B7C L-1 and G4 OPEN without waiver: live digest derivation, sources, grammars, mandatory comparisons, integration and release approval remain outstanding with their recorded owners. G1 partially BLOCKED; G2 OPEN; G3 PARTIAL; G5 PARTIAL; G6 OPEN without waiver; G7 PENDING. D-02, D-04 and D-10 PARTIAL; D-04c OPEN. All other deferred obligations remain unchanged. No production change, runtime authentication, execution-integrity acceptance, qualification, activation or release approval is claimed. Full WP3 INCOMPLETE; WP4–WP9 NOT AUTHORIZED; Execute DISABLED; WIP = 1.

## 25. WP3 normative alignment readiness record (2026-11-30)

PO authorities: `OD-R1-STAGE5-WP3-FINAL-DISPOSITIONS-ACCEPTANCE`, `OD-R1-STAGE5-WP3-NORMATIVE-ALIGNMENT`, `OD-R1-STAGE5-WP3-NORMATIVE-ALIGNMENT-CLOSURE`. [PR #305](https://github.com/TarasovArtem/qa-ai-agent/pull/305) merged at `cd8f9bc1928cab14f1d49e7cf13b594c368dbe76`, TREE `375a128af22d27b2976095ffba7de2df5bb4ad76`; both independent normative delta reviews approved, [fresh automatic push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46390767052) exact merge SHA 7/7 SUCCESS. See [normative lifecycle record](../../docs/controlled-v1-execution-amendment-r1-v1.md#25-wp3-normative-alignment-post-merge-lifecycle-record-2026-11-30). Earlier readiness records are historical where their sequencing status conflicts with enacted amendment §24; accepted B1–B7C evidence remains development-only and is not reopened.

| Item | Current disposition |
|---|---|
| NC-1 / NC-2 | Enacted: verification sequencing and integration ownership per amendment §24.1; requirements retained |
| NC-3 | Enacted: D-10(a) accepted for WP3 development fuzz evidence only; D-10(b), L1 and Q2 OPEN; D-10 PARTIAL |
| NC-4 | Enacted: G6 carried under Option 5c, OPEN without waiver; disposition and evidence required before WP7 acceptance |
| NC-5 | Enacted: historical PD-2/3/6 design approval synchronized; runtime obligations unchanged |
| NC-10 | Enacted: E1–E8 authoritative under amendment §24.3 |
| NC-6..9 | OPEN, unchanged |
| G1 / G2 / G3 / G4 | G1 partly BLOCKED; G2/G4 OPEN; G3 PARTIAL |
| G5 / G6 / G7 | G5 PARTIAL; G6 OPEN without waiver; G7 NOT READY |
| E1–E8 | E1/E2/E6 NOT MET; E3/E7 PARTIAL; E4 REQUIRED, not asserted met; E5 SATISFIED FOR DEVELOPMENT ONLY; E8 NOT AUTHORIZED |

All other dispositions, including PO-X1/RQ-1, C-3, NA-2/3/4, B7C L-1, D-04c, runtime and qualification requirements, remain unchanged. Full WP3 INCOMPLETE; WP4 entry NOT MET; further implementation and WP4–WP9 NOT AUTHORIZED; Execute DISABLED; WIP = 1. No waiver or qualification claim.

## 26. D9-1 normative readiness record (2026-11-30)

PO authority: `OD-R1-STAGE5-WP3-D9-1-NORMATIVE-AMENDMENT-CLOSURE`. [PR #307](https://github.com/TarasovArtem/qa-ai-agent/pull/307), merge `5a782f54760f79f5f1345b2543051364412c8661`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46504647878) 7/7 SUCCESS. See [normative lifecycle record](../../docs/controlled-v1-execution-amendment-r1-v1.md#27-d9-1-post-merge-lifecycle-record-2026-11-30).

| Item | Current disposition |
|---|---|
| D9-1 / B7C L-1 | Normative derivation RESOLVED by enacted amendment §26, closed field list only; live acquisition and verification OPEN |
| NC-9 | PARTIAL; D9-2..4 OPEN |
| G4 | OPEN; live sources, grammars, mandatory comparisons, C7 integration, client check and release approval remain outstanding |
| NC-6..8 / other gates | Unchanged; G7 NOT READY |

Earlier B7C derivation status is historical to this extent only. Accepted development evidence and all runtime/security/qualification obligations remain unchanged; no waiver. WP3 INCOMPLETE; WP4 entry NOT MET; WP4–WP9 NOT AUTHORIZED; Execute DISABLED; WIP = 1.
