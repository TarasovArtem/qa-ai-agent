# QA AI Agent — Canonical Roadmap

This is the canonical, versioned source of truth for this project's current
status, active execution gate, and forward sequence. **[README.md](README.md)**
carries a concise current-status summary and full engineering history for each
completed track; this document carries the current execution sequence, the
conformance remediation program, and the durable record of the phase-order
decision described below. When the two disagree, this file is authoritative
for *sequence and current gate*; README.md remains authoritative for
*detailed technical evidence* of what each completed track actually proved.

## 1. Authority and scope

- **ROADMAP.md** (this file) — canonical current execution sequence, active
  gate, conformance remediation program, and the owner phase-order decision
  record.
- **[README.md](README.md)** — project purpose, capabilities, maturity
  evidence, and the detailed roadmap-by-roadmap engineering history behind
  every completed track.
- **[SECURITY.md](SECURITY.md)** — data-governance and authority/trust model
  for the #1-23 reactive-triage/generative pipelines.
- **[PROVIDERS.md](PROVIDERS.md)** — RTI-7 Requirements Source Provider
  authoring contract and carried debt.
- **[PUBLISHING.md](PUBLISHING.md)** — RTI-8 Test Design Destination
  authoring contract and carried debt.

## 2. Status vocabulary

| Term | Meaning |
|---|---|
| `COMPLETE_ON_MAIN` | Implemented, independently reviewed, merged to `main`, post-merge certified. |
| `PROVEN` | An architectural/technical claim independently, adversarially verified with evidence (not merely implemented). |
| `PASS WITH DEFERRED DEBT` | An audit gate passed with zero BLOCKER/HIGH/unresolved-MEDIUM findings, while explicitly carrying visible, classified LOW/INFO debt forward rather than silently closing it. |
| `NOT_STARTED` | No implementation work has begun. |
| `DEFERRED` | Explicitly scoped out for now, not cancelled; carried forward to a named future gate. |
| `READY` | Technically unblocked, but intentionally not yet begun by governance sequencing. |

## 3. Certified current baseline

**Current repository source baseline — TPR G1 PD-1 only (`OD-TPR-G1-PD1-PR274-MERGE`, PO-authorized; verified 2026-11-14):**

```text
  main / PR #274 merge: f8050c3dca41fa5f39ed1e2398e52f61bc5f6670
  TREE:                370cf219d14121df78ece40a3756923d1b761f8a
  previous main:       460d25cc864ad41577727c00aa60009e3fcb4b24
  reviewed PR HEAD:    821f6a2216c57cc5e528bfdccafa56fbca05cf18
  merge topology:      STANDARD_TWO_PARENT (previous main, reviewed PR HEAD)
  technical review:    Codex exact-HEAD APPROVED, 0 confirmed findings;
                       16/16 focused PD-1 tests PASS on exact HEAD
                       (scoped technical review; NOT formal Security certification)
  exact-HEAD PR CI:    Cypress E2E Tests #43598683655 — SUCCESS 7/7
                       Supply-Chain Audit #43598683609 — SUCCESS
                       Dependency Review #43598683619 — SUCCESS
                       9/9 required checks SUCCESS
  fresh merge push CI: Cypress E2E Tests #43599799032 — SUCCESS 7/7,
                       push event, attempt 1, exact merge SHA
                       Supply-Chain Audit #43599799045 — SUCCESS 1/1,
                       push event, attempt 1, exact merge SHA
  candidate product:   qa-ai-agent@2.0.1 (NOT published / NOT released)
  scope result:        TPR G1 PD-1 Gemini output-token control
                       COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
  non-claims:          token usage validation is retrospective, not a hard
                       monetary cap or verified live-provider enforcement;
                       G1 remains PARTIAL; no new external G2 PASS;
                       TPR Issue #199 OPEN / NO-GO / NOT RELEASED;
                       qa-agent execute DISABLED; WIP = 1 (TPR only)
```

[PD-1 source PR #274](https://github.com/TarasovArtem/qa-ai-agent/pull/274) and exact-merge [Cypress CI #43599799032](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/43599799032) / [Supply-Chain Audit #43599799045](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/43599799045) certify **only the PD-1 source corrective**, not G1 operational qualification, G2/G3/G4/G5 acceptance, security-finding closure, external demo re-pin, credential rotation, or any release. Existing TPR G2 R1 source-fidelity certification remains valid as historical scope evidence; the candidate product version is now 2.0.1. No live Gemini invocation or operational execution is authorized by this documentary sync.

**Prior certified repository source baseline — TPR G2 R1 scope only (historical product version 2.0.0; OD-TPR-PR270-CANONICAL-SYNC-2026-11-13):**

```text
  main / PR #270 merge: b2c5df0b6a8107a23713b9e1e541d7afca0f942b
  TREE:                fefa39e83886e061007f81df436544790c33947b
  previous main:       a9dda7c182a02abc59362985a7632645fe5a01b1
  reviewed PR HEAD:    a155c409f89e66717db29059a92ffe6550e32eb6
  merge topology:      STANDARD_TWO_PARENT (previous main, reviewed PR HEAD)
  independent review:  Codex / GPT-6 Architecture APPROVED + Security APPROVED
                       (scoped source + exact-head base-sync delta)
  exact-HEAD PR CI:    43407414159 / 43407414138 / 43407414255, 9/9 SUCCESS
  fresh merge push CI: Cypress E2E Tests #43409961637 — SUCCESS 7/7 jobs
                       Supply-Chain Audit #43409961354 — SUCCESS
  candidate product:   qa-ai-agent@2.0.0 (NOT published / NOT released)
  scope result:        TPR G2 R1 verbatim fidelity source remediation
                       COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
  non-claims:          frozen TPR 1.0.2 G2 remains FAILED / CONSUMED;
                       no fresh G2 PASS; TPR NO-GO / NOT RELEASED
```

The following older TPR 1.0.2 and repository baselines are **historical certification anchors**, not the current HEAD or an approval of a new external G2 attempt.

```text
TPR product baseline main (pre-ROADMAP-SYNC-TPR-1; verified 2026-11-04):
  main: efeac7a96a5f79b4f7cd01a38baa1ff5ffff0417
  TREE: da2188f0d629d3c76cb37bbd1b1ba2dd82fc8b7b
  product: qa-ai-agent@1.0.2
  PR #267: MERGED / STANDARD_TWO_PARENT (OD-265-B1 scope only)
  reviewed HEAD: 1f7f7443650fcdf0d9e7353d90eefe1be2f5c23d
  merge parents: cdb5cc68d4409bb179106f3b15bc82dd831bbae0, 1f7f7443650fcdf0d9e7353d90eefe1be2f5c23d
  fresh automatic push-event CI on exact merge SHA:
    Cypress E2E Tests #41071697724 — SUCCESS 7/7 jobs (unit tests 6667/6667)
    Supply-Chain Audit #41071697622 — SUCCESS 1/1 job
  review: PO-approved NON-INDEPENDENT ADVISORY exception; no independent
    Architecture/Security approval claimed
  TPR Issue #199 OPEN / NOT RELEASED; dependency Issue #265 OPEN

Historical certified repository main / FT0 ROADMAP-only closure:
  main: fd11db77df0c2fa3e71ffd6c5225a8e345d053c9
  PR #260 MERGED / POST-MERGE CERTIFIED
  reviewed HEAD: 78536948b3b9e00e73eed3bffb26a7af4a213b8f
  STANDARD_TWO_PARENT parents: 742ba32baa64a7fccf5f0af642c89cfdf10295e1, 78536948b3b9e00e73eed3bffb26a7af4a213b8f
  automatic push CI 39957638452 / attempt 1 / success / 7/7 jobs

Historical certified FT0 SEC-C1 implementation:
  main: 742ba32baa64a7fccf5f0af642c89cfdf10295e1
  TREE: a5231b3d432b9568908c8cc4c8dd194c806ecd54
  implementation PR #259; COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
  independently reviewed HEAD: 8f4af624e47293e147daad319dd2c01dbd087b1f (reviewed TREE = merge TREE)
  STANDARD_TWO_PARENT; fresh push CI 39930474587 / completed / success / 7/7 jobs

Historical certified baseline (OD-06 execution design; separate Controlled-v1 contract):
  main: 22ceb0682f9b56c2fbefdbad35273b7c21225d89
  TREE: 4d7daaa2fbdcb29466f780683d85c1761965c101
  design PR #254; COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
  reviewed HEAD: d6fb535639b004e661c2b5aa2576476a12d9baa7 (reviewed TREE = merge TREE)
  STANDARD_TWO_PARENT; fresh push CI 38592925997 / completed / success / 7/7 jobs

Historical certification anchor (Stage 4B activation; Controlled-v1 implementation baseline):
  main: 2c666e1261df747eb8ca4ce8d33870c8d47404f4
  TREE: 9ec9967b9ac4ba71154544afb5a3f586c86cd354
  implementation PR #249; COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
  reviewed HEAD: 5a0b0ccc9d58b4a0ac3e2e54ef3e78b1bc46a226
  STANDARD_TWO_PARENT; fresh push CI 38397805024 / completed / success

Historical certification anchor (Stage 4A implementation):
  main: c3fd4434d4ab55b3f9f5169df23cc2f9424fb700
  TREE: 6b56c7796c0475422186f0ff1fdf95d4499f58bf
  implementation PR #247; COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
  reviewed HEAD: bf340941d09b25a89090d82f8de04d6a34a99874
  STANDARD_TWO_PARENT; fresh push CI 38369860791 / 38369861016 / SUCCESS

Historical certification anchor (Stage 4 design):
  main: f8036ad95e9e8acd655d01950060550d71595d81
  TREE: 78d8bfda920b3de6489b777149668709b2ec464d
  design PR #245; STANDARD_TWO_PARENT; post-merge #650 / 38165314497 / push / SUCCESS

Historical certification anchor (Stage 3 implementation):
  main: 45ed5b87d7a8de56e80f4bd53e8cd50f9d94c6ee
  TREE: 34d0fa47765d12602ee6a285d197480d087de1ed

Historical certification anchor
(TSB-F04 + TSB-F07 + XI-01 + XI-02 remediation merge):
  main: 8aa7c5191e662942f1d73539c740904d385c646d
  TREE: 7b6ca33d4afb85899dfcf2d545a007799f247729

Historical certification anchor (TSB-F06 + ADV-01 remediation merge):
  main: 30bca0183f1ffe75f87db9694f5e91a914ed4d73
  TREE: 57f9dd0c4d2b6e051271a92ff44642a1cfb2a2cd

Historical certification anchor (TSB-F05 remediation merge):
  main: 78356eee700df81517f36ba454a9794cf7170a83
  TREE: 7836c4a4373dc60e57e08d292490c6f59b51fba5

Historical certification anchor (TSB-F01/F03 remediation merge):
  main: 7d9b7f1ee0c263d1c0397b77723d173eb759c665
  TREE: cbe1a8db3a1d3a75800fbd29340fa0592f834ef6

Historical certification anchor (Type & Schema Boundary Audit merge):
  main: 7a4e4b9a7d9bab82d4258eee488075b70ba8aa75
  TREE: 9a01c6399b982e88c27c01a4994ca54992de74db

Historical certification anchor (AISEC-7 merge):
  main: 94c4057b6c9f07bf2cb49d92e92a523fa60c5e8d
  TREE: 0334fffb1b7fbdaa9c361548c2fbea43aa807bda

Historical RTI certification anchor (not the current repository HEAD):
  main: ca9bfa051206ea4e2f96741f276c660dcc6444ac
```

`22ceb0682f9b56c2fbefdbad35273b7c21225d89` is the OD-06 execution-design merge
(PR #254), post-merge certified on its exact SHA (see [OD-06 certification
record](#od-06-execution-design-certification-record) in §8); it is
documentation-only and changes no runtime behavior. Stage 4B
`2c666e1261df747eb8ca4ce8d33870c8d47404f4` is a historical Controlled-v1
implementation certification anchor. At the time of the FT0 sync, the certified repository `main` was the FT0 canonical closure
merge `fd11db77df0c2fa3e71ffd6c5225a8e345d053c9` (PR #260); it is a historical anchor superseded as the recorded baseline. The FT0 implementation merge
`742ba32baa64a7fccf5f0af642c89cfdf10295e1` (PR #259) and all earlier
certified anchors remain historically valid.
`8aa7c5191e662942f1d73539c740904d385c646d` is the `TSB-F04` + `TSB-F07` +
`XI-01` + `XI-02` remediation merge (PR #238), post-merge certified on its exact
SHA (see [TSB-F04 + TSB-F07 + XI-01 + XI-02 remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence) in §8);
it is a historical certified implementation baseline and the baseline the
triage-boundary canonical closure sync was authored against, not a claim about
any later `main` HEAD. `30bca0183f1ffe75f87db9694f5e91a914ed4d73` is the
`TSB-F06` + `ADV-01` remediation merge (PR #235), post-merge certified on its
exact SHA (see [TSB-F06 + ADV-01 remediation closure
evidence](#tsb-f06--adv-01-remediation-closure-evidence) in §8); it remains a
historically valid certification anchor and is no longer the latest certified
baseline. `78356eee700df81517f36ba454a9794cf7170a83` is the `TSB-F05` remediation
merge (PR #233), post-merge certified on its exact SHA (see [TSB-F05
remediation closure evidence](#tsb-f05-remediation-closure-evidence) in §8); it
remains a historically valid certification anchor and is no longer the latest
certified baseline. `7d9b7f1ee0c263d1c0397b77723d173eb759c665` is the `TSB-F01`/`TSB-F03`
remediation merge (PR #230), post-merge certified on its exact SHA (see
[TSB-F01 + TSB-F03 remediation closure
evidence](#tsb-f01--tsb-f03-remediation-closure-evidence) in §8); it remains a
historically valid certification anchor and is no longer the latest certified
baseline. `7a4e4b9a7d9bab82d4258eee488075b70ba8aa75` is the Type & Schema Boundary
Audit implementation merge (PR #227), post-merge certified on its exact SHA (see
[Type & Schema Boundary Audit closure
evidence](#type--schema-boundary-audit-closure-evidence) in §8); it remains a
historically valid certification anchor and is no longer the latest certified
baseline. `94c4057b6c9f07bf2cb49d92e92a523fa60c5e8d` is the
`AISEC-7` implementation merge, post-merge certified on its exact SHA (see
[AISEC-7 closure evidence](#aisec-7-closure-evidence) in §8); it remains a
historically valid certification anchor and is no longer the latest certified
baseline. `ca9bfa051206ea4e2f96741f276c660dcc6444ac` is preserved as
the historical commit the RTI Integrated Audit's targeted re-verification
(`RTIA-B01`/`RTIA-I01` closure) certified. See [§15](#15-final-target-state)
and README's own RTI section for the full RTI evidence chain.

### Current PO-approved delivery priority — Controlled Agent R1 (TPR suspended)

**PO authority:** `OD-R1-ACCELERATION-1`, `OD-R1-RC-RECOVERY-1` and `OD-GOV-R1-CANON`, all APPROVED 2026-11-24. This is a documentation sync made against `main` `96ebc4f6e741885dc3491b176fb23e7f82b9f32e` / TREE `f2396954d87e0ce7739c6abfc64aff4787a4b5d9`. It supersedes the [historical TPR-first delivery priority](#historical-delivery-priority--technical-preview-before-controlled-r1-superseded-2026-11-24) below as the **current** order. The historical order and every earlier note are preserved unchanged as evidence.

```text
Technical Preview Release (TPR):          SUSPENDED / NOT RELEASED
                                          (Issue #199 OPEN; G1 PARTIAL / NOT QUALIFIED)
QA AI Agent v1.0 Controlled Agent (R1):   PRIMARY PRIORITY / NOT RELEASE READY / NOT APPROVED
Release Contract v2:                      MERGED / POST-MERGE CERTIFIED (PR #319)
Built-in controlled execution (RC-08):    DEFERRED FROM FIRST R1
Controlled-v1 Stage 5 — execute:          IMPLEMENTATION NOT AUTHORIZED
qa-agent execute:                         DISABLED
WIP:                                      1
```

1. **TPR is suspended, not released, not closed and not accepted.**
   - Issue [#199](https://github.com/TarasovArtem/qa-ai-agent/issues/199) remains OPEN.
   - The existing `qa-agent-demo` and all TPR evidence, including sealed operator-local evidence, are preserved unchanged.
   - TPR G1 remains PARTIAL / NOT QUALIFIED. B3 remains OPEN. The TPIPE and adversarial HTTP-parser residuals remain NOT ACCEPTED. No G2..G5 acceptance is claimed.
   - The operator-run GW-1 live-design attempts of 2026-11-24 (three attempts, each FAILED / CONSUMED, with provider-side unavailability recorded for attempts 2 and 3) produced no TPR PASS. Their evidence is operator-local and is not part of this repository.
   - Resuming TPR needs a separate PO decision.
2. **R1 is the primary delivery priority.** [Release Contract v2](docs/controlled-v1-release-contract-v2.md) and the [release-model amendment](docs/controlled-v1-release-model-owner-decision-v1.md#r1-scope-amendment--execution-by-the-consumer) govern the first release. Human approval and approved-byte application remain in scope. The consumer or its CI runs generated E2E tests in the isolated pilot. RC-08 is deferred. RC-08-D requires evidence that built-in execution is disabled. Applicable security and governance prerequisites and the AISEC-6 / SADR-11 dossier remain required. See the [post-merge lifecycle record](docs/controlled-v1-release-contract-v2.md#5-post-merge-lifecycle-record-2026-12-03). Release Contract v1.0 is retained as historical evidence.
   - **R1-B6 — MERGED / POST-MERGE CERTIFIED.** Triage is disabled in the supported CLI and its four root exports were removed. The repository CI retains its internal triage job. See the [R1-B6 product surface](docs/controlled-v1-productization-contract-v1.md#r1-b6-delta-triage-not-enabled-in-this-release).
   - **R1-B6 closure evidence.** PO authorized recording the closure on 2026-12-07. [PR #321](https://github.com/TarasovArtem/qa-ai-agent/pull/321) merged as `493233b92bfb29c4aeee8e3ecd58bf513174c20b` with ordered parents `e14100ea712ad2f9c0f5a7cf8f2411b3c4f65adf` and reviewed HEAD `a0856752aeb1457ccdf6766da44c2b0eb70d2a8a`. The reviewed and merged TREE is `c6ab568d5556869e0e76e0e61e6ed1ff677c96da`. Exact-HEAD [PR CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/47773828322) and exact-merge [automatic push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/47774585519) each passed 7/7 jobs.
   - **R1 qualification.** The PO approved `qa-ai-agent@3.0.0` for the first Controlled Agent R1 on 2026-12-07. Publication requires separate PO approval after qualification. The pilot and applicable release checks, including independent RC-08-D verification, require evidence on the exact release candidate. Execute remains disabled. R1 remains NOT RELEASE READY / NOT APPROVED.
3. **Compatible TPR / R1 qualification is consolidated.**
   - Checks common to the TPR acceptance checklist and the R1 release conditions are run **once**, on the exact R1 release-candidate identity, rather than in two separate chains: installation, requirements, design / plan / generate, review / approval / apply, reporting, repeatability, negative scenarios and security screening.
   - Consolidation removes no requirement. It does not reduce the three consecutive successful runs or the two negative scenarios.
   - Evidence from earlier candidates, including TPR `2.0.1`, stays historical and is not R1 qualification.
   - External E2E execution by the consumer or its CI is part of the RC-06 and GC-1 pilot evidence under v2. RC-08 remains deferred and Stage 5 built-in execution qualification remains outstanding.
4. **Mandatory security and governance gates are preserved:**
   - independent review;
   - exact-head CI;
   - standard two-parent merge;
   - fresh exact-merge post-merge certification;
   - the separate PO release grant;
   - the applicable finding dispositions;
   - fail-closed controls.

   No risk is accepted, no finding is waived or closed, and no security requirement is removed.
5. **Stage 5 implementation is NOT AUTHORIZED.** `qa-agent execute` remains DISABLED. WP1 design amendment is MERGED / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP1-MERGE` (PR #278); see [WP1 lifecycle evidence](docs/controlled-v1-execution-amendment-r1-v1.md#13-wp1-post-merge-lifecycle-record-2026-11-26). WP2 development-environment preparation ACCEPTED under `OD-R1-STAGE5-WP2-ACCEPTANCE-1` and `OD-R1-STAGE5-WP2-CLOSURE`; B-1 CLOSED; Security spot-check APPROVED. See [WP2 acceptance evidence](docs/controlled-v1-execution-amendment-r1-v1.md#15-wp2-development-readiness-record-2026-11-27). D-14 Debian compilation/test evidence accepted; L5, L6, K-1 and Q1–Q7 remain OPEN. Q1–Q7, I5 and RQ-7 remain open; RQ-7 must be disposed before affected Q4 qualification acceptance. No runtime qualification or release approval is claimed.

   **WP3-A portable components:** MERGED / POST-MERGE CERTIFIED (PR #280; merge `608463d2eb1d07e38e429f4b8b3e56895fbf9678`; automatic push CI #784, 7/7 SUCCESS). Under `OD-R1-STAGE5-WSL-FIRST-1`, portable development preceded WP2 completion. See [WP3-A evidence](native/qa-agent-controller-v1/WP3A-EVIDENCE.md#10-post-merge-lifecycle-record-2026-11-27). Stage 5 runtime implementation and activation remain unauthorized; WP3 as a whole is not complete. WP3-B limited development-readiness mission ACCEPTED (NO_CHANGES_REQUIRED; `OD-R1-STAGE5-WP3-B-ACCEPTANCE-1`). See [WP3-B acceptance record](docs/controlled-v1-execution-amendment-r1-v1.md#16-wp3-b-limited-readiness-acceptance-2026-11-27). WP3-B-NEXT-1 (B1 portable enrollment/compatibility data models) MERGED / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP3-B-NEXT-1-MERGE` and PO-approved closure; [PR #284](https://github.com/TarasovArtem/qa-ai-agent/pull/284), merge `2df4dfdeaa745a6c7b0b1696ca4278d36d4969eb`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46026550328) 7/7 SUCCESS. Architecture and Security APPROVED; see [B1 lifecycle record](native/qa-agent-controller-v1/WP3B-EVIDENCE.md#11-post-merge-lifecycle-record-2026-11-27). WP3-B-NEXT-2 (B2 portable execution binding and root identity) MERGED / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP3-B-NEXT-2-MERGE` and PO-approved closure; [PR #286](https://github.com/TarasovArtem/qa-ai-agent/pull/286), merge `f88a63aeed01a095b8f72806c82d6ac45596292f`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46036908786) 7/7 SUCCESS. Architecture and Security APPROVED; see [B2 lifecycle record](native/qa-agent-controller-v1/WP3B-EVIDENCE.md#13-b2-post-merge-lifecycle-record-2026-11-27). D-04 runtime remains OPEN. WP3-B-NEXT-3 (B3 parser robustness evidence) MERGED / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP3-B-NEXT-3-MERGE` and PO-approved closure; [PR #288](https://github.com/TarasovArtem/qa-ai-agent/pull/288), merge `7d726b6b0c8d7d709a121f2ac2588e835de5aa8a`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46046420379) 7/7 SUCCESS. Architecture and Security APPROVED; see [B3 lifecycle record](native/qa-agent-controller-v1/WP3B-EVIDENCE.md#15-b3-post-merge-lifecycle-record-2026-11-27). D-10 PARTIAL; L1 OPEN. OQ-2 normative amendment MERGED / POST-MERGE CERTIFIED and PO closure approved ([PR #290](https://github.com/TarasovArtem/qa-ai-agent/pull/290), merge `21b6cf1af453163fa6ea2aafcea3baaf84a0ef68`, [automatic push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46137785534) 7/7 SUCCESS); see [OQ-2 lifecycle record](docs/controlled-v1-execution-amendment-r1-v1.md#21-oq-2-normative-amendment-lifecycle-record-2026-11-28). OQ-2 portable implementation MERGED / POST-MERGE CERTIFIED and PO closure approved ([PR #292](https://github.com/TarasovArtem/qa-ai-agent/pull/292), merge `81abe56d76b6f8c9f200ec8b4b57790ef993ab5f`, [automatic push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46144747686) 7/7 SUCCESS); see [portable lifecycle record](docs/controlled-v1-execution-amendment-r1-v1.md#22-oq-2-portable-implementation-lifecycle-record-2026-11-28). WP3-B-NEXT-4 (B4 Linux development slice) COMPLETE_ON_MAIN / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP3-B-NEXT-4-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-4-CLOSURE`; [PR #294](https://github.com/TarasovArtem/qa-ai-agent/pull/294), merge `c488d9082285faf953160a36d3037d5f8d4af6b7`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46161199883) 7/7 SUCCESS. Architecture and Security APPROVED for development scope; see [B4 lifecycle record](native/qa-agent-controller-v1-linux/B4-EVIDENCE.md#10-b4-post-merge-lifecycle-record-2026-11-28). WP3-B-NEXT-5 (B5 data-only policy consistency) COMPLETE_ON_MAIN / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP3-B-NEXT-5-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-5-CLOSURE`; [PR #296](https://github.com/TarasovArtem/qa-ai-agent/pull/296), merge `e2ff9713c5f0a7e40fea71c9144eafcc491e7886`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46166291772) 7/7 SUCCESS. Architecture and Security APPROVED for data-only development scope; see [B5 lifecycle record](native/qa-agent-controller-v1/WP3B-EVIDENCE.md#17-b5-post-merge-lifecycle-record-2026-11-28). D-02 PARTIAL; runtime authentication and qualification remain OPEN. WP3-B-NEXT-6 (B6 readiness reconciliation) assessment accepted and partial design dispositions recorded under `OD-R1-STAGE5-WP3-B-NEXT-6-CLOSURE-DELIVERY`; see [B6 readiness record](native/qa-agent-controller-v1/WP3B-EVIDENCE.md#18-b6-consolidated-readiness-record-2026-11-28). D-10(a) RESOLVED (black-box development method accepted); D-10 overall PARTIAL, D-10(b), L1 and Q2 OPEN. G1–G7 remain outstanding; WP4 entry NOT MET. WP3-B-NEXT-7A (B7-A root identity consistency) COMPLETE_ON_MAIN / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP3-B-NEXT-7A-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-7A-CLOSURE`; [PR #299](https://github.com/TarasovArtem/qa-ai-agent/pull/299), merge `f90a75034cf8845a3dbdadf199e85d4a009b1226`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46183193324) 7/7 SUCCESS. Architecture and Security APPROVED for development scope; see [B7-A lifecycle record](native/qa-agent-controller-v1/WP3B-EVIDENCE.md#20-b7-a-post-merge-lifecycle-record-2026-11-28). D-04a/b accepted for development; D-04c OPEN, D-04 and G5 PARTIAL; F-B7A-01 development-scope limitation and O-B4-P4 OPEN. WP3-B-NEXT-7B (B7-B artifact metadata development observation) COMPLETE_ON_MAIN / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP3-B-NEXT-7B-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-7B-CLOSURE`; [PR #301](https://github.com/TarasovArtem/qa-ai-agent/pull/301), merge `6750f4826636e8f6e350de42c5e3546c0dd57886`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46275030524) 7/7 SUCCESS. Architecture and Security APPROVED for development scope; see [B7-B lifecycle record](native/qa-agent-controller-v1/WP3B-EVIDENCE.md#22-b7-b-post-merge-lifecycle-record-2026-11-29). G3 PARTIAL; C-3 deferred without waiver, NA-3 and all runtime/qualification obligations OPEN. WP3-B-NEXT-7C (B7-C artifact digest and compatibility consistency) COMPLETE_ON_MAIN / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP3-B-NEXT-7C-MERGE` and `OD-R1-STAGE5-WP3-B-NEXT-7C-CLOSURE`; [PR #303](https://github.com/TarasovArtem/qa-ai-agent/pull/303), merge `99ddc05d40186b03f5f44bef6942ebaef440e9fe`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46382915935) 7/7 SUCCESS. LIGHT_DELTA_APPROVED for development evidence only; see [B7-C lifecycle record](native/qa-agent-controller-v1/WP3B-EVIDENCE.md#24-b7-c-post-merge-lifecycle-record-2026-11-30). G4 OPEN without waiver; live comparisons and integration outstanding. B7C L-1 normative derivation resolved by enacted §26; runtime evidence OPEN. WP3 normative alignment COMPLETE_ON_MAIN / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP3-NORMATIVE-ALIGNMENT-MERGE` and `OD-R1-STAGE5-WP3-NORMATIVE-ALIGNMENT-CLOSURE`; [PR #305](https://github.com/TarasovArtem/qa-ai-agent/pull/305), merge `cd8f9bc1928cab14f1d49e7cf13b594c368dbe76`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46390767052) 7/7 SUCCESS. Architecture and Security delta APPROVED; [normative lifecycle record](docs/controlled-v1-execution-amendment-r1-v1.md#25-wp3-normative-alignment-post-merge-lifecycle-record-2026-11-30) and [readiness reconciliation](native/qa-agent-controller-v1/WP3B-EVIDENCE.md#25-wp3-normative-alignment-readiness-record-2026-11-30). NC-1..5 and NC-10 enacted; NC-6..8 OPEN; NC-9 PARTIAL. D9-1 normative amendment MERGED / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP3-D9-1-NORMATIVE-AMENDMENT-MERGE` and PO-approved closure; [PR #307](https://github.com/TarasovArtem/qa-ai-agent/pull/307), merge `5a782f54760f79f5f1345b2543051364412c8661`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46504647878) 7/7 SUCCESS. See [D9-1 lifecycle record](docs/controlled-v1-execution-amendment-r1-v1.md#27-d9-1-post-merge-lifecycle-record-2026-11-30) and [readiness record](native/qa-agent-controller-v1/WP3B-EVIDENCE.md#26-d9-1-normative-readiness-record-2026-11-30). D9-2 normative amendment MERGED / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP3-D9-2-NORMATIVE-AMENDMENT-MERGE` and PO-approved closure; [PR #309](https://github.com/TarasovArtem/qa-ai-agent/pull/309), merge `780a73d01faf0076877033e6077cac7f33a97c36`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46600294446) 7/7 SUCCESS. See [D9-2 lifecycle record](docs/controlled-v1-execution-amendment-r1-v1.md#29-d9-2-post-merge-lifecycle-record-2026-12-01). D9-2 / RF-6 normative ambiguity resolved; D9-3 governance amendment MERGED / POST-MERGE CERTIFIED under `OD-R1-STAGE5-WP3-D9-3-NORMATIVE-AMENDMENT-MERGE` and PO-approved governance closure; [PR #311](https://github.com/TarasovArtem/qa-ai-agent/pull/311), merge `1be1e965102b1c7d30d0561d905fc330d8bbafac`, [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46650454430) 7/7 SUCCESS. See [D9-3 governance lifecycle record](docs/controlled-v1-execution-amendment-r1-v1.md#31-d9-3-governance-amendment-post-merge-lifecycle-record-2026-12-01). D9-3 technical amendment §32 MERGED / POST-MERGE CERTIFIED with PO-approved lifecycle synchronization. See [§33 lifecycle record](docs/controlled-v1-execution-amendment-r1-v1.md#33-d9-3-technical-amendment-post-merge-lifecycle-record-2026-12-02). [PR #313](https://github.com/TarasovArtem/qa-ai-agent/pull/313), merge `ecfaa2eb81ae6825049851bb566a6ed667b8fb0a`, [automatic push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46689691608) 7/7 SUCCESS. D9-3 technical specification and trust model §34 MERGED / POST-MERGE CERTIFIED with PO-approved lifecycle synchronization. AC-D93-01 and AC-D93-05 satisfied at the specification and design-acceptance level. See [§35 lifecycle record](docs/controlled-v1-execution-amendment-r1-v1.md#35-d9-3-technical-specification-post-merge-lifecycle-record-2026-12-02), [PR #315](https://github.com/TarasovArtem/qa-ai-agent/pull/315), and [automatic push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46854717537) 7/7 SUCCESS. D9-3 implementation and WP7/A3.3 qualification remain OPEN. D9-4 admission design rule §36 MERGED / POST-MERGE CERTIFIED. See [§37 lifecycle record](docs/controlled-v1-execution-amendment-r1-v1.md#37-d9-4-design-rule-post-merge-lifecycle-record-2026-12-02), [PR #317](https://github.com/TarasovArtem/qa-ai-agent/pull/317) and [automatic exact-merge push CI](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/46922115609) 7/7 SUCCESS. D9-4 technical specification, implementation and WP7 qualification remain OPEN; D8-7 and D7-4 OPEN; NC-9 PARTIAL; G7 NOT READY; E1–E8 entry NOT MET. Remaining B7 scope NOT AUTHORIZED. OQ-2 overall OPEN; AC-OQ2-07 and PQ-OQ2-1 remain outstanding. Full WP3 remains INCOMPLETE; further WP3-B implementation and WP4–WP9 remain NOT AUTHORIZED. All deferred obligations remain OPEN.

This sync grants no implementation, provider call, release, tag, publication, Issue closure or merge authority.

### Historical delivery priority — Technical Preview before Controlled R1 (superseded 2026-11-24)

> **Superseded as the current order on 2026-11-24** by the [current R1 priority](#current-po-approved-delivery-priority--controlled-agent-r1-tpr-suspended) above. The text below is preserved verbatim as historical evidence. Its present-tense statements describe the state before 2026-11-24.

> **Current TPR G1 PD-1 update (2026-11-14):** Gemini output-token
> control in product `2.0.1` is **COMPLETE_ON_MAIN / POST-MERGE
> CERTIFIED for the PD-1 source corrective only**, via
> [PR #274](https://github.com/TarasovArtem/qa-ai-agent/pull/274),
> exact merge `f8050c3dca41fa5f39ed1e2398e52f61bc5f6670`, and
> fresh automatic exact-merge `push` CI
> [#43599799032](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/43599799032)
> (Cypress 7/7 PASS) and
> [#43599799045](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/43599799045)
> (Supply-Chain 1/1 PASS). The preceding G2 R1 source-fidelity
> `2.0.0` certification remains valid **historical** scope evidence;
> it is not the current product baseline. **G1 operational qualification
> remains PARTIAL; TPR Issue #199 OPEN / NO-GO / NOT RELEASED;
> `qa-agent execute` DISABLED; WIP = 1.** This sync does not authorize
> demo repin, provider calls, operational G1/G2, security-finding
> waiver/closure, TPR acceptance or release. The older G2 R1 and
> 2026-11-05 NO-GO notes below remain historical evidence.

This delivery overlay supersedes the older Stage-5-before-demo order in §7/§8/§15
**for the bounded Technical Preview only** (OD-R1-RECOVERY-1, PO decision
2026-10-28; [TPR Issue #199](https://github.com/TarasovArtem/qa-ai-agent/issues/199);
PO-approved TPR Execution Lock, 2026-11-04).

> **Current TPR scope-specific update (OD-TPR-PR270-CANONICAL-SYNC-2026-11-13):** G2 finding **R1
> (verbatim source requirement / acceptance-criteria fidelity)** is
> **SOURCE-REMEDIATED / COMPLETE_ON_MAIN / POST-MERGE CERTIFIED** by
> [PR #270](https://github.com/TarasovArtem/qa-ai-agent/pull/270) on exact
> merge `b2c5df0b6a8107a23713b9e1e541d7afca0f942b`. Deterministic
> canonical projection and candidate version `2.0.0` are on `main`; see
> the exact evidence above. This supersedes **only** the Nov 5 statement
> that the R1 **source corrective** was unresolved; it does **not** rewrite
> the original `1.0.2` failed/consumed G2 run or prove the external Design
> Gate passed. The original NO-GO block immediately below is preserved as
> historical Nov 5 evidence. **G1 unqualified PASS, G2 R2 ownership STOP,
> B5 runner mismatch, G3/G4/G5 acceptance and approvals, R3 scope
> limitation and credential rotation remain unsatisfied/unverified as
> recorded. S-01/E1 runtime sandbox remains UNQUALIFIED** (qualification
> run #43395796362 STOP on `/opt`; untrusted execution never started).
> TPR Issue #199 remains **OPEN / NO-GO / NOT RELEASED**. WIP=1.
> `qa-agent execute` remains DISABLED. No TPR re-pin to `2.0.0`, provider
> execution, risk waiver, sandbox qualification, release, or Stage 5
> authority is granted by this documentary update.

> **TPR 96-hour Execution Lock early NO-GO (PO approved 2026-11-05):**
> The original 2026-11-08 11:04 CET checkpoint ended in an early
> **NO-GO / BLOCKED** disposition under `OD-TPR-DEADLINE-REBASELINE-1`.
> G1 unqualified technical PASS was not established; the single bounded G2
> attempt was **FAILED / CONSUMED** (Design Gate STOP; Plan/Generate not run).
> G3/G4/G5 remain **NOT AUTHORIZED / NOT COMPLETED** and TPR is **NOT RELEASED**.
> The original G2 STOP was preserved and the failure evidence was sealed with
> explicitly **UNVERIFIED** provider-side usage metrics. G2 finding R1
> (verbatim acceptance-criteria fidelity) and G2 finding R2 (gate user-namespace
> ownership), plus the B5 Chromium runner mismatch, remain unresolved.
> R3 evidence-seal scope limitation is retained; credential rotation/revocation
> remains **PENDING**. `PD-R1-1` / `PD-R2-1` are design directions only,
> not implementation grants. WIP = 1. Stage 5 remains `READY / NOT AUTHORIZED`;
> `qa-agent execute` remains **DISABLED**.
> This note is documentary status only; it does not alter the engineering
> lifecycle, authorize recovery or supersede the required TPR acceptance gates.
> See [PO-approved NO-GO evidence record](docs/tpr-execution-lock-no-go-2026-11-05.md)
> and [Issue #199](https://github.com/TarasovArtem/qa-ai-agent/issues/199).

1. **Technical Preview Release (TPR) first** — one external, disposable
   `qa-agent-demo` consumer on exact product 1.0.2: requirements/test design
   → automation planning/generation → human review/conditional approval and apply
   → human-triggered Playwright Chromium run in a separately assessed isolated
   runner → evidence. The full acceptance remains unproven; TPR is NOT RELEASED.
2. **QA AI Agent v1.0 Controlled Agent Release (R1) next** — retain all existing
   RC-01..RC-12, Controlled-v1 productization and applicable security/review
   gates, including the separate Stage 5 execution lifecycle
   (`READY / NOT AUTHORIZED`; `qa-agent execute` remains disabled).
3. **Full Autonomy after R1** — MEM/RAG/LEARN and the subsequent Full Project
   Strict Audit, retaining their existing internal order and statuses.

TPR is a **separate, narrower preview**, not an early certification of R1 or
Stage 5. Provider use, human approval/apply, generated-code execution, and
publication each retain their own applicable security and PO authorization
gates. WIP = 1: TPR is the sole active engineering stream. This sync changes
delivery precedence and current identity only; no engineering stage status,
security contract, historical certification or release authority changes.

## 4. Completed major tracks

| Track | Status | Evidence |
|---|---|---|
| Core #1-#23 (reactive triage + generative test design/automation pipelines) | `COMPLETE_ON_MAIN` | See README's roadmap-by-roadmap history. |
| Core Stabilization / Targomo Independence / Full Project Independence | `COMPLETE_ON_MAIN`, `PROVEN` | See README's "Full Project Independence — Terminal Audit and Final Re-Audit". |
| `ID-1` — Package Boundary / Public Programmatic API | `COMPLETE_ON_MAIN` | PR #129. |
| `ID-2` — External-Repository Installation Proof | `COMPLETE_ON_MAIN`, `PROVEN` | PR #130. |
| `ACQ-UPG` — Reproducible versioned acquisition + upgrade transition | `PROVEN` | `proof/acq-v1`/`proof/acq-v2`, independently re-reviewed under full auth isolation. |
| `RTI-1` .. `RTI-8` — Requirements & Test-Design Integration | `COMPLETE_ON_MAIN` | See [§5](#5-rti-closure). |
| `RTI Integrated Audit` | `PASS WITH DEFERRED DEBT` | See [§5](#5-rti-closure). |
| `OD-RATE-1 FT0` — SEC-C1 parent IPC disconnect safety | `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED` | Implementation [PR #259](https://github.com/TarasovArtem/qa-ai-agent/pull/259); [certification record](#od-rate-1-ft0-sec-c1-certified-security-slice). Separate governor design and FT1 are not completed by this slice. |

`ID-3` formal release planning remains **planning-complete**. Controlled-v1
productization stages 1–3 are **COMPLETE_ON_MAIN**; Stage 4 design is
**APPROVED / MERGED / POST-MERGE CERTIFIED**; Stage 4A implementation is
**COMPLETE_ON_MAIN / POST-MERGE CERTIFIED**, Stage 4B is
**COMPLETE_ON_MAIN / POST-MERGE CERTIFIED**, OD-06 (execution design) is
**COMPLETE_ON_MAIN / POST-MERGE CERTIFIED**, and Stage 5 is
**READY / NOT AUTHORIZED** (execute disabled) — see [§12](#12-productization). Architectural
independence and formal release maturity are deliberately different axes and
are never conflated in this project's own documentation.

## 5. RTI closure

```text
RTI-1: COMPLETE_ON_MAIN
RTI-2: COMPLETE_ON_MAIN
RTI-3: COMPLETE_ON_MAIN
RTI-4: COMPLETE_ON_MAIN
RTI-5: COMPLETE_ON_MAIN
RTI-6: COMPLETE_ON_MAIN
RTI-7: COMPLETE_ON_MAIN
RTI-8: COMPLETE_ON_MAIN

RTI Integrated Audit: PASS WITH DEFERRED DEBT
  RTIA-B01 (BLOCKER — publishTestDesigns() double-read of request.testDesigns
            allowed a validated collection to diverge from the published one):
            CLOSED (fix + regression tests + independent review + merge +
            targeted re-verification, all on `main`)
  RTIA-I01 (INFO — a carried-debt row inaccurately described an already-hardened
            code path as still open): CLOSED (documentation corrected)

RTI Release Readiness: NOT READY (architectural/audit correctness is proven;
  formal package release maturity - npm publication, version policy, CLI
  surface - is separate, unstarted `ID-3` work; see §12)
```

Full technical evidence for RTI-1 through RTI-8 (contracts, cross-vendor
proof, package surface) lives in README's own "Roadmap RTI" section and in
[PROVIDERS.md](PROVIDERS.md)/[PUBLISHING.md](PUBLISHING.md). This file does
not duplicate that evidence — only the closure state and what it unblocks.

## 6. Conformance remediation program

A conformance analysis (dated 2026-09-16) reviewed this repository's actual
state against its previously pinned roadmap and found the pinned roadmap had
drifted materially behind real progress, was missing several tracks, and
contained an unresolved phase-ordering inconsistency requiring an explicit
owner decision (see [§7](#7-owner-phase-order-decision)). That analysis
proposed a three-wave remediation grouping:

```text
Original analysis — Wave 1:  C-1, C-2, C-4, A-4, B-3, B-5, B-2
Original analysis — Wave 2:  C-3, A-2, A-1, B-4, B-6, B-1
Original analysis — Wave 3:  A-3, D-1, D-2, D-3
```

This original grouping is preserved here as historical record. **The project
subsequently adopted a revised remediation sequence** (below) — this
adaptation is a project decision made *after* the analysis, not something
the analysis itself prescribed. In particular, `C-3` (originally grouped in
Wave 2) is addressed early, as part of `CRW1-A`, specifically *because*
closing `C-3` requires exactly the owner decision this file now records —
see [§7](#7-owner-phase-order-decision) for why, and for the explicit
distinction between what the analysis found and what the project decided.

### Adopted program

```text
Conformance Remediation Wave 1 (CRW1)
  CRW1-A — Roadmap & Documentation Truth Sync           [C-1, C-2, C-3, C-4, A-4]
  CRW1-B — Node 22 Enforcement                          [B-5]
  CRW1-C — PR / Issue / Governance Metadata             [B-2]
  CRW1-D — Supply-Chain Monitoring                      [B-3]

Conformance Remediation Wave 2 (CRW2)
  A-2 — Strict evaluation/regression blocking semantics
  B-1 — Versioned branch inventory
  B-4 — Fail-closed test-infrastructure verification/corrective
  B-6 — Versioned governance/process knowledge

Architecture Conformance Gate
  A-1 — Decide the exact public/installable product surface for #22/#23
  A-3 — Define the relationship between RequirementModel/TestCaseModel
        (the #22/#23 generative pipeline's own models) and
        RequirementArtifact/TestDesignArtifact (RTI's deterministic artifacts)
  D-2 — Resolve or explicitly document the test-design.js / test-design/
        namespace collision

Future domain-expansion prerequisites (not gates in the current critical path)
  D-1 — Evaluation architecture scalability (close before evaluation expansion
        requires it)
  D-3 — Controlled SUT (close before API/PERF phases that require controlled
        negative/load testing)
```

The adopted program above is executed against per-finding closure evidence —
**not necessarily one slice at a time**; see "Parallel execution model"
immediately below for the current authorized execution mode. Each slice's
own [closure evidence](#crw1-a-closure-evidence) block in
[§8](#8-current-critical-path) is this file's authoritative record of what
has actually closed. As of the current canonical state, `CRW1-A`, `CRW1-B`,
and `CRW1-C` are `COMPLETE_ON_MAIN`: `C-1`, `C-2`, `C-4`, and `A-4` are
`CLOSED_ON_MAIN`; `C-3` is `RECORDED_ON_MAIN` per its existing owner-decision
disposition (see [§7](#7-owner-phase-order-decision)); `B-5` (closed by
`CRW1-B`) and `B-2` (closed by `CRW1-C`) are `CLOSED_ON_MAIN`. `B-3`
(`CRW1-D`) is now also `CLOSED_ON_MAIN` — the first of the five
parallel-authorized findings to close (see [closure
evidence](#crw1-d-closure-evidence) in §8). `A-2` (`CRW2-A2`) is now also
`CLOSED_ON_MAIN` — the second of the five to close (see [closure
evidence](#crw2-a2-closure-evidence) in §8). `B-1` (`CRW2-B1`) is now also
`CLOSED_ON_MAIN` — the third of the five to close (see [closure
evidence](#crw2-b1-closure-evidence) in §8). `B-4` (`CRW2-B4`) is now also
`CLOSED_ON_MAIN` — the fourth of the five to close (see [closure
evidence](#crw2-b4-closure-evidence) in §8). `B-6` (`CRW2-B6`) is now also
`CLOSED_ON_MAIN` — the fifth and final of the five parallel-authorized
findings to close (see [closure evidence](#crw2-b6-closure-evidence) in
§8). All five original parallel-authorized findings are now
`CLOSED_ON_MAIN`, and `CONFORMANCE-INTEGRATION-CHECK` passed (see
[integration evidence](#conformance-integration-check-evidence) in
§8) — which made the Architecture Conformance Gate `READY` (eligibility,
not activation). Gate **execution** has since **started and completed**:
the Architecture Conformance Gate is now **`COMPLETE_ON_MAIN`** (see
"Gate-level status" in [§8](#8-current-critical-path)). Its first owned
finding, `A-3`, is `CLOSED_ON_MAIN` (`ACG-A3`, PR #171 — see [closure
evidence](#acg-a3-closure-evidence) in §8), and its second, `A-1`, is now
also `CLOSED_ON_MAIN` (`ACG-A1`, PR #173 — see [closure
evidence](#acg-a1-closure-evidence) in §8), and its third, `D-2`, is now
also `CLOSED_ON_MAIN` (`ACG-D2`, PR #175 — see [closure
evidence](#acg-d2-closure-evidence) in §8); with all three Gate-owned
findings closed, an independent Gate-level closure certification approved
Gate closure, and the Architecture Conformance Gate is now
`COMPLETE_ON_MAIN` (see [Gate closure
evidence](#architecture-conformance-gate-closure-evidence) in §8). `D-1`
and `D-3` remain explicitly **DEFERRED**. This
paragraph is updated as each finding's own closure evidence lands — it is
not itself a slice-status line subject to the ACTIVE-lifecycle exemption
defined in [§8](#8-current-critical-path).

### Parallel execution model

```text
Execution mode:             PARALLEL AUTHORIZED (owner decision — see §7's
                             "Parallelized Conformance Execution")
Architecture Gate barrier:  waited for all five findings CLOSED_ON_MAIN
                             AND a passing CONFORMANCE-INTEGRATION-CHECK —
                             both held, making the Gate READY; Gate
                             execution started (ACG-A3), so
                             Gate state then: ACTIVE / IN_EXECUTION —
                             the Gate has since completed; see
                             [Architecture Conformance Gate closure
                             evidence](#architecture-conformance-gate-closure-evidence)
                             for the current state
```

```text
                               +-- CRW1-D / B-3 --(CLOSED_ON_MAIN)--+
                               +-- CRW2-A2 / A-2 -(CLOSED_ON_MAIN)--+
ROADMAP-V3.3-SYNC certified ---+-- CRW2-B1 / B-1 -(CLOSED_ON_MAIN)--+--> CONFORMANCE-INTEGRATION-CHECK
                               +-- CRW2-B4 / B-4 -(CLOSED_ON_MAIN)--+                (PASS)
                               +-- CRW2-B6 / B-6 -(CLOSED_ON_MAIN)--+                v
                                                              Architecture Conformance Gate
                                                                (COMPLETE_ON_MAIN)
                                                              [A-3 CLOSED_ON_MAIN; A-1 CLOSED_ON_MAIN; D-2 CLOSED_ON_MAIN]
```

`CRW1-D` (`B-3`) is the first of the five originally-authorized parallel
tracks to close — see [closure evidence](#crw1-d-closure-evidence) in §8.
`CRW2-A2` (`A-2`) is the second to close — see [closure
evidence](#crw2-a2-closure-evidence) in §8. `CRW2-B1` (`B-1`) is the third
to close — see [closure evidence](#crw2-b1-closure-evidence) in §8.
`CRW2-B4` (`B-4`) is the fourth to close — see [closure
evidence](#crw2-b4-closure-evidence) in §8. `CRW2-B6` (`B-6`) is the fifth
and final to close — see [closure evidence](#crw2-b6-closure-evidence) in
§8. All
five remain shown in this diagram (marked `CLOSED_ON_MAIN`) to show the
full original parallel set rather than silently shrinking it. `CRW2` is a
**grouping label, not one implementation unit**. `CRW2-A2` (`A-2`),
`CRW2-B1` (`B-1`), `CRW2-B4` (`B-4`), and `CRW2-B6` (`B-6`) are four
independently implemented findings, each with its own branch, PR, primary
finding ownership, review, merge, and post-merge certification. No
artificial order ever existed among the five original tracks (`CRW1-D`,
`CRW2-A2`, `CRW2-B1`, `CRW2-B4`, `CRW2-B6`) — they were independently
authorized in parallel and merely happened to close in this observed
order; no dependency or semantic overlap was discovered between any two
of them across `CRW1-D`'s, `CRW2-A2`'s, `CRW2-B1`'s, `CRW2-B4`'s, or
`CRW2-B6`'s own implementation.

**Mandatory parallel-safety controls** (project policy as of this update):

1. Every parallel-track PR declares its primary finding, known dependencies,
   shared semantic surfaces, and potential overlaps (template below).
2. Every PR has exactly **one** primary finding owner. A PR may touch
   another finding's semantic surface but may not claim closure of a second
   finding unless governance explicitly re-scopes it — this prevents double
   closure, ambiguous ownership, and competing closure records.
3. Two PRs touching the same semantic contract (e.g. the `package.json`
   contract, evaluation exit semantics, branch-inventory format, workflow
   required contexts, the governance status model itself) are **not**
   independent — their relationship must be explicitly declared as
   `DEPENDENT`, `ORDERED`, or `COORDINATED`, not left implicit.
4. **Git mergeability is not proof of semantic independence.** A PR may
   merge cleanly while invalidating another track's assumptions. Before
   merging a parallel `HEAVY` PR whose exact-head review predates the
   current tip of `main`: identify what merged in between; if it touches
   the PR's declared semantic surfaces, a *targeted* semantic re-review is
   mandatory; if it does not, an identity refresh plus exact-head CI is
   sufficient. Do not automatically rerun a full review when no relevant
   overlap exists, and do not skip re-review when one does.
5. No automatic rebase purely for ceremony — rebase only when required for
   mergeability or actual semantic compatibility. Never merge a HEAD
   different from the one that was actually reviewed and authorized.

Required PR-body fields for every parallel-track PR:

```text
Primary finding:          <finding>
Known dependencies:       <none/list>
Shared semantic surfaces: <paths/contracts>
Potential overlap:        <other track / none>
```

**`CONFORMANCE-INTEGRATION-CHECK`** — a lightweight synchronization barrier
immediately before the Architecture Conformance Gate. It is **not** a new
implementation phase and **not** another full audit; it is a final
combined-state readiness check confirming the five independently correct
conformance changes are also correct *together* on current `main`.

Inputs required: `B-3`, `A-2`, `B-1`, `B-4`, `B-6` all `CLOSED_ON_MAIN`.
Checks: main CI green; all five findings still closed (none reopened by
another PR); no cross-PR semantic contradiction; no incompatible
policy/runtime assumption; package/public API changed only where explicitly
intended; roadmap statuses coherent; branch/workflow/evaluation/governance
contracts agree; no unresolved integration defect. Output: `PASS` or `FAIL`.
Only `PASS` sets `Architecture Conformance Gate: READY` — Gate readiness is
**never** reduced to "all five PRs merged"; both the five closures and a
passing integration check are required. No additional implementation PR is
needed solely for this check unless it finds a defect.

**Current result: `PASS`.** The check ran read-only against evaluated
`main` `c5f7c21cb5ce25cae3649c93796a7ad6c6c3e37a` and found zero actual
defects — see [integration evidence](#conformance-integration-check-evidence)
below for the durable summary. The Architecture Conformance Gate became
`READY` as a result (eligibility, not activation); Gate execution then started
and it became `ACTIVE`. The Gate has since closed (`COMPLETE_ON_MAIN`; see
[Gate closure evidence](#architecture-conformance-gate-closure-evidence) in §8).

**Concurrency guidance:** recommended maximum active `HEAVY` implementation
PRs at once is 3–5 (the five current conformance tracks are an acceptable
practical upper bound); `LIGHT` research/documentation work may exist
additionally — avoid opening an uncontrolled number of `HEAVY` tracks. For
CI: `HEAVY` tracks run full required CI; `LIGHT` tracks require the same
branch-protection-required CI but should not be rerun purely for ceremony
when an existing exact-SHA run already proves the required state — in
particular, do not multiply live-site browser suites with redundant manual
reruns.

**Current parallel track status** (`READY` means authorized/unblocked —
**not** `ACTIVE`; a track becomes `ACTIVE` only once its own implementation
actually begins, per the existing lifecycle definition in
[§8](#8-current-critical-path)):

| Track | Finding | State | Review class | Primary dependency |
|---|---|---|---|---|
| `CRW1-D` | `B-3` | `COMPLETE_ON_MAIN` | `HEAVY` | none — closed, PR #157 |
| `CRW2-A2` | `A-2` | `COMPLETE_ON_MAIN` | `HEAVY` | none — closed, PR #162 |
| `CRW2-B1` | `B-1` | `COMPLETE_ON_MAIN` | `HEAVY` | none — closed, PR #164 |
| `CRW2-B4` | `B-4` | `COMPLETE_ON_MAIN` | `HEAVY` | none — closed, PR #166 |
| `CRW2-B6` | `B-6` | `COMPLETE_ON_MAIN` | `LIGHT` | none — closed, PR #168 |

This table tracks durable transitions only (`READY` → `COMPLETE_ON_MAIN`, or
Gate readiness) — it does not require a `ROADMAP.md` commit for every
implementation-started/review-requested/CI-rerun/PR-merged event;
intermediate lifecycle detail belongs in each PR's own metadata, not here.

### Review classification (LIGHT / HEAVY)

Every PR is classified when opened, as exactly one of two classes — there is
no third class, and uncertainty resolves to `HEAVY`:

- **`LIGHT`** — the diff is provably non-executable: no runtime behavior
  change, no security-enforcement change, no package/public-API change, no
  executable CI/workflow change, and no mixed executable change. Typical
  `LIGHT` surfaces: `*.md`, `ROADMAP.md`, `README.md`, `CLAUDE.md`,
  `CONTRIBUTING.md`, PR/issue templates, non-executable governance metadata.
  `LIGHT` does **not** mean "content doesn't matter" — it means the
  technical/executable surface is provably untouched; focused semantic
  review of the authority model, security policy, project identity,
  lifecycle rules, merge/review policy, product-surface descriptions, and
  canonical roadmap decisions remains mandatory even on a `LIGHT` PR,
  because a docs-only PR can still carry a serious governance defect — as
  `ROADMAPV33-R01` itself demonstrated.
- **`HEAVY`** — anything touching or materially affecting `scripts/**`,
  `.github/workflows/**`, `package.json`/`package-lock.json`,
  runtime/production logic, security contracts/enforcement,
  provider/destination logic, evaluation behavior, test execution, CI
  semantics, or public API/package behavior. A mixed docs+executable diff
  is always `HEAVY`.

**Escalation is one-directional**: `LIGHT` may escalate to `HEAVY` during
implementation or review; `HEAVY` may never be downgraded to `LIGHT` during
review.

`LIGHT` review requires one independent pass covering: exact base/HEAD/TREE;
diff scope; proof no technical/executable surface changed; CI green on exact
HEAD; focused semantic truth/coherence review; no obvious status
contradiction; no actual defect left open. It does **not** require a
40–100-question terminal checklist, a full package/runtime re-audit when the
diff already proves those surfaces untouched, or repeated re-verification of
unrelated technical areas. `LIGHT` reduces ceremony — it never authorizes a
known defect; any real `BLOCKER`/`HIGH`/`MEDIUM`/`LOW`/`INFO` finding must
still be fixed before approval.

`HEAVY` review is unchanged from this project's existing full governance
model: exact identity, full adversarial review, risk-specific terminal
questions, zero-open-new-defect, explicit merge authorization, post-merge
certification.

Every PR body must declare its class:

```text
Review class: LIGHT / HEAVY
Reason:       <short evidence-based reason>
```

### Pre-PR full-file self-sweep (mandatory)

Before opening any PR touching `ROADMAP.md` or `README.md`, the implementer
must sweep the **entire** file (not only the changed hunks) for status- and
scope-bearing language — at minimum: `remains open`/`remain open`, `OPEN`,
`CLOSED_ON_MAIN`, `COMPLETE_ON_MAIN`, `RECORDED_ON_MAIN`, `READY`, `ACTIVE`,
`NOT_STARTED`, `DEFERRED`, `current`/`currently`, `only`, `every other`,
`pending`, `next`, plus every relevant finding/track name — and inspect
every meaningful hit for contradiction with current canonical truth. This
rule exists because `ROADMAPV33-R01` (a pre-existing, newly-discovered
defect) would have been caught before review, not during it, had this sweep
already been standard practice. A clean sweep is a cheap defect **filter**,
not proof of semantic correctness — it does not replace focused semantic
review.

### GOV-VERIFY-1 (tracked, non-blocking)

`GOV-VERIFY-1` — Reusable Merge-Gate Verification Automation — is recorded
here as a tracked future task, classification `HEAVY`, **non-blocking**: it
does not block `CRW1-D`, `CRW2`, or the Architecture Conformance Gate unless
separately decided later. Purpose: produce reusable evidence for exact
base/HEAD/TREE SHAs, diff scope against forbidden paths, `npm pack`
baseline/diff, a branch-protection snapshot, and exact-SHA CI lookup (with
explicit `pull_request` vs. `push` event-type validation) — likely as
`scripts/governance/verify-merge-gate.sh` and/or a workflow wrapper.

`GOV-VERIFY-1` must be an **evidence producer, never a merge authority**: it
must never emit a single `SAFE_TO_MERGE=true`-style verdict; its output
should be discrete evidence fields (e.g. `BASE_MATCH`, `HEAD_MATCH`,
`TREE_MATCH`, `FORBIDDEN_PATHS`, `PACK_DIFF`, `CI_EXACT_SHA`, `CI_EVENT`,
`BRANCH_PROTECTION_STATUS`), with human/governance review remaining the
actual decision authority. It must be **fail-closed**: incomplete evidence
(branch-protection API unreachable, an ambiguous or multiple-event CI run, a
HEAD/TREE mismatch, an incomplete pack comparison, a stale cached result)
must report `UNKNOWN`/`FAIL`, never a silent `PASS`. When actually
implemented, its `HEAVY` review must include negative-fixture tests for at
least: green CI on the wrong SHA; a `pull_request` run mistaken for
post-merge `push` proof and vice versa; a forbidden technical path hidden
among docs; `npm pack` file-count/surface drift; an unavailable or partial
branch-protection/GitHub-API read; a HEAD/TREE mismatch; and a stale cached
CI result.

**Sequencing note:** the canonical reconciliation of `GOV-VERIFY-1` with
`GOV-AUTO-1` is now recorded by [`docs/gov-auto-1-design-reconciliation-v1.md`](docs/gov-auto-1-design-reconciliation-v1.md)
(design/reconciliation merged and post-merge certified; see [GOV-AUTO-1 design/reconciliation evidence](#gov-auto-1-designreconciliation-evidence)),
which selects Model A -- Composition (see [`GOV-AUTO-1`](#gov-auto-1--governance-pre-review-framework) below).
Implementation of any `GOV-VERIFY-1` capability that overlaps `GOV-AUTO-1`
was governance-paused until the ROADMAP synchronization that records that
decision had itself been reviewed under the required review lifecycle gate (review independence LIMITED -- same-session role separation), merged and post-merge certified; that condition is now satisfied (PR #186; see [GOV-AUTO-1 ROADMAP synchronization closure evidence](#gov-auto-1-roadmap-synchronization-closure-evidence)),
so the design-reconciliation governance pause is satisfied. That is **not**
permission to duplicate anything: shared
Git-identity, diff-scope and CI-evidence facts must come from the `GOV-AUTO-1`
`1A`/`1F` interfaces. Since Wave 1 was merged and post-merge certified (PR #190; see
[GOV-AUTO-1 Wave 1 evidence](#gov-auto-1-wave-1-evidence)) the `1A` interfaces exist on
`main` and must be consumed. Since Wave 4 was merged and post-merge certified (PR #196;
see [GOV-AUTO-1 Wave 4 evidence](#gov-auto-1-wave-4-evidence)) the `1F` interfaces
(`collectCiEvidence()`, `buildReport()`) also exist on `main`, so the CI-evidence
portion of `GOV-VERIFY-1` must consume them rather than reimplement them -- that
technical interface dependency is satisfied. Interface availability is not
operational availability: `1F` reaches GitHub only through an injectable adapter
seam, and no live, authenticated GitHub CI-evidence adapter exists on `main`.
`GOV-VERIFY-1` remains tracked, is not started by this, is not cancelled and is not absorbed; this
entry's constraints and tracked status are otherwise unchanged.

### GOV-AUTO-1 — Governance Pre-Review Framework

```text
GOV-AUTO-1:      COMPLETE_ON_MAIN  (Waves 0-5 and canonical closure PR #210
                 merged + post-merge certified; see §8 Wave 5 evidence)
Design:          design/reconciliation MERGED + POST-MERGE CERTIFIED
                 (docs/gov-auto-1-design-reconciliation-v1.md; PR #185; see §8 evidence)
Roadmap sync:    CERTIFIED_ON_MAIN (PR #186; see §8 closure evidence)
Wave 0:          MERGED + POST-MERGE CERTIFIED  (PR #188; see §8 Wave 0 evidence)
Wave 1:          MERGED + POST-MERGE CERTIFIED  (1A + 1B; PR #190; see §8 Wave 1 evidence)
Wave 2:          MERGED + POST-MERGE CERTIFIED  (1C + 1D; PR #192; see §8 Wave 2 evidence)
Wave 3:          MERGED + POST-MERGE CERTIFIED  (1E; PR #194; see §8 Wave 3 evidence)
Wave 4:          MERGED + POST-MERGE CERTIFIED  (1F; PR #196; see §8 Wave 4 evidence)
Wave 5:          COMPLETE_ON_MAIN / MERGED + POST-MERGE CERTIFIED  (1G; PR #208)
Sub-stages:      1A, 1B, 1C, 1D, 1E, 1F -- MERGED + POST-MERGE CERTIFIED; 1G -- COMPLETE_ON_MAIN
Classification:  HEAVY
Position:        after AISEC-3 (COMPLETE_ON_MAIN), before AISEC-4 (see §7, §8)
Principle:       Machine checks facts. Humans review meaning.
```

`GOV-AUTO-1` is a deterministic governance pre-review framework: it validates
machine-checkable repository, artifact, provenance, scope, structural and
CI-evidence invariants **before** independent human review, so that avoidable
corrective and re-review cycles are reduced **without weakening** any human
semantic, architectural, security, authorization, merge or lifecycle gate. This entry defines the stage. Its design/reconciliation is now a merged,
post-merge-certified contract ([`docs/gov-auto-1-design-reconciliation-v1.md`](docs/gov-auto-1-design-reconciliation-v1.md); see
[GOV-AUTO-1 design/reconciliation evidence](#gov-auto-1-designreconciliation-evidence)), and implementation followed that design
wave by wave. Its ROADMAP synchronization was reviewed under the required review lifecycle gate (review independence LIMITED -- same-session role separation), merged and post-merge certified (PR #186; see [GOV-AUTO-1 ROADMAP synchronization closure evidence](#gov-auto-1-roadmap-synchronization-closure-evidence)).
Implementation is merged and post-merge certified across Waves 0-5: **Wave 0** (the shared kernel: result/verdict contracts,
error model, manifest validation, dependency-graph validation, readiness
aggregation, repository path and process safety primitives, redaction) has been
reviewed under the required `HEAVY` review lifecycle gate (review independence
LIMITED -- same-session role separation), human-authorized, merged and post-merge
certified (PR #188; see [GOV-AUTO-1 Wave 0 evidence](#gov-auto-1-wave-0-evidence)).
The kernel is present on `main`, and so is **Wave 1** (`1A` deterministic repository
preflight and `1B` Markdown and reference integrity), reviewed under the required `HEAVY`
review lifecycle gate (review independence LIMITED -- same-session role separation),
human-authorized, merged and post-merge certified (PR #190; see
[GOV-AUTO-1 Wave 1 evidence](#gov-auto-1-wave-1-evidence)). So is **Wave 2** (`1C`
evidence and provenance validation and `1D` risk / source / method consistency),
reviewed under the required `HEAVY` review lifecycle gate (review independence
LIMITED -- same-session role separation; three corrective cycles before final
exact-head approval), human-authorized, merged and post-merge certified (PR #192; see
[GOV-AUTO-1 Wave 2 evidence](#gov-auto-1-wave-2-evidence)). So is **Wave 3**
(`1E` delta review and protected-input fingerprints: `computeDeltaReview()`,
canonical `gov-fp-v1` protected-input fingerprinting, domain-level effective
review classifications, required covering-check completeness enforcement,
transitive dependency invalidation and fail-closed runtime validation of its
own public interface), reviewed under the required `HEAVY` review lifecycle
gate (review independence LIMITED -- separate implementation/review sessions,
same-session Senior/Security role separation; four corrective cycles before
final exact-head approval), human-authorized, merged and post-merge certified
(PR #194; see [GOV-AUTO-1 Wave 3 evidence](#gov-auto-1-wave-3-evidence)). So is
**Wave 4** (`1F` CI evidence and machine-readable reporting: `collectCiEvidence()`,
`buildReport()`, deterministic `pre-review.md` rendering, a two-phase CLI and the
kernel-owned `revalidateEvidence()`, all behind injectable adapter seams with no
live GitHub adapter), reviewed under the required `HEAVY` review lifecycle gate
(review independence LIMITED -- separate implementation/review AI sessions; nine
corrective cycles before final exact-head approval), human-authorized, merged and
post-merge certified (PR #196; see [GOV-AUTO-1 Wave 4 evidence](#gov-auto-1-wave-4-evidence)).
**Wave 5 / Stage 1G** independent framework validation is also merged and
post-merge certified (PR #208; see [Wave 5 / Stage 1G closure evidence](#gov-auto-1-wave-5--stage-1g-closure-evidence)).
Wave 4 merged with one owner-accepted deferred finding, `W4-C2-SEC-M1`
(`DEFERRED`, non-blocking, **not** closed); the privileged
`PASS_AFTER_JUSTIFIED_SAME_HEAD_RERUN` path stays fail-closed until its trust
prerequisites are separately delivered. `GOV-AUTO-1` is `COMPLETE_ON_MAIN`:
canonical closure PR #210 merged as `35c8d72a06aa86c94bd0550e6d66715c5e27edb3`
and passed fresh exact-merge push-event CI #37212895232.
Completion does not establish a live authenticated GitHub/provider adapter or
production readiness. `AISEC-4` is `COMPLETE_ON_MAIN` for its research/design
lifecycle (see [closure evidence](#aisec-4-closure-evidence) in §8). `AISEC-5`
is also `COMPLETE_ON_MAIN` for research/design (see
[closure evidence](#aisec-5-closure-evidence)). `AISEC-6` is also
`COMPLETE_ON_MAIN` for research/design (see
[closure evidence](#aisec-6-closure-evidence)). `AISEC-7` — Adversarial
Security Test Harness — is also `COMPLETE_ON_MAIN` (PR #224; see
[closure evidence](#aisec-7-closure-evidence)). The distinct Type & Schema
Boundary Audit is also `COMPLETE_ON_MAIN` (PR #227; see [closure
evidence](#type--schema-boundary-audit-closure-evidence)); it was a separate
lifecycle, not satisfied by `GOV-AUTO-1`. Within applicable Controlled-v1
release blockers / required remediations, `TSB-F01` + `TSB-F03` are
`COMPLETE_ON_MAIN / CLOSED` (PR #230), `TSB-F05` is `COMPLETE_ON_MAIN / CLOSED`
(design PR #232, implementation PR #233), `TSB-F06` + `ADV-01` is
`COMPLETE_ON_MAIN / CLOSED` (PR #235), `TSB-F02` remains conditional and its
trigger is not currently met, and `TSB-F04` + `TSB-F07` + `XI-01` + `XI-02` is
`COMPLETE_ON_MAIN / CLOSED` (design PR #237, implementation PR #238); the
Controlled-v1 stages 1–3 are `COMPLETE_ON_MAIN`, Stage 4 design is
`APPROVED / MERGED / POST-MERGE CERTIFIED`, Stage 4A implementation is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`, and Stage 4B is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED` (see
[§7](#subsequent-owner-decision--controlled-v1-two-stage-release-model)); this
record grants no activation, start or implementation authority.

**Why now (facts only).** `AISEC-3` required ten correctives (C1..C10), each
followed by an independent re-review (see [AISEC-3 closure
evidence](#aisec-3-closure-evidence)). Several late findings were of a
deterministic or partly deterministic kind: a malformed Markdown table row,
evidence-row cardinality and one-class-per-row violations, inference-dependent
statements worded as documented fact, research-method wording that contradicted
itself across sections, stale terminology, and register/count consistency. This
does not mean automation would have prevented every corrective, and it does not
mean semantic or security review can be automated. The aim is to reduce
deterministic review noise, preserve or improve review quality, and keep human
attention for semantic and security judgment.

**Authority boundary (explicit).** Automation may verify deterministic facts:
Git identity, changed files, schema validity, reference and table integrity,
evidence counts, known provenance constraints, secret patterns, CI run identity
and protected-section fingerprints. Automation must **not** decide whether a
threat model is semantically correct, a risk is acceptable, an architecture is
safe, a mitigation is sufficient, an inference is substantively justified, a
finding may be waived, a PR receives merge authorization, or a stage becomes
`COMPLETE_ON_MAIN`. An ambiguous case is `HUMAN_REVIEW_REQUIRED`, never an
automated pass.

**Existing governance stays authoritative.** `GOV-AUTO-1` supports and never
replaces exact-head review, independent review, Senior Software Developer
review, Security review where required, ZERO-OPEN-NEW-DEFECT, exact-head merge
authorization, STANDARD_TWO_PARENT merge, post-merge certification and
canonical closure. Readiness is framework attestation only: `readiness.state` (`READY`,
`HUMAN_REVIEW_REQUIRED`, `NOT_READY`) describes only what the framework itself can
attest. `READY` (the former `READY_FOR_INDEPENDENT_REVIEW: YES`) means only that
the framework can attest that its deterministic pre-review requirements are
satisfied; it is never merge authorization, approval, risk acceptance, security
acceptance or `COMPLETE_ON_MAIN`. `NOT_READY` means only that the framework
cannot attest readiness because evidence is failing, invalid, incomplete,
unsupported, stale or unavailable; it does **not** universally bar independent
human review. Human review eligibility and merge authority are governed
separately by the lifecycle and governance rules; for example the bootstrap states
`FIRST_INTRODUCTION` and `CAPABILITY_LAG` may be `NOT_READY` yet proceed through
explicitly authorized `HEAVY` human review and human merge authorization. See
[`docs/gov-auto-1-design-reconciliation-v1.md`](docs/gov-auto-1-design-reconciliation-v1.md) for the full contract. The framework cannot approve itself:
governance tooling may provide evidence about its own deterministic checks, but
its implementation and every later change still require independent human
review and normal merge authorization.

**Required capability areas.**

1. *Git identity / preflight:* branch, HEAD, TREE, parent, base/main, clean
   worktree and expected ancestry; HEAD/TREE are derived from Git at execution
   time rather than hand-configured for a new review head.
2. *Diff scope:* explicit allowed-file and allowed-domain scopes; anything
   outside the authorized scope is a deterministic failure where appropriate.
3. *Markdown structure:* tables, code fences, headings, anchors and internal
   links, with parser-aware handling (inline code spans, escaped pipes, fences)
   -- not a naive `split('|')`.
4. *Reference integrity:* configurable identifier families (for example
   `TB-xx`, `GH-xx`, `RO-xx`, `VR-xx`, `OQx-x`, `AT-xx`, `PI-xx`): dangling
   references, duplicate definitions and malformed IDs.
5. *Evidence model:* source evidence class kept separate from conclusion
   evidence strength (for example source classes `DIRECT_DOC`, `DOC_REUSABLE`,
   `REPO_OBSERVED` versus conclusion strengths `DIRECTLY_SUPPORTED`,
   `DERIVED_INFERENCE`, `UNKNOWN`); one class per evidence row. **Provenance
   propagation invariant:** a conclusion is never represented with a stronger
   evidence status than its weakest required premise unless independent stronger
   evidence exists; promotion wording (documented, confirmed, settled, proven,
   established, resolved) attached to derived or unknown premises is flagged
   for human review.
6. *Risk / source consistency:* risk-register totals, source-taxonomy totals,
   scenario counts and evidence counts validated or derived from canonical
   structured data where feasible, avoiding duplicated derivable values.
7. *Research-method consistency:* machine-readable distinctions between
   static/source-grounded analysis, official-documentation review, read-only and
   point-in-time observations, research experiments, write-side experiments,
   destructive testing and delivery/process actions. Obvious contradictions are
   caught; nuanced cases are `HUMAN_REVIEW_REQUIRED`.
8. *Delta review and protected fingerprints:* `DEEP_REVIEW_REQUIRED` versus
   `PRESERVATION_CHECK_ONLY` per domain. Delta analysis may reduce repeated
   reviewer work but never automatically lowers the governing review class
   (§6's escalation rule stays one-directional). A matching fingerprint means
   only that a logical section is unchanged -- never that it is correct,
   security-approved or risk-accepted -- and it does not prove that the
   section's *inputs* are unchanged. **Dependency-aware preservation:** the
   framework models a dependency graph between review domains (for example a
   risk summary depends on the threat rows it counts; a generated count,
   reference map, generated table or summary section depends on its upstream
   records). `PRESERVATION_CHECK_ONLY` is valid for a domain only when (1) its
   own protected content is unchanged **and** (2) no declared upstream
   dependency changed in a way that may alter its meaning, derived values,
   references, authority or validity. A dependency change invalidates
   preservation-only status and makes the dependent domain
   `DEEP_REVIEW_REQUIRED` or `HUMAN_REVIEW_REQUIRED` as appropriate, and the
   invalidation propagates transitively (if A changes, B depends on A and C
   depends on B, then both B and C are invalidated). A fingerprint alone can
   never authorize preservation-only status. Missing, ambiguous or unresolved
   dependency relationships are never assumed independent: they are
   `HUMAN_REVIEW_REQUIRED` (or fail-closed).
9. *Secret scanning:* known credential prefixes, private-key material,
   token-like strings and provider credentials; output is masked and never
   prints a complete value. **False-positive suppression:** a secret-scan hit
   fails or requires human review unless an explicit, approved suppression
   covers it. A suppression must be explicit, narrowly scoped (a specific file,
   pattern or known test fixture -- never global, and never "ignore all
   high-entropy strings"), reviewed, traceable, reasoned and free of secret
   material (it records a rule identifier, a masked fingerprint, a fixture
   classification, a reason and a review reference, never the value). A
   suppression is itself subject to review, never weakens fail-closed
   behavior, and an unknown secret-like value never passes silently.
10. *CI evidence:* run ID, event, SHA, attempt, required jobs and conclusions,
    classified as `CLEAN_FIRST_PASS`, `PASS_AFTER_JUSTIFIED_SAME_HEAD_RERUN`,
    `FAIL`, `INCOMPLETE` or `HUMAN_REVIEW_REQUIRED`. "Justified" in
    `PASS_AFTER_JUSTIFIED_SAME_HEAD_RERUN` is a human governance/reliability
    determination: automation may collect the failure signature, same-SHA proof,
    changed files, rerun history and job results, but must not independently
    classify an unexplained failure as a benign flake or a justified rerun. An
    unknown or unexplained failure is `HUMAN_REVIEW_REQUIRED`, never an
    automatic pass. This entry introduces no numeric automatic-retry policy;
    rerun-until-green remains prohibited and is never scored as a pass.

**Manifest, output and fail-closed behavior.** A machine-readable governance
manifest carries stage/gate ID, review class, expected parent/base, allowed
tracked files, protected domains, expected invariants, review-domain mappings
and explicit exceptions. The framework emits machine-readable and
human-readable reports (conceptually `pre-review.json` / `pre-review.md`) with
exact Git identity, changed files, check results, invariant counts, review
domains, human-review-required flags and the derived `readiness.state` (`READY`, `HUMAN_REVIEW_REQUIRED` or `NOT_READY`; it supersedes the earlier boolean `READY_FOR_INDEPENDENT_REVIEW` wording). The readiness state is a derived readiness summary only: it must be reproducible from explicit underlying evidence fields and must never
replace, hide, flatten or overwrite them; the discrete evidence fields remain
the canonical record and the aggregate is a computed view. It is not merge authorization, approval, security acceptance or lifecycle completion; it never turns an unresolved human judgment into a green state, and `NOT_READY` is not a review-access control. The
framework is fail-closed: an invalid manifest, malformed schema, unexpected file
or unresolved mandatory reference fails; ambiguous CI evidence or an
unrecognized critical state fails or becomes `HUMAN_REVIEW_REQUIRED`; nothing
passes silently.

**Repository safety.** A future implementation must respect `repositoryRoot`
and must not allow arbitrary path escape, unsafe shell command construction,
unvalidated process arguments, secret disclosure or uncontrolled external
mutation.

**Sub-stages (compact; not separate roadmap gates).** `1A` deterministic
repository preflight; `1B` Markdown and reference integrity; `1C` evidence and
provenance validation; `1D` risk / source consistency; `1E` delta review and
protected fingerprints; `1F` CI evidence and machine-readable reporting; `1G`
independent framework validation.

**Relationship to `GOV-VERIFY-1` (decided).** `GOV-VERIFY-1` (above) tracks a
narrower evidence producer for exact base/HEAD/TREE, diff scope and exact-SHA CI
lookup; `GOV-AUTO-1` sub-stages `1A` and `1F` overlap that scope. The
design/reconciliation ([`docs/gov-auto-1-design-reconciliation-v1.md`](docs/gov-auto-1-design-reconciliation-v1.md), merged and
post-merge certified; see [GOV-AUTO-1 design/reconciliation evidence](#gov-auto-1-designreconciliation-evidence)) selects
**Model A -- Composition**: `GOV-AUTO-1` owns the shared fact layer and
`GOV-VERIFY-1` later composes it. **Ownership:** `1A` is the canonical owner of
shared Git identity, diff-scope and trusted base/policy context facts, as the
design defines them; `1F` is the canonical owner of shared CI-run evidence;
`GOV-VERIFY-1` owns only its non-overlapping merge-gate residue --
`PACK_DIFF`, `BRANCH_PROTECTION_STATUS`, merge-method / merge-parent / merge-tree
conformance, post-merge push proof and the other merge-specific facts the design
assigns to it -- and consumes the `1A`/`1F` public interfaces rather than
recomputing their facts. **Invariant:** one canonical implementation owner per
overlapping capability; no work may create a second independent source of truth
for those facts. `GOV-VERIFY-1` remains tracked, and every one of its
constraints (evidence producer, never a merge authority; fail-closed; discrete
evidence fields; no `SAFE_TO_MERGE` verdict; the listed negative fixtures)
remains authoritative; it is not cancelled, obsolete or absorbed. **Pause and
release:** the governance pause on overlapping `GOV-VERIFY-1` implementation was
conditioned on the ROADMAP synchronization recording this decision being itself reviewed under the required review lifecycle gate (review independence LIMITED -- same-session role separation), merged and post-merge certified; that condition is now
satisfied (PR #186; see [GOV-AUTO-1 ROADMAP synchronization closure evidence](#gov-auto-1-roadmap-synchronization-closure-evidence)), so the design-reconciliation
governance pause is satisfied, but that is not permission to duplicate anything: shared facts must come from `1A`/`1F`: the `1A` interfaces now exist on `main`
(Wave 1 merged and post-merge certified), so that shared dependency is satisfied and they
must be consumed; the `1F` interfaces now also exist on `main` (Wave 4 merged and
post-merge certified), so the CI-evidence technical interface dependency is satisfied and
they must be consumed too -- no second CI-evidence collector may be built (no live,
authenticated GitHub CI-evidence adapter exists yet behind `1F`'s injectable seam;
interface availability is not operational availability), and non-overlapping
merge-specific residue stays `GOV-VERIFY-1`-owned. **Verdict-model
compatibility:** `GOV-VERIFY-1`'s discrete evidence fields (for example
`BASE_MATCH`, `HEAD_MATCH`, `TREE_MATCH`, `CI_EXACT_SHA`) stay the canonical
evidence record; the derived readiness state is not a merge-style verdict and
not a replacement for them.

**Type & Schema Boundary Audit stays distinct.** A separately required future
governance gate -- a whole-project, non-sampling Type & Schema Boundary Audit --
is **not** part of `GOV-AUTO-1` and is **not** satisfied, certified or
canonicalized by it. `GOV-AUTO-1` tooling may later help that audit, but tooling
is not certification. *(Present-day note: that audit has since run as its own
separate lifecycle and is `COMPLETE_ON_MAIN` — PR #227; see [Type & Schema
Boundary Audit closure evidence](#type--schema-boundary-audit-closure-evidence).
`GOV-AUTO-1` did not satisfy or certify it.)*

**Implementation surface and CI.** A future implementation may add
`scripts/governance/**`, `governance/**` manifests, tests and adversarial
fixtures, package scripts and a dedicated "Governance Pre-Review" workflow or
job. Doing so is an executable change (`HEAVY`). A dedicated workflow does not
automatically become a branch-protection-required check; changing branch
protection requires separate authorization.

**Completion lifecycle.** governance design -> implementation ->
deterministic test suite -> adversarial fixtures -> independent Senior Software
Developer review **and** independent Security review (neither substitutes for
the other; the framework processes paths, Git and CI metadata, configuration,
evidence files, process arguments and possibly secret-like data) -> correctives
if needed -> exact-head merge authorization -> STANDARD_TWO_PARENT merge ->
post-merge certification -> canonical closure. No implementation may
self-certify.

**Historical scope of this entry.** It implemented nothing, started no `AISEC-4`
work, did not reopen `AISEC-3`, and changed no existing review, merge or
closure rule. The `MEM`, `RAG` and `LEARN` sequence is not otherwise reordered;
because `GOV-AUTO-1` precedes `AISEC-4` in the mainline critical path, it is a
mainline prerequisite for the later governed implementation stages (security,
memory, retrieval, learning and autonomy) that follow it there, without
invalidating the already-defined early-start research lanes (§7; for example
`AISEC-6`, `MEM-1`, `MEM-2`), which remain governed as recorded.

## 7. Owner phase-order decision

```text
Trigger:            Conformance finding C-3
Old roadmap order:   API / Performance / Database / Governance work assumed
                      mandatory ahead of Distribution/Installation.
Observed reality:     Distribution/Installation (ID-1/ID-2/ACQ-UPG) and the
                      full RTI-1..RTI-8 arc were completed first, and Agentic
                      Trust/Security (AISEC) and Memory (MEM) foundation work
                      was subsequently planned ahead of further test-domain
                      expansion (API/PERF/DB).
Decision:            Adopt the revised sequence below rather than retroactively
                      pretend the original assumed order remained active.
Decision owner:       Project owner.
```

**Adopted sequence:**

```text
RTI closure
  → Conformance Remediation Wave 1
  → Conformance Remediation Wave 2
  → Architecture Conformance Gate
  → AISEC-1 .. AISEC-7
  → MEM-1 .. MEM-9
  → Full Project Strict Audit
  → Productization
```

*Present-day note (Issue #221 sync):* the adopted sequence above is preserved as
the historical decision. Its `MEM` portion was later refined (next entry), and
the later [`OD-CONTROLLED-V1-RELEASE-MODEL`](#subsequent-owner-decision--controlled-v1-two-stage-release-model)
inserts the first Controlled-v1 product release before `MEM`/`RAG`/`LEARN`.

**Rationale** (as adopted by the owner):

1. Agentic trust/security boundaries should be defined before agentic
   authority grows further.
2. Memory trust/provenance/persistence boundaries should be defined before
   persistent context is introduced — persistent memory must not precede its
   own security architecture.
3. These foundations (authority, trust, provenance, persistence) are
   intended to be reusable by later test-domain capabilities rather than
   independently rebuilt for each future domain.
4. The conformance analysis itself exposed roadmap drift and unresolved
   product/domain boundaries (`A-1`, `A-3`, `D-2`); those should be made
   explicit before building a threat model over the project, not discovered
   mid-way through one.
5. Future API/Performance/Database capabilities remain planned
   domain-expansion work and must satisfy their own prerequisites
   (`D-1`, `D-3`) when activated — they are not being evaluated against
   AISEC/MEM's own entry criteria.

**Disposition of API / Performance / Database / Governance:**

```text
Classification: DEFERRED DOMAIN EXPANSION — NOT A PREREQUISITE FOR AISEC ENTRY
```

They are **not cancelled**. They are **not automatically reinserted** ahead
of AISEC/MEM either. They remain planned future capabilities, gated by their
own prerequisites (`D-1` for evaluation-scale expansion, `D-3` for controlled
SUT / negative and load testing) when the project actually takes them up.
Near-term governance conformance cleanup (`B-1`, `B-2`, `B-6`) is distinct
from — and must not be conflated with — any future enterprise-scale
multi-role governance architecture track, if and when one is defined.

**Provenance — what must never be claimed:**

- ❌ "The conformance audit decided to prioritize AISEC." — false; the audit
  identified the inconsistency (`C-3`) and required an owner decision.
- ❌ "The audit approved postponing API/PERF/DB." — false; the owner decided
  this, after the audit.
- ❌ "The conformance report created the Architecture Conformance Gate." —
  false; the project adapted the remediation program into this structure.
- ✅ "The audit identified the inconsistency. The owner subsequently chose
  the revised sequence. The project adapted the remediation program into
  CRW1 / CRW2 / the Architecture Conformance Gate."

### Subsequent owner decision — Trusted Retrieval and Continuous Learning

```text
Original adopted future sequence:
  AISEC
    → MEM-1 .. MEM-9
    → Full Project Strict Audit
    → Productization

Subsequent architecture refinement:
  AISEC
    → MEM-1 .. MEM-6
    → RAG-1 .. RAG-12
    → MEM-7 .. MEM-9
    → LEARN-1 .. LEARN-9
    → Full Project Strict Audit
    → Productization

Reason:  memory trust architecture must precede persistent retrieval
         authority; RAG must be validated (relevance, isolation,
         trust/freshness filtering) before the final memory proof
         (`MEM-7..MEM-9`) can be meaningfully exercised, since that
         proof validates integrated retrieval/memory behavior;
         continuous learning depends on verified outcomes and a
         frozen evaluation baseline, both of which presuppose RAG and
         Memory already exist; fine-tuning remains an optional
         experiment, never a prerequisite for RAG or Memory
         completion.
Decision owner: Project owner.
```

**Provenance — what must never be claimed about this specific
decision:**

- ❌ "The conformance audit required RAG." — false; the conformance
  audit (dated 2026-09-16, see [§6](#6-conformance-remediation-program))
  never mentions RAG, retrieval, or continuous learning.
- ❌ "The RTI Integrated Audit approved continuous learning." — false;
  the RTI Integrated Audit's scope (see [§5](#5-rti-closure)) is the
  #1-23 reactive-triage/generative pipelines, not memory or learning
  architecture.
- ❌ "AISEC requires fine-tuning." — false; fine-tuning is optional
  (`LEARN-6`, see [§10](#10-mem--agentic-memory-foundation)) and is
  not an AISEC entry or exit criterion.
- ✅ The repository roadmap originally planned `AISEC → MEM-1..9 →
  Full Project Strict Audit → Productization` (the "Original adopted
  future sequence" above, itself first recorded by this same §7 at
  `CRW1-A` closure). Subsequent project design work introduced
  trusted retrieval/RAG and feedback-driven continuous learning as
  additional, separately governed architecture layers. The project
  owner decided to formally integrate those layers into the canonical
  sequence, at the position shown above. This roadmap update
  (`ROADMAP-V3.3-SYNC`) records that decision; it does not implement
  any part of it.

This decision does **not** change the current execution gate: as of
this update, `RAG`/`LEARN` are both `NOT_STARTED` (see
[§10](#10-mem--agentic-memory-foundation)).

*Present-day note (Issue #221 sync):* the `MEM-1..MEM-6 → RAG-1..RAG-12 →
MEM-7..MEM-9 → LEARN-1..LEARN-9 → Full Project Strict Audit` order recorded above
remains the unchanged internal order of the Full Autonomy Program. The later
[`OD-CONTROLLED-V1-RELEASE-MODEL`](#subsequent-owner-decision--controlled-v1-two-stage-release-model)
inserts the QA AI Agent v1.0 Controlled Agent Release checkpoint before
`MEM-1`, and splits the terminal `Productization` above into Controlled-v1
productization (before that release) and Full-Autonomy productization (after the
Full Project Strict Audit; see [§12](#12-productization)).

### Subsequent owner decision — Parallelized Conformance Execution

```text
Previous model:   CRW1-D → CRW2 → Architecture Conformance Gate
                  (strictly serial)

New model:        After ROADMAP-V3.3-SYNC's own certification, the following
                  five implementation tracks may start independently and
                  concurrently:

                    CRW1-D  / B-3
                    CRW2-A2 / A-2
                    CRW2-B1 / B-1
                    CRW2-B4 / B-4
                    CRW2-B6 / B-6

                  Each uses its own branch, PR, primary finding ownership,
                  review classification, review, merge, and post-merge
                  certification. See §6's "Parallel execution model" for the
                  full mandatory safety controls this requires.

Decision owner:   Project owner.
```

The Architecture Conformance Gate remains a **hard integration barrier**: it
may not start until all five tracks above are `CLOSED_ON_MAIN` **and** a
`CONFORMANCE-INTEGRATION-CHECK` (§6) passes. Parallelizing *implementation*
does not parallelize *correctness responsibility*, and it does not waive
semantic-integration validation — Git mergeability alone is never treated as
proof that two parallel tracks are actually compatible (§6).

**Provenance — what must never be claimed about this decision:**

- ❌ "Parallel execution means CRW1-D and CRW2 are done once their PRs
  merge." — false; the Architecture Conformance Gate additionally requires a
  passing `CONFORMANCE-INTEGRATION-CHECK` (§6).
- ❌ "Parallel authorization removes the review requirement for any of the
  five tracks." — false; each track still requires its own review, at
  `LIGHT` or `HEAVY` classification per §6's review model — `HEAVY` rigor is
  explicitly unweakened by this decision.
- ✅ The owner decided implementation of independent findings may proceed
  concurrently, subject to explicit dependency declarations and a mandatory
  pre-Gate integration check — this reduces unnecessary serialization, not
  verification.

### Subsequent owner decision — Early AISEC/MEM Research Parallelism

```text
Authorized early research-only stages:

  AISEC-1  Agentic Threat Model Research
  AISEC-2  Prompt / Indirect Injection Study
  AISEC-6  Security Architecture Decision Record

  MEM-1    Agentic Memory Use-Case Research
  MEM-2    Memory Taxonomy & Trust Model

These may begin while CRW1-D / CRW2-A2 / CRW2-B1 / CRW2-B4 / CRW2-B6 are
still being implemented.
Decision owner: Project owner.
```

This is a **conscious narrowing, not a cancellation**, of the principle
recorded earlier in this section ("Agentic trust/security boundaries should
be defined before agentic authority grows further"). Mainline
execution/integration still follows the Architecture Conformance Gate
barrier in full; only selected research/analysis work may begin early, and
only under these conditions:

- Early research exists off-`main` — a long-lived draft PR, research branch,
  or research document — and may collect evidence, compare options, identify
  threats, draft ADR options, and define *provisional* taxonomy/trust
  models. It may **not** be treated as accepted architecture.
- Every early AISEC/MEM research PR/document must include an explicit
  **Assumptions** section stating at minimum, as of the `main` state it was
  written against: `A-1` `CLOSED_ON_MAIN` (decided as
  `PRIVATE_GENERATIVE_SURFACE` — see
  [`docs/package-surface-v2.md`](docs/package-surface-v2.md) and
  [`ACG-A1` closure evidence](#acg-a1-closure-evidence)), `A-3`
  `CLOSED_ON_MAIN` (decided as `SEPARATE_BOUNDED_CONTEXTS` — see
  [`docs/architecture-model-boundary-v2.md`](docs/architecture-model-boundary-v2.md)
  and [`ACG-A3` closure evidence](#acg-a3-closure-evidence)), `D-2`
  `CLOSED_ON_MAIN` (decided as `RENAME_PRIVATE_GENERATIVE_DIRECTORY` — see
  [`ACG-D2` closure evidence](#acg-d2-closure-evidence)), Architecture
  Conformance Gate `COMPLETE_ON_MAIN` (see [Gate closure
  evidence](#architecture-conformance-gate-closure-evidence)) — plus its own
  provisional conclusions, and an explicit statement that those
  conclusions "must be revalidated after Architecture Gate: YES". (This
  bullet originally required `A-1`, `A-3` and `D-2` to be stated as
  unresolved and the Architecture Conformance Gate to be stated as not
  closed, each accurate until that finding or the Gate itself closed on
  `main`; research written earlier may retain that historical assumption
  state until its mandatory post-Gate revalidation.)
- Before Architecture Gate closure, early research may **not** finalize the
  public product surface, public API contract, runtime authority contract,
  persistence schema, final threat-model scope, an accepted security ADR, or
  a final memory-persistence contract. It may propose options; it may not
  silently convert options into canonical decisions.
- `AISEC-1`/`AISEC-2`/`AISEC-6`/`MEM-1`/`MEM-2` may **start** early. They may
  **not merge into `main`** before all five conformance findings are closed,
  `CONFORMANCE-INTEGRATION-CHECK` passes, and the Architecture Conformance
  Gate itself closes/certifies. Only after Gate decisions are known is early
  research revalidated (reopen/re-read assumptions → invalidate outdated
  ones → remove obsolete options → update conclusions → targeted review)
  and merge-authorized — a draft research PR is never merge-authorized
  merely because it was written earlier.
- No other AISEC/MEM stage, and no `RAG`/`LEARN` stage, receives early-start
  permission: `AISEC-3`/`4`/`5`/`7`, all of `MEM-3..MEM-9`, all of
  `RAG-1..RAG-12`, and all of `LEARN-1..LEARN-9` remain blocked until the
  Architecture Conformance Gate closes, exactly as recorded in
  [§8](#8-current-critical-path) and [§10](#10-mem--agentic-memory-foundation).
  The research exception does **not** move `RAG`/`LEARN` earlier in the
  canonical sequence.

### Subsequent owner decision — Governance Pre-Review Framework Before AISEC-4

```text
Previous order:   AISEC-3 (COMPLETE_ON_MAIN)  →  AISEC-4 .. AISEC-7

New order:        AISEC-3 (COMPLETE_ON_MAIN)  →  GOV-AUTO-1  →  AISEC-4 .. AISEC-7
                  GOV-AUTO-1 is defined in §6. When this decision was recorded its
                  implementation was NOT_STARTED and it was the roadmap-designated
                  next active gate; since then the design/reconciliation and Waves 0-5
                  have been merged + certified, and GOV-AUTO-1 is COMPLETE_ON_MAIN
                  (see §6, §8; the subsequent closure PR #210 is already post-merge certified).

Decision owner:   Project owner.
```

This entry records ordering only. `AISEC-3` remains `COMPLETE_ON_MAIN` and is
not reopened; at the time of this decision, `AISEC-4` was `NOT_STARTED` with
its own scope unchanged; the
`MEM`/`RAG`/`LEARN` order is unchanged. `GOV-AUTO-1` is placed before
`AISEC-4` because a deterministic pre-review framework supports every later
security, memory and autonomy gate. Since this decision was recorded, the
`GOV-AUTO-1` design/reconciliation has been merged and post-merge certified (see
[GOV-AUTO-1 design/reconciliation evidence](#gov-auto-1-designreconciliation-evidence)), and `GOV-AUTO-1` implementation has completed with Waves 0-5, each merged and
post-merge certified (see [GOV-AUTO-1 Wave 0 evidence](#gov-auto-1-wave-0-evidence), [GOV-AUTO-1 Wave 1 evidence](#gov-auto-1-wave-1-evidence), [GOV-AUTO-1 Wave 2 evidence](#gov-auto-1-wave-2-evidence), [GOV-AUTO-1 Wave 3 evidence](#gov-auto-1-wave-3-evidence) and [GOV-AUTO-1 Wave 4 evidence](#gov-auto-1-wave-4-evidence)); Wave 5 / `1G` is also certified (see [Wave 5 closure evidence](#gov-auto-1-wave-5--stage-1g-closure-evidence)), and `GOV-AUTO-1` is `COMPLETE_ON_MAIN`.
`AISEC-4` has since become `COMPLETE_ON_MAIN` for research/design (see
[closure evidence](#aisec-4-closure-evidence)); `AISEC-5` is also
`COMPLETE_ON_MAIN` for research/design (see [closure evidence](#aisec-5-closure-evidence)),
and so is `AISEC-6` (see [closure evidence](#aisec-6-closure-evidence)).
`AISEC-7` has since also become `COMPLETE_ON_MAIN` (see
[closure evidence](#aisec-7-closure-evidence)); the distinct Type & Schema
Boundary Audit is also `COMPLETE_ON_MAIN` (PR #227; see [closure
evidence](#type--schema-boundary-audit-closure-evidence)); within applicable
Controlled-v1 release blockers / required remediations, `TSB-F01` + `TSB-F03`
are `COMPLETE_ON_MAIN / CLOSED` (PR #230), `TSB-F05` is `COMPLETE_ON_MAIN /
CLOSED` (PR #232 design, PR #233 implementation), `TSB-F06` + `ADV-01` is
`COMPLETE_ON_MAIN / CLOSED` (PR #235), `TSB-F02` remains conditional (trigger
not currently met), `TSB-F04` + `TSB-F07` + `XI-01` + `XI-02` is
`COMPLETE_ON_MAIN / CLOSED` (PR #237 design, PR #238 implementation). The
Controlled-v1 stages 1–3 are `COMPLETE_ON_MAIN`, Stage 4 design is
`APPROVED / MERGED / POST-MERGE CERTIFIED`, Stage 4A implementation is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`, and Stage 4B is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED` (see the
[Controlled v1 decision](#subsequent-owner-decision--controlled-v1-two-stage-release-model)).
The decision itself and the internal `MEM`/`RAG`/`LEARN` order are unchanged;
the later Controlled v1 decision places the first product release before `MEM`.

**Provenance — what must never be claimed about this decision:**

- ❌ "`GOV-AUTO-1` is an `AISEC-3` corrective or reopens `AISEC-3`." -- false;
  `AISEC-3` stays `COMPLETE_ON_MAIN`.
- ❌ "`GOV-AUTO-1` replaces human review, security review, merge authorization or
  canonical closure." -- false; it only produces deterministic pre-review
  evidence (§6).
- ✅ The owner decided a deterministic pre-review framework is sequenced before
  `AISEC-4`; this reduces deterministic review noise, not verification.

### Subsequent owner decision — Controlled v1 Two-Stage Release Model

```text
Decision ID:        OD-CONTROLLED-V1-RELEASE-MODEL
Status:             APPROVED / FINAL PRODUCT STRATEGY DECISION
Decision date:      2026-10-07
Decision owner:     Product Owner
Corrective:         D-CONTROLLED-V1-PR220-C1 — APPROVED
Decision artifact:  docs/controlled-v1-release-model-owner-decision-v1.md
Decision PR:        #220 — MERGED / POST-MERGE CERTIFIED
merge SHA:          ee8e090ab46e88972f2f364d561e955c4b3cfc73
merge method:       STANDARD_TWO_PARENT
parent1:            9148d71c1c586b61c771754ccb3986490e57e4c6
parent2:            1c70255ec823251db965d336233adb957f7f64d1
merge TREE:         429af1e56427e64872e8137e8fbfe1c0e6628274
post-merge CI:      Cypress E2E Tests / run 37595791585 / run number 570
                    event push / branch main / attempt 1 / completed / success
                    exact merge SHA / required jobs 7/7 SUCCESS
Sync authority:     OD-CONTROLLED-V1-ROADMAP-SYNC-START — APPROVED
Sync issue:         #221 — CLOSED / COMPLETED
                    (ACTIVE / SOLE WIP (WIP = 1) while the sync ran; historical)

Previous future sequence (§7 entries above; §8 before this sync):
  AISEC-7
    → MEM-1 .. MEM-6 → RAG-1 .. RAG-12 → MEM-7 .. MEM-9 → LEARN-1 .. LEARN-9
    → Full Project Strict Audit
    → Productization

New sequence:
  Stage 1 — QA AI Agent v1.0 Controlled Agent Release
    AISEC-7
      → Type & Schema Boundary Audit
      → applicable Controlled-v1 release blockers / required remediations
      → Controlled-v1 supported package/API/CLI/productization boundary
      → qa-agent-demo external E2E validation
      → QA AI Agent v1.0 Controlled Agent Release
  Stage 2 — Full Autonomy Program
    → MEM-1 .. MEM-6
    → RAG-1 .. RAG-12
    → MEM-7 .. MEM-9
    → LEARN-1 .. LEARN-9
    → Full Project Strict Audit
    → Full-Autonomy productization / release
```

QA AI Agent is delivered in **two product stages**. The first releasable
product is **QA AI Agent v1.0 Controlled Agent Release** — a controlled QA agent
with explicit human authorization at authority-escalation boundaries, validated
through the independent external consumer `qa-agent-demo` using a supported
external product surface (private deep imports do not satisfy it). The **Full
Autonomy Program** follows it. `MEM`, `RAG`, `LEARN` and the autonomy-wide
`Full Project Strict Audit` are **not** Controlled-v1 prerequisites; they are
deferred to the Full Autonomy Program, **not cancelled**, and their internal
order `MEM-1..MEM-6 → RAG-1..RAG-12 → MEM-7..MEM-9 → LEARN-1..LEARN-9` is
unchanged. The normative prerequisites, the capability-specific `AISEC-6` /
`SADR-11` Controlled Release dossier, the Release Contract (`RC-01`..`RC-12`)
boundary and its provenance are recorded in the decision artifact; this entry
does not restate or reinterpret them. *(Present-day: since 2026-11-24 the
recovered, PO-confirmed working normative text of `RC-01`..`RC-12` and of the
general release conditions is recorded in
[`docs/controlled-v1-release-contract-v1.md`](docs/controlled-v1-release-contract-v1.md);
it is not a byte-identical copy of the 2026-10-01 original.)*

This is a sequencing/product-boundary decision, **not risk acceptance**:

- The **Type & Schema Boundary Audit** remains a distinct repository-wide gate,
  required before Controlled v1.0; it is not absorbed or satisfied by `AISEC-7`.
  *(Present-day: it has since completed as its own lifecycle —
  `COMPLETE_ON_MAIN`, PR #227. Of its findings, `TSB-F01` and `TSB-F03` are
  `CLOSED_ON_MAIN / REMEDIATED` (PR #230), `TSB-F05` is `CLOSED_ON_MAIN /
  REMEDIATED` (PR #233), `TSB-F06` is `CLOSED_ON_MAIN / REMEDIATED`
  (PR #235) and `TSB-F04` and `TSB-F07` are `CLOSED_ON_MAIN / REMEDIATED`
  (PR #238); `TSB-F02` remains `OPEN`. See [closure
  evidence](#type--schema-boundary-audit-closure-evidence), [TSB-F01 + TSB-F03
  remediation closure evidence](#tsb-f01--tsb-f03-remediation-closure-evidence),
  [TSB-F05 remediation closure
  evidence](#tsb-f05-remediation-closure-evidence), [TSB-F06 + ADV-01
  remediation closure
  evidence](#tsb-f06--adv-01-remediation-closure-evidence) and [TSB-F04 +
  TSB-F07 + XI-01 + XI-02 remediation closure
  evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence).)*
- No `AT-*`, `PI-*`, `TB-*`, `XI-*`, RP, SVR or other security finding is
  closed, re-rated, waived or remediated. Open findings applicable to
  capabilities enabled in Controlled v1.0 remain release blockers until their
  canonical disposition is satisfied; `XI-01`/`XI-02` remain
  `OPEN / MEDIUM / UNCHANGED` with disposition
  `IMPLEMENTATION_REQUIRED_BEFORE_CONTROLLED_RELEASE_WHEN_AFFECTED_CAPABILITY_ENABLED`.
  *(Point-in-time at this decision. Present-day: `XI-01` and `XI-02` have since
  been remediated under their own separate authorization and are
  `CLOSED_ON_MAIN / REMEDIATED` (PR #238; see [TSB-F04 + TSB-F07 + XI-01 + XI-02
  remediation closure
  evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence)); no
  other `XI-*` or security finding changed.)*
- No `ODR` disposition, `FI` implementation or `FV` verification work is
  activated.
- **Controlled Release is NOT APPROVED.** It requires a separate Product Owner
  release grant for the exact enabled scope. Full autonomy is NOT APPROVED.

**Governance order** (`D-CONTROLLED-V1-PR220-C1 — APPROVED`), strictly serial
under `WIP = 1`:

```text
PR #220 certified completion                     COMPLETE
→ Issue #221 canonical ROADMAP synchronization   CLOSED / COMPLETED
→ AISEC-7                                        COMPLETE_ON_MAIN (PR #224)
→ Type & Schema Boundary Audit                   COMPLETE_ON_MAIN (PR #227)
→ applicable Controlled-v1 release blockers / remediation
    step 1: TSB-F01 + TSB-F03                    COMPLETE_ON_MAIN / CLOSED (PR #230)
    step 2: TSB-F05                              COMPLETE_ON_MAIN / CLOSED (PR #233)
    step 3: TSB-F06 + ADV-01                     COMPLETE_ON_MAIN / CLOSED (PR #235)
    TSB-F02 (conditional)                        OPEN / LOW / CONDITIONAL —
                                                 condition not currently triggered
    step 5: TSB-F04 + TSB-F07 + XI-01 + XI-02    COMPLETE_ON_MAIN / CLOSED (PR #238)
→ Controlled-v1 Stage 4A implementation          COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
→ Controlled-v1 Stage 4B activation              COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
→ OD-06 execution design                         COMPLETE_ON_MAIN / POST-MERGE CERTIFIED (PR #254)
→ Controlled-v1 Stage 5 (execute)                READY / NOT AUTHORIZED
→ remaining Controlled-v1 productization stages as already designed
→ qa-agent-demo external E2E validation          NOT_STARTED
→ Controlled Release (separate Product Owner release grant)
                                                 NOT APPROVED
```

*(Status annotations above are present-day; the order is the decision's own.
When the decision was recorded, Issue #221 was `ACTIVE / SOLE WIP` and the third
step was `AISEC-7` activation; at the `AISEC-7` closure sync the fourth step was
`NOT_STARTED / NEXT / NOT ACTIVATED`; at the Type & Schema Boundary Audit closure
sync the fifth step was `NOT_STARTED / NEXT / NOT ACTIVATED`; at the `TSB-F01` +
`TSB-F03` closure sync the `TSB-F05` architecture decision was
`NOT_STARTED / NEXT / NOT ACTIVATED`; at the `TSB-F05` closure sync `TSB-F06` +
`ADV-01` was `NOT_STARTED / NEXT / NOT ACTIVATED`; at the `TSB-F06` + `ADV-01`
closure sync `TSB-F04` + `TSB-F07` + `XI-01` + `XI-02` was
`NOT_STARTED / NEXT / NOT ACTIVATED`.)*

**`AISEC-7` — present-day completion note.** At the time of this decision,
`AISEC-7` was `NOT_STARTED / NEXT / NOT ACTIVATED / CONDITIONALLY
PRE-AUTHORIZED` by `OD-AISEC-7-START` (Issue
[#222](https://github.com/TarasovArtem/qa-ai-agent/issues/222)), and that
pre-authorization was conditional on Issue #221's certified canonical closure
and fresh baseline/`WIP = 1`/canonical-next checks (historical; the full
activation contract remains recorded in Issue #222). `AISEC-7` has since been
implemented, independently reviewed (Architecture and Security `HEAVY`),
owner-dispositioned, merged and post-merge certified, and is
`COMPLETE_ON_MAIN` (PR #224; see [AISEC-7 closure
evidence](#aisec-7-closure-evidence)). `AISEC-7` did not execute, satisfy,
absorb, certify or authorize the Type & Schema Boundary Audit; that audit ran
under its own separate authorization (Issue #226) and is now `COMPLETE_ON_MAIN`
(PR #227; see [Type & Schema Boundary Audit closure
evidence](#type--schema-boundary-audit-closure-evidence)). The `AISEC-7`
canonical closure sync merged via PR #225 and Issue #222 is `CLOSED /
COMPLETED`. Within applicable Controlled-v1 release blockers / required
remediations, step 1 (`TSB-F01` + `TSB-F03`) is `COMPLETE_ON_MAIN / CLOSED`
(PR #230; see [TSB-F01 + TSB-F03 remediation closure
evidence](#tsb-f01--tsb-f03-remediation-closure-evidence)), step 2
(`TSB-F05`) is `COMPLETE_ON_MAIN / CLOSED` (PR #233; see [TSB-F05 remediation
closure evidence](#tsb-f05-remediation-closure-evidence)) and step 3
(`TSB-F06` + `ADV-01`) is `COMPLETE_ON_MAIN / CLOSED` (PR #235; see [TSB-F06 +
ADV-01 remediation closure
evidence](#tsb-f06--adv-01-remediation-closure-evidence)); step 4 (`TSB-F02`)
is conditional and its trigger is not currently met; step 5 (`TSB-F04` +
`TSB-F07` + `XI-01` + `XI-02`) is `COMPLETE_ON_MAIN / CLOSED` (PR #238; see
[TSB-F04 + TSB-F07 + XI-01 + XI-02 remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence)). The
Controlled-v1 Stage 4B activation is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`; OD-06 (execution design) is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED` (PR #254) and Stage 5 is
`READY / NOT AUTHORIZED`. Stage 4A implementation is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`; stages 1–3 are `COMPLETE_ON_MAIN`
and Stage 4 design is `APPROVED / MERGED / POST-MERGE CERTIFIED`.

**Provenance — what must never be claimed about this decision:**

- ❌ "Controlled v1.0 no longer needs security gates." -- false; `AISEC-7`, the
  Type & Schema Boundary Audit, applicable release-blocker dispositions and the
  applicable `SADR-11` dossier remain mandatory.
- ❌ "`MEM`/`RAG`/`LEARN` were cancelled or reordered internally." -- false;
  they are deferred to the Full Autonomy Program with their order unchanged.
- ❌ "Earlier §7 decisions or closure evidence already certified this
  sequence." -- false; they record the sequence in force when they were made.
- ✅ The owner decided the first product release is Controlled v1.0, placed
  before `MEM`/`RAG`/`LEARN`; the Issue #221 ROADMAP sync recorded that
  decision and implemented nothing.

## 8. Current critical path

**Scope:** The diagram below shows the Controlled-v1/R1 path. Since
2026-11-24 (`OD-R1-ACCELERATION-1`), R1 is the primary delivery priority and
TPR is SUSPENDED / NOT RELEASED; see the
[current §3 delivery priority](#current-po-approved-delivery-priority--controlled-agent-r1-tpr-suspended).
The Release Contract acceptance criteria are recorded in
[`docs/controlled-v1-release-contract-v1.md`](docs/controlled-v1-release-contract-v1.md).
That document is the recovered working normative baseline, PO-confirmed on
2026-11-24. Stage 5 implementation remains NOT AUTHORIZED, and
`qa-agent execute` remains DISABLED. Before 2026-11-24, the historical §3 TPR
overlay placed the bounded TPR before Stage 5 and the R1 release gates.

```text
CRW1-A (COMPLETE_ON_MAIN)  →  CRW1-B (COMPLETE_ON_MAIN)  →  CRW1-C (COMPLETE_ON_MAIN)
  →  {  CRW1-D / B-3 (COMPLETE_ON_MAIN / CLOSED_ON_MAIN),
         CRW2-A2 / A-2 (COMPLETE_ON_MAIN / CLOSED_ON_MAIN),
         CRW2-B1 / B-1 (COMPLETE_ON_MAIN / CLOSED_ON_MAIN),
         CRW2-B4 / B-4 (COMPLETE_ON_MAIN / CLOSED_ON_MAIN),
         CRW2-B6 / B-6 (COMPLETE_ON_MAIN / CLOSED_ON_MAIN)  }  (PARALLEL ORIGINAL SET)
  →  CONFORMANCE-INTEGRATION-CHECK (PASS)
  →  Architecture Conformance Gate (COMPLETE_ON_MAIN)
       [A-3 CLOSED_ON_MAIN; A-1 CLOSED_ON_MAIN; D-2 CLOSED_ON_MAIN]
  →  AISEC-1 (COMPLETE_ON_MAIN)  →  AISEC-2 (COMPLETE_ON_MAIN)  →  AISEC-3 (COMPLETE_ON_MAIN)
  →  GOV-AUTO-1 (COMPLETE_ON_MAIN; Waves 0-5 and canonical closure PR #210
       MERGED + POST-MERGE CERTIFIED; see §8 Wave 5 evidence)
  →  AISEC-4 (COMPLETE_ON_MAIN)
  →  AISEC-5 (COMPLETE_ON_MAIN)
  →  AISEC-6 (COMPLETE_ON_MAIN; research/design)
  →  OD-CONTROLLED-V1-RELEASE-MODEL / PR #220 (MERGED / POST-MERGE CERTIFIED)
  →  Issue #221 Controlled-v1 ROADMAP sync (CLOSED / COMPLETED)
  →  AISEC-7 (COMPLETE_ON_MAIN; PR #224)
  →  Type & Schema Boundary Audit (COMPLETE_ON_MAIN; PR #227;
       MERGED + POST-MERGE CERTIFIED; distinct Controlled-v1 gate)
  →  applicable Controlled-v1 release blockers / required remediations
       step 1: TSB-F01 + TSB-F03 (COMPLETE_ON_MAIN / CLOSED; PR #230;
         MERGED + POST-MERGE CERTIFIED)
       step 2: TSB-F05 (COMPLETE_ON_MAIN / CLOSED; design PR #232,
         implementation PR #233; MERGED + POST-MERGE CERTIFIED)
       step 3: TSB-F06 + ADV-01 (COMPLETE_ON_MAIN / CLOSED; PR #235;
         MERGED + POST-MERGE CERTIFIED; ADV-01 SATISFIED WITH TSB-F06)
       TSB-F02 (OPEN / LOW / CONDITIONAL — only if a dependent supported
         consumer is introduced; condition not currently triggered)
       step 5: TSB-F04 + TSB-F07 + XI-01 + XI-02 (COMPLETE_ON_MAIN / CLOSED /
         REMEDIATED; design PR #237, implementation PR #238;
         MERGED + POST-MERGE CERTIFIED)
  →  Controlled-v1 Stage 4A implementation (COMPLETE_ON_MAIN / POST-MERGE CERTIFIED)
  →  Controlled-v1 Stage 4B activation
       (COMPLETE_ON_MAIN / POST-MERGE CERTIFIED)
  →  OD-06 execution design (COMPLETE_ON_MAIN / POST-MERGE CERTIFIED; PR #254)
  →  Controlled-v1 Stage 5 — execute (READY / NOT AUTHORIZED)
  →  remaining Controlled-v1 productization stages as already designed
  →  qa-agent-demo external E2E validation (NOT_STARTED)
  →  QA AI Agent v1.0 Controlled Agent Release (NOT APPROVED;
       separate PO release grant required)
  →  MEM-1 .. MEM-6   (NOT ACTIVATED)
  →  RAG-1 .. RAG-12   (NOT ACTIVATED)
  →  MEM-7 .. MEM-9   (NOT ACTIVATED)
  →  LEARN-1 .. LEARN-9   (NOT ACTIVATED)
  →  Full Project Strict Audit
  →  Full-Autonomy productization / release
```

**Controlled-v1/R1 sequence as recorded at the historical OD-RATE-1 FT0 ROADMAP-only closure sync.** Per
the [Controlled v1
decision](#subsequent-owner-decision--controlled-v1-two-stage-release-model)
recorded in §7, the QA AI Agent v1.0 Controlled Agent Release precedes
`MEM`/`RAG`/`LEARN`, whose internal order is unchanged. Issue #221 is closed /
completed, `AISEC-7` is `COMPLETE_ON_MAIN` (see [AISEC-7 closure
evidence](#aisec-7-closure-evidence)) and Issue #222 is closed / completed. The
Type & Schema Boundary Audit is `COMPLETE_ON_MAIN` (PR #227; see [Type & Schema
Boundary Audit closure evidence](#type--schema-boundary-audit-closure-evidence));
its canonical closure sync merged via PR #228 and Issue #226 is closed /
completed. The first applicable Controlled-v1 release-blocker remediation step,
`TSB-F01` + `TSB-F03`, is merged and post-merge certified (PR #230; see
[TSB-F01 + TSB-F03 remediation closure
evidence](#tsb-f01--tsb-f03-remediation-closure-evidence)); both findings are
`CLOSED_ON_MAIN / REMEDIATED`, and their canonical closure sync merged via
PR #231. The second step, `TSB-F05`, completed its architecture decision (design
PR #232, merged) and its implementation, which is merged and post-merge certified
(PR #233; see [TSB-F05 remediation closure
evidence](#tsb-f05-remediation-closure-evidence)); `TSB-F05` is
`CLOSED_ON_MAIN / REMEDIATED`, and its canonical closure sync merged via
PR #234. The third step, `TSB-F06` + `ADV-01`, is merged and post-merge
certified (PR #235; see [TSB-F06 + ADV-01 remediation closure
evidence](#tsb-f06--adv-01-remediation-closure-evidence)); `TSB-F06` is
`CLOSED_ON_MAIN / REMEDIATED` and `ADV-01` is satisfied with it (not a separate
audit finding), and its canonical closure sync merged via PR #236. The fourth
step, `TSB-F02`, applies only if a dependent supported consumer is introduced;
that condition is not currently triggered (see [TSB-F02 conditional-trigger
check](#tsb-f02-conditional-trigger-check-at-the-tsb-f06-closure-sync) and its
[re-check at this closure
sync](#tsb-f02-conditional-trigger-re-check-at-the-triage-boundary-closure-sync)),
so `TSB-F02` remains `OPEN / LOW / CONDITIONAL`. The fifth step, `TSB-F04` +
`TSB-F07` + `XI-01` + `XI-02`, completed its architecture decision (design
PR #237, merged) and its implementation, which is merged and post-merge certified
(PR #238; see [TSB-F04 + TSB-F07 + XI-01 + XI-02 remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence)); each
of `TSB-F04`, `TSB-F07`, `XI-01` and `XI-02` is separately `CLOSED_ON_MAIN /
REMEDIATED`. Controlled-v1 productization stages 1–3 are `COMPLETE_ON_MAIN`;
Stage 4 design is `APPROVED / MERGED / POST-MERGE CERTIFIED` (see the
[current certification record](#controlled-v1-stage-4-design-certification-and-current-productization-state)
below). Stage 4A implementation is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`
(PR #247). Stage 4B activation is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`
(PR #249); its canonical closure sync merged via PR #253. OD-06 (the
Controlled-v1 execution design) is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`
(PR #254; see the [OD-06 certification
record](#od-06-execution-design-certification-record) below). The OD-06 documentation-only canonical closure sync itself merged via PR
[#255](https://github.com/TarasovArtem/qa-ai-agent/pull/255) and was certified on
`52e23acf0f7e5d2f7fce2b406a27de51ae1af68c` through fresh push-event
[CI 38691690831](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/38691690831).
The **OD-RATE-1 FT0 ROADMAP-only closure sync** (PR #260) is
`MERGED / POST-MERGE CERTIFIED`, with independent exact-head `LIGHT` review,
separate PO merge authorization, STANDARD_TWO_PARENT merge and fresh automatic
push-event CI 39957638452 (7/7 success) on `fd11db77df0c2fa3e71ffd6c5225a8e345d053c9`. No new engineering
stream is authorized. Stage 5 (`execute`) is
`READY / NOT AUTHORIZED`; `execute` remains disabled and no next engineering
stage is authorized. Later productization stages retain their designed order,
followed by `qa-agent-demo` (`NOT_STARTED`) and Controlled Release
(`NOT APPROVED`). If a dependent supported consumer of the
`TSB-F02` approval gates is later introduced (including by Controlled-v1
productization), `TSB-F02` becomes a release blocker / implementation required
under its owner disposition. `TSB-F02 TRIGGER = FALSE`; this sync records
the existing OD-04 owner acceptance of clauses 1–23 and R-1..R-5, without
closing AT-07/TB-01 or any FUTURE review guard. It starts no implementation,
closes, waives or re-rates no security finding, does not activate any
`MEM`/`RAG`/`LEARN` stage and does not approve Controlled Release (`NOT
APPROVED`). The steps after `AISEC-6` are strictly serial under `WIP = 1`.

### OD-RATE-1 FT0 SEC-C1 certified security slice

`OD-RATE-1 FT0` (the independently reviewed parent IPC disconnect security
exception) is **`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`**. This is a narrow
implementation result, **not** approval or completion of the full Hybrid
Provider Governor design, FT1, or any Controlled-v1 execute/release capability.

- Implementation [PR #259](https://github.com/TarasovArtem/qa-ai-agent/pull/259):
  `MERGED` 2026-10-23; four linear implementation/corrective commits, nine changed files.
- Independent exact-head `HEAVY` review `OD-RATE-1-FT0-C2-D1-R1`: `APPROVED`
  for HEAD `8f4af624e47293e147daad319dd2c01dbd087b1f`, TREE
  `a5231b3d432b9568908c8cc4c8dd194c806ecd54`;
  `FT0-R2-M01 RESOLVED`, `FT0-R2-M02 RESOLVED / PRESERVED`,
  `FT0-C2-D1 RESOLVED`, zero confirmed new production defects.
  Original reviewer report/evidence verified for byte/manifest integrity in
  the PO conversation; not cryptographically signed or deposited in GitHub.
- Pre-merge [CI 39921597780](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/39921597780):
  `pull_request`, exact reviewed HEAD, 7/7 jobs `success`.
- `STANDARD_TWO_PARENT` merge SHA `742ba32baa64a7fccf5f0af642c89cfdf10295e1`,
  TREE `a5231b3d432b9568908c8cc4c8dd194c806ecd54`.
  Parent 1: `52e23acf0f7e5d2f7fce2b406a27de51ae1af68c`.
  Parent 2: `8f4af624e47293e147daad319dd2c01dbd087b1f`.
- Fresh automatic [post-merge CI 39930474587](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/39930474587):
  event `push`, `main`, exact merge SHA, attempt 1,
  `completed / success`, **7/7 jobs PASS**.
- Preserved uncertainty: Windows `EPERM` `UNVERIFIED`, no waiver or
  `RESOLVED` claim; two synthetic event-order observations `UNVERIFIED`
  under native process lifecycle, not confirmed production defects.
  Linux Stage 4B `REVIEWER_IDENTITY_UNAVAILABLE` independently
  `PRE-EXISTING`. The reviewer Linux full unit suite was not
  a clean PASS; setup-related failures were separately rerun and the
  post-merge exact-SHA GitHub CI passed.
- FT0 ROADMAP-only closure [PR #260](https://github.com/TarasovArtem/qa-ai-agent/pull/260):
  independently reviewed HEAD `78536948b3b9e00e73eed3bffb26a7af4a213b8f`
  (`LIGHT` R5 APPROVED); merge `fd11db77df0c2fa3e71ffd6c5225a8e345d053c9` (STANDARD_TWO_PARENT;
  parents `742ba32baa64a7fccf5f0af642c89cfdf10295e1` and
  `78536948b3b9e00e73eed3bffb26a7af4a213b8f`).
  Automatic `push` CI [39957638452](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/39957638452)
  on `main`, attempt 1, completed / success, 7/7 jobs.
- [Issue #258](https://github.com/TarasovArtem/qa-ai-agent/issues/258) remains
  `OPEN`: a **separate** OD-RATE-1-C2-R2 design/provenance disposition issue,
  not an FT0 implementation issue. Open PD-R1/R4/R7/R9/R11/R12 policy
  decisions are not inferred resolved, waived or implemented here.
- No new engineering stream, FT1 start, public governor contract, rate/token
  budget policy, Stage 5 activation, release authorization or lifecycle
  closure of unrelated issues follows from this FT0 certification.

This ROADMAP-only truth-sync completed its separate **LIGHT review lifecycle**:
PR #260 was independently exact-head approved (R5), separately PO merge-authorized,
merged `STANDARD_TWO_PARENT` and post-merge certified by automatic `push` CI.
PR #259 implementation remains a separate historical certification gate.

### OD-06 execution design certification record

```text
OD-06 — Controlled-v1 execution design:       COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
Certified contract:                           docs/controlled-v1-execution-contract-v1.md
Design PR:                                    #254
Reviewed HEAD:                                d6fb535639b004e661c2b5aa2576476a12d9baa7
Reviewed TREE:                                4d7daaa2fbdcb29466f780683d85c1761965c101
Merge SHA / certified main:                   22ceb0682f9b56c2fbefdbad35273b7c21225d89
Merge TREE:                                   4d7daaa2fbdcb29466f780683d85c1761965c101
Topology:                                     STANDARD_TWO_PARENT
Parents:                                      126d105841cf404c92752ae54bb616ed710d7f53
                                              d6fb535639b004e661c2b5aa2576476a12d9baa7
Post-merge CI:                                38592925997 / push / completed / success / 7/7 jobs
Architecture (independent HEAVY):             APPROVED — 0 MAJOR / 0 MINOR
Security (independent HEAVY):                 APPROVED — 0 CRITICAL / 0 HIGH / 0 MEDIUM
Carried Security debt:                        7 LOW + 5 INFO — OPEN / PRESERVED
                                              (Stage 5 implementation / qualification /
                                              adversarial-test inputs)
Security boundary:                            process-lifecycle containment only
Stage 5 — execute:                            READY / NOT AUTHORIZED
RELEASE_CAPABILITIES.execute:                 disabled
TSB-F02:                                      OPEN / LOW / CONDITIONAL
TSB-F02 current trigger:                      FALSE
TSB-F02 proposed execute trigger:             FALSE
qa-agent-demo:                                NOT_STARTED
Controlled Release:                           NOT APPROVED
```

OD-06 provides **process-lifecycle containment only**. It does not provide
filesystem sandboxing, network isolation, secret isolation, same-account
isolation, or hostile/malicious-test sandbox isolation beyond that explicitly
defined containment. The final Security review's 7 LOW and 5 INFO findings are
not closed, waived or re-rated. Design certification activates nothing:
`qa-agent execute` remains a fixed release refusal until Stage 5 implementation,
qualification and activation are separately authorized and completed. R-1..R-5
remain accepted, `AT-07/TB-01` remains residual and the FUTURE review guards
remain open.

**Historical OD-06 canonical closure record (at PR #255 preparation).** The
OD-06 documentation-only sync was authorized under
`OD-CONTROLLED-V1-OD-06-CANONICAL-CLOSURE — APPROVED` and
`OD-CONTROLLED-V1-OD-06-CANONICAL-CLOSURE-C1-SCOPE — APPROVED`, review class
`LIGHT`. At that historical preparation point, its merge was
`NOT AUTHORIZED` pending independent exact-head LIGHT review and separate
PO merge authorization. **That restriction is no longer an active gate:**
OD-06 closure [PR #255](https://github.com/TarasovArtem/qa-ai-agent/pull/255)
subsequently merged via `STANDARD_TWO_PARENT` commit
`52e23acf0f7e5d2f7fce2b406a27de51ae1af68c` and passed fresh
[push-event CI 38691690831](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/38691690831)
on that exact SHA (7/7 SUCCESS). Thus OD-06 canonical closure is completed
on `main`, not pending. The **separate OD-RATE-1 FT0 ROADMAP-only closure
PR #260** completed independent exact-head LIGHT review, separate PO merge
authorization, `STANDARD_TWO_PARENT` merge (`fd11db77df0c2fa3e71ffd6c5225a8e345d053c9`) and
fresh automatic push CI 39957638452 (7/7 success). Neither OD-06
closure nor FT0 documentation synchronization implements or activates Stage 5
or grants Controlled Release approval.

### Controlled-v1 Stage 4 design certification and current productization state

```text
Controlled-v1 productization:
  Stage 1 — CLI/config shell:                  COMPLETE_ON_MAIN
  Stage 2 — triage:                            COMPLETE_ON_MAIN
  Stage 3 — design/plan/generate/review show:   COMPLETE_ON_MAIN
  Stage 3 merge/certified baseline:            45ed5b87d7a8de56e80f4bd53e8cd50f9d94c6ee
  Stage 4 — human approval + apply:
    design:                                   APPROVED / MERGED / POST-MERGE CERTIFIED
    Stage 4A implementation:                   COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
    Stage 4B activation:                       COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
  OD-06 — execution design:                    COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
  Stage 5 — execute:                           READY / NOT AUTHORIZED

Stage 4A implementation PR:                    #247
Stage 4A reviewed HEAD:                        bf340941d09b25a89090d82f8de04d6a34a99874
Stage 4A reviewed TREE:                        6b56c7796c0475422186f0ff1fdf95d4499f58bf
Stage 4A merge SHA / certified main:           c3fd4434d4ab55b3f9f5169df23cc2f9424fb700
Stage 4A merge TREE:                           6b56c7796c0475422186f0ff1fdf95d4499f58bf
Stage 4A topology:                             STANDARD_TWO_PARENT
Stage 4A parents:                              606631c343a2f823a23000e2b1d52cfd3998690c
                                              bf340941d09b25a89090d82f8de04d6a34a99874
Stage 4A fresh push CI on exact merge:         38369860791 / completed / SUCCESS
                                              38369861016 / completed / SUCCESS
Stage 4B implementation PR:                    #249
Stage 4B reviewed HEAD:                        5a0b0ccc9d58b4a0ac3e2e54ef3e78b1bc46a226
Stage 4B reviewed / merge TREE:                9ec9967b9ac4ba71154544afb5a3f586c86cd354
Stage 4B merge SHA / certified main:           2c666e1261df747eb8ca4ce8d33870c8d47404f4
Stage 4B topology:                             STANDARD_TWO_PARENT
Stage 4B parents:                              e7e1f63541dfa938bf88f15f70fcf1c136ef1d9f
                                              5a0b0ccc9d58b4a0ac3e2e54ef3e78b1bc46a226
Stage 4B fresh push CI on exact main merge:    38397805024 / completed / success
RELEASE_CAPABILITIES.reviewRecord:             enabled (validated target config opt-in required)
RELEASE_CAPABILITIES.apply:                    enabled (validated target config opt-in required)
RELEASE_CAPABILITIES.execute:                  disabled

OD-CONTROLLED-V1-STAGE-4-OD-04 — APPROVED
Architecture C5:                              APPROVED
Security C5:                                  APPROVED
Owner clauses 1–23:                           ACCEPTED
R-1..R-5:                                     ACCEPTED
AT-07/TB-01:                                  RESIDUAL
Design PR:                                    #245
Reviewed HEAD:                                864009c7c3e8256e6ca7df934fe5986d74c726da
Reviewed TREE:                                78d8bfda920b3de6489b777149668709b2ec464d
Merge:                                        f8036ad95e9e8acd655d01950060550d71595d81
Merge TREE:                                   78d8bfda920b3de6489b777149668709b2ec464d
Topology:                                     STANDARD_TWO_PARENT
Parents:                                      45ed5b87d7a8de56e80f4bd53e8cd50f9d94c6ee
                                              864009c7c3e8256e6ca7df934fe5986d74c726da
Post-merge CI:                                #650 / 38165314497 / push / SUCCESS
FUTURE_REVIEW_PRESENTATION_BINDING_GUARD:       OPEN
FUTURE_REVIEWER_IDENTITY_PROVENANCE_GUARD:      OPEN
FUTURE_HUMAN_DECISION_PROVENANCE_GUARD:         OPEN
TSB-F02:                                      OPEN / LOW / CONDITIONAL
TSB-F02 TRIGGER:                              FALSE
OD-06:                                        COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
                                              (PR #254; NOT ENTERED at Stage 4B certification)
Stage 5:                                      READY / NOT AUTHORIZED
qa-agent-demo:                                NOT_STARTED
Controlled Release:                           NOT APPROVED
```

The approved design contract is
[docs/controlled-v1-approval-apply-contract-v1.md](docs/controlled-v1-approval-apply-contract-v1.md).
Design approval and owner acceptance do not implement Stage 4 or close the
three FUTURE review guards. Stage 4B activation is certified on main;
separate authorized guard closure remains required. `qa-agent review record`
and `qa-agent apply` are release-enabled, subject to target-owned validated
config opt-in and all existing gates; `execute` remains disabled.
The activated apply CLI delegates only to #23F, which independently rechecks
each approved target before mutation. Review recording reaches neither approval
gate, and the public API exports neither gate. The activation therefore does
not introduce a consumer dependent on the weak gate alone; the conditional
`TSB-F02` trigger remains false.
`TSB-F02` is not closed, waived, re-rated or risk-accepted.

Stage 4A closure evidence: implementation
[PR #247](https://github.com/TarasovArtem/qa-ai-agent/pull/247), fresh main/push CI
[38369860791](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/38369860791)
and [38369861016](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/38369861016).
Both runs succeeded on the exact Stage 4A merge SHA above; the merge TREE
equals the reviewed implementation TREE.

Stage 4B implementation [PR #249](https://github.com/TarasovArtem/qa-ai-agent/pull/249)
is **COMPLETE_ON_MAIN / POST-MERGE CERTIFIED**: reviewed HEAD
`5a0b0ccc9d58b4a0ac3e2e54ef3e78b1bc46a226`, reviewed / merge TREE
`9ec9967b9ac4ba71154544afb5a3f586c86cd354`; merge SHA
`2c666e1261df747eb8ca4ce8d33870c8d47404f4`, topology `STANDARD_TWO_PARENT`.
Parents: `e7e1f63541dfa938bf88f15f70fcf1c136ef1d9f` and
`5a0b0ccc9d58b4a0ac3e2e54ef3e78b1bc46a226`.
Fresh post-merge [push CI 38397805024](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/38397805024):
`event=push`, `branch=main`, `head_sha=2c666e1261df747eb8ca4ce8d33870c8d47404f4`,
**completed / success**. This is post-merge certification, separate from PR-head CI.

The Stage 4B canonical closure sync used
`OD-CONTROLLED-V1-STAGE-4B-CANONICAL-CLOSURE — APPROVED`, review class `LIGHT`,
and merged via PR #253 (historical). It recorded already-certified Stage 4B
completion; at that time OD-06 had not been entered.

This is the canonical future sequence following the [subsequent owner
decisions](#7-owner-phase-order-decision) recorded in §7. `CRW1-D`,
`CRW2-A2`, `CRW2-B1`, `CRW2-B4`, and `CRW2-B6` were the original five
parallel-authorized tracks in `{ }` — none a serial predecessor to the
other — and all
five remain shown inside that same group, now annotated `COMPLETE_ON_MAIN`
/ `CLOSED_ON_MAIN`: they merely happened to close first, second, third,
fourth, and fifth,
per their own closure evidence ([`CRW1-D`](#crw1-d-closure-evidence),
[`CRW2-A2`](#crw2-a2-closure-evidence),
[`CRW2-B1`](#crw2-b1-closure-evidence),
[`CRW2-B4`](#crw2-b4-closure-evidence),
[`CRW2-B6`](#crw2-b6-closure-evidence)) below; none of those closures
**unlocked or gated** any other — each track's authorization came
from the owner's parallelization decision itself (§7), not from any other
track finishing. This
representation matches §6's own diagram, which has shown all five inside
the same parallel group throughout. This replaces the previously
strictly-serial `CRW1-D → CRW2`
framing — and must not be misread as reconstructing it: there is still no
serial arrow among any of the five.
`CONFORMANCE-INTEGRATION-CHECK` was a mandatory synchronization barrier, not
an optional formality: the Architecture Conformance Gate never becomes
`READY` merely because all five findings closed — it required `B-3`,
`A-2`, `B-1`, `B-4`, and `B-6` all `CLOSED_ON_MAIN` (all five now are —
five satisfied conditions, the full original-five predicate) **plus** a
passing
integration check. Both conditions held: the integration check ran
read-only against `main` at that time and returned `PASS` (see
[integration evidence](#conformance-integration-check-evidence) in §8
above), so the Gate became `READY`. `READY` was eligibility, not
activation; at the integration-to-Gate transition, Gate execution had started
and the Gate was then `ACTIVE` (`ACG-A3` / `A-3` `CLOSED_ON_MAIN` — see [closure
evidence](#acg-a3-closure-evidence) below). At that transition, nothing from
`AISEC` onward was active, except the narrow,
explicitly-provisional early-research exception also recorded in §7 (early
`AISEC-1`/`AISEC-2`/`AISEC-6`/`MEM-1`/`MEM-2` research, off-`main`, not
merge-authorized before the Gate). Neither Gate readiness nor the start of
Gate execution changes this —
mainline `AISEC`/`MEM`/`RAG`/`LEARN` remain gated on the Gate's own
closure, not merely its readiness or the start of its execution. See
[§10](#10-mem--agentic-memory-foundation)
for the `MEM`/`RAG`/`LEARN` stage detail and why `RAG` sits between
`MEM-6` and `MEM-7`. The preceding transition rules are historical: the Gate,
`AISEC-1`-`AISEC-6` and `GOV-AUTO-1` have since completed (`AISEC-4`-`AISEC-6`
for research/design), and so have `AISEC-7` (see [AISEC-7 closure
evidence](#aisec-7-closure-evidence)) and the Type & Schema Boundary Audit (see
[closure evidence](#type--schema-boundary-audit-closure-evidence)). Within
applicable Controlled-v1 release blockers / required remediations, `TSB-F01` +
`TSB-F03` are `COMPLETE_ON_MAIN / CLOSED` (PR #230), `TSB-F05` is
`COMPLETE_ON_MAIN / CLOSED` (PR #233), `TSB-F06` + `ADV-01` is
`COMPLETE_ON_MAIN / CLOSED` (PR #235), `TSB-F02` remains conditional (trigger
not currently met), `TSB-F04` + `TSB-F07` + `XI-01` + `XI-02` is
`COMPLETE_ON_MAIN / CLOSED` (PR #238). Controlled-v1 stages 1–3 are
`COMPLETE_ON_MAIN`, Stage 4 design is `APPROVED / MERGED / POST-MERGE CERTIFIED`,
Stage 4A implementation is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`, and
Stage 4B is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`; this sync activates nothing.

**Slice lifecycle status semantics.** This project's governance already
defines a slice's lifecycle as: implementation → independent exact-head
review → merge → post-merge truth proof. A slice is **ACTIVE** from the
start of implementation until its post-merge truth proof completes. This
definition is stated once, here, and governs the status line below — so that
line does not need to be rewritten merely because a PR opens, is reviewed,
or merges.

**Gate-level status.** The same definition applies to the Architecture
Conformance Gate as a whole: it became **`ACTIVE`** when its first owned
implementation slice (`ACG-A3`) began, and remains `ACTIVE` until every
finding it owns (`A-1`, `A-3`, `D-2`) is closed and certified. `IN_EXECUTION`
is used alongside `ACTIVE` for the Gate only as a plain descriptor that
Gate execution has started; it is not a separate lifecycle status. All
three owned findings are now closed and certified, and an independent
Gate-level closure certification approved closure; per this same
definition the Gate has exited `ACTIVE` — see [Gate closure
evidence](#architecture-conformance-gate-closure-evidence) below.

**`CRW1-A` — `COMPLETE_ON_MAIN`.** Its post-merge truth proof passed (see
[closure evidence](#crw1-a-closure-evidence) below); per the lifecycle
definition above, this slice exited `ACTIVE` when that proof completed.

**`CRW1-B` — `COMPLETE_ON_MAIN`.** Its post-merge truth proof passed (see
[closure evidence](#crw1-b-closure-evidence) below); per the lifecycle
definition above, this slice exited `ACTIVE` when that proof completed.
`CRW1-B` closed `B-5` — Node 22 is now a fail-closed repository runtime
contract (`.nvmrc`, `.npmrc` `engine-strict=true`, and the full CI Node
inventory), independently verified.

**`CRW1-C` — `COMPLETE_ON_MAIN`.** Its post-merge truth proof passed (see
[closure evidence](#crw1-c-closure-evidence) below); per the lifecycle
definition above, this slice exited `ACTIVE` when that proof completed.
`CRW1-C` closed `B-2` — repository governance metadata is now in place: a
durable PR template, bug-report and feature-request issue forms, and
issue-template configuration (`.github/pull_request_template.md`,
`.github/ISSUE_TEMPLATE/`), including a security-reporting boundary that
accurately reflects the absence of a private vulnerability-reporting
channel. `CODEOWNERS` remains intentionally omitted — this is a
solo-maintainer repository (one collaborator with admin access; branch
protection's `require_code_owner_reviews` and
`required_approving_review_count` are both unset), matching README's own
already-documented solo-maintainer governance profile (`SG1`); revisit if
multiple maintainers, distinct ownership domains, or code-owner review
enforcement are ever introduced.

**`CRW1-D` — `COMPLETE_ON_MAIN`.** Its post-merge truth proof passed (see
[closure evidence](#crw1-d-closure-evidence) below); per the lifecycle
definition above, this slice exited `ACTIVE` when that proof completed.
`CRW1-D` closed `B-3` — ongoing supply-chain monitoring (Dependabot,
dependency-review, and an identity-aware scheduled/PR/push audit-drift
check) is now versioned and operational on `main`; this records the
already-certified implementation closure, not a re-assertion of the
technical review itself. `CRW1-D` was the first of the five
parallel-authorized tracks (§6) to close.

**`CRW2-A2` — `COMPLETE_ON_MAIN`.** Its post-merge truth proof passed (see
[closure evidence](#crw2-a2-closure-evidence) below); per the lifecycle
definition above, this slice exited `ACTIVE` when that proof completed.
`CRW2-A2` closed `A-2` — the evaluation/regression merge-blocking policy is
now formally specified
([`docs/evaluation-execution-policy-v1.md`](docs/evaluation-execution-policy-v1.md))
and enforced by a single runtime authority
(`scripts/ai/evaluation/execution-policy.js`): `v1`-`v5` are `INFORMATIONAL`,
`v6` is `STRICT` — this records the already-certified implementation
closure, not a re-assertion of the technical review itself. `CRW2-A2` was
the second of the five parallel-authorized tracks (§6) to close.

**`CRW2-B1` — `COMPLETE_ON_MAIN`.** Its post-merge truth proof passed (see
[closure evidence](#crw2-b1-closure-evidence) below); per the lifecycle
definition above, this slice exited `ACTIVE` when that proof completed.
`CRW2-B1` closed `B-1` — a versioned, durable, machine-readable branch
inventory/classification authority now exists
([`docs/branch-inventory-v1.md`](docs/branch-inventory-v1.md),
[`scripts/diagnostics/branch-inventory.js`](scripts/diagnostics/branch-inventory.js)):
one named long-lived branch (`main`) plus thirteen evidenced transient/
automation classes, fail-closed manifest validation, and fail-closed branch
classification (an unrecognized branch is `UNKNOWN`, a malformed manifest
is `INVALID_MANIFEST` — neither ever silently resolves to a privileged
classification) — this records the already-certified implementation
closure, not a re-assertion of the technical review itself. `CRW2-B1` was
the third of the five parallel-authorized tracks (§6) to close.

**`CRW2-B4` — `COMPLETE_ON_MAIN`.** Its post-merge truth proof passed (see
[closure evidence](#crw2-b4-closure-evidence) below); per the lifecycle
definition above, this slice exited `ACTIVE` when that proof completed.
`CRW2-B4` closed `B-4` — the external installation proof's shared `npm
pack`/`npm install` fixture now builds inside one explicit, first-run
bootstrap test instead of a `before()` hook: a required-fixture failure
still fails closed (non-zero exit, no dependent `PASS`, no dependent
`SKIP`) but now surfaces its root cause exactly once instead of duplicating
the identical raw error across all fourteen dependent tests — this records
the already-certified implementation closure, not a re-assertion of the
technical review itself. `CRW2-B4` was the fourth of the five
parallel-authorized tracks (§6) to close.

**`CRW2-B6` — `COMPLETE_ON_MAIN`.** Its post-merge truth proof passed (see
[closure evidence](#crw2-b6-closure-evidence) below); per the lifecycle
definition above, this slice exited `ACTIVE` when that proof completed.
`CRW2-B6` closed `B-6` — a durable, versioned governance/process
knowledge catalog (`docs/governance-process-v1.md` at B-6 closure — since
superseded by `v2`, then `v3`; current authority:
[`docs/governance-process-v3.md`](docs/governance-process-v3.md)) now exists: it
indexes the existing versioned contracts by subject/version/authority,
states an explicit subject-scoped authority hierarchy, and records — for
the first time durably — the independent-review requirement and the
self-approval/self-merge/self-closure prohibition, an atomic
version-transition model with deterministic pre-/post-merge authority
and no "newest wins" heuristic, and a fail-closed conflict-handling rule
— this records the already-certified implementation closure, not a
re-assertion of the technical review itself. `CRW2-B6` was the fifth and
final of the five parallel-authorized tracks (§6) to close.

**All five original parallel-authorized tracks are now `COMPLETE_ON_MAIN`
/ `CLOSED_ON_MAIN`** — none remains `READY` or `ACTIVE`. `CONFORMANCE-
INTEGRATION-CHECK` (§6) has now **passed** — all five of its required
inputs (`B-3`, `A-2`, `B-1`, `B-4`, `B-6`) are `CLOSED_ON_MAIN` and the
check itself found zero actual defects on the combined current-`main`
state; see [integration evidence](#conformance-integration-check-evidence)
above for what it checked and its durable result. The Architecture
Conformance Gate therefore became **`READY`** (eligibility, not
activation) — and Gate **execution** has since **started**.

**Architecture Conformance Gate — `COMPLETE_ON_MAIN`.** Its first
owned finding, `A-3`, is `CLOSED_ON_MAIN` via `ACG-A3` (PR #171; see
[ACG-A3 closure evidence](#acg-a3-closure-evidence) below) — the first
Gate-owned finding to close — its second, `A-1`, is `CLOSED_ON_MAIN`
via `ACG-A1` (PR #173; see [ACG-A1 closure
evidence](#acg-a1-closure-evidence) below), and its third, `D-2`, is now
also `CLOSED_ON_MAIN` via `ACG-D2` (PR #175; see [ACG-D2 closure
evidence](#acg-d2-closure-evidence) below): the repository no longer
contains `scripts/ai/test-design/` — it was renamed to
`scripts/ai/generative-test-design/`, removing the namespace collision
with the deterministic `scripts/ai/test-design.js`. All three Gate-owned
findings are now `CLOSED_ON_MAIN`. Gate closure was a distinct
certification step, addressed by a separate mission -- an independent
Gate-level closure certification (review-only, no repository diff)
approved closure, and this canonical sync records the result: the
Architecture Conformance Gate is `COMPLETE_ON_MAIN` (see [Gate closure
evidence](#architecture-conformance-gate-closure-evidence) below).
`AISEC-1` has since closed too (see [AISEC-1 closure
evidence](#aisec-1-closure-evidence) below), and so have `AISEC-2` (see
[AISEC-2 closure evidence](#aisec-2-closure-evidence) below) and `AISEC-3`
(see [AISEC-3 closure evidence](#aisec-3-closure-evidence) below); per
[§15](#15-final-target-state), `GOV-AUTO-1` (inserted before `AISEC-4`; see
[§6](#gov-auto-1--governance-pre-review-framework) and [§7](#7-owner-phase-order-decision)) was then the
roadmap-designated next active gate, with `AISEC-4` following it -- an
authorization-level designation only. Its design/reconciliation has since been
merged and post-merge certified (see [GOV-AUTO-1 design/reconciliation evidence](#gov-auto-1-designreconciliation-evidence)); the ROADMAP synchronization recording that
design has itself been reviewed under the required review lifecycle gate (review independence LIMITED -- same-session role separation), merged and post-merge certified (PR #186; see [GOV-AUTO-1 ROADMAP synchronization closure evidence](#gov-auto-1-roadmap-synchronization-closure-evidence)),
and Wave 0, Wave 1, Wave 2, Wave 3 and Wave 4 have since been merged and post-merge certified (PR #188, PR #190, PR #192, PR #194 and PR #196; see [GOV-AUTO-1 Wave 0 evidence](#gov-auto-1-wave-0-evidence), [GOV-AUTO-1 Wave 1 evidence](#gov-auto-1-wave-1-evidence), [GOV-AUTO-1 Wave 2 evidence](#gov-auto-1-wave-2-evidence), [GOV-AUTO-1 Wave 3 evidence](#gov-auto-1-wave-3-evidence) and [GOV-AUTO-1 Wave 4 evidence](#gov-auto-1-wave-4-evidence)), so `GOV-AUTO-1`
is `COMPLETE_ON_MAIN`: Wave 5 (`1G`) has also been merged and post-merge
certified (PR #208; see [Wave 5 closure evidence](#gov-auto-1-wave-5--stage-1g-closure-evidence)).
`AISEC-4` is `COMPLETE_ON_MAIN` for research/design (see
[closure evidence](#aisec-4-closure-evidence)); `AISEC-5` is also
`COMPLETE_ON_MAIN` for research/design (see [closure evidence](#aisec-5-closure-evidence)),
and so is `AISEC-6` (see [closure evidence](#aisec-6-closure-evidence)).
The Controlled v1 decision (PR #220) is merged and post-merge certified, and its
canonical ROADMAP synchronization (Issue #221) is closed / completed. `AISEC-7`
is `COMPLETE_ON_MAIN` (PR #224; see [AISEC-7 closure
evidence](#aisec-7-closure-evidence)). The Type & Schema Boundary Audit is
`COMPLETE_ON_MAIN` (PR #227; see [closure
evidence](#type--schema-boundary-audit-closure-evidence)). Of its findings,
`TSB-F01` and `TSB-F03` are `CLOSED_ON_MAIN / REMEDIATED` (PR #230; see
[TSB-F01 + TSB-F03 remediation closure
evidence](#tsb-f01--tsb-f03-remediation-closure-evidence)), `TSB-F05` is
`CLOSED_ON_MAIN / REMEDIATED` (PR #233; see [TSB-F05 remediation closure
evidence](#tsb-f05-remediation-closure-evidence)), `TSB-F06` is
`CLOSED_ON_MAIN / REMEDIATED` (PR #235, with `ADV-01` satisfied; see [TSB-F06 +
ADV-01 remediation closure
evidence](#tsb-f06--adv-01-remediation-closure-evidence)) and `TSB-F04` and
`TSB-F07` are `CLOSED_ON_MAIN / REMEDIATED` (PR #238; see [TSB-F04 + TSB-F07 +
XI-01 + XI-02 remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence));
`TSB-F02` remains `OPEN / LOW / CONDITIONAL` (closed/remediated 6 /
open/conditional 1). The separate `XI-01` and `XI-02` security findings are
also `CLOSED_ON_MAIN / REMEDIATED` (PR #238). Within applicable Controlled-v1
release blockers / required remediations, `TSB-F02`'s condition is not currently
triggered and Stage 4A implementation is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`.
Controlled-v1 Stage 4B activation is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`; OD-06 (execution design) is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED` and Stage 5 is
`READY / NOT AUTHORIZED`. Stages 1–3 are
`COMPLETE_ON_MAIN` and Stage 4 design is `APPROVED / MERGED / POST-MERGE CERTIFIED`
(see the [Controlled v1 decision](#subsequent-owner-decision--controlled-v1-two-stage-release-model)).
Controlled Release is `NOT APPROVED`. `D-1` and `D-3` remain `DEFERRED`. No
remediation, architecture decision, productization, `MEM`/`RAG`/`LEARN` or other
downstream execution is started or activated by this state.

Historical lower-level critical paths (`CS6`, `CS7`, "RTI implementation",
"RTI Integrated Audit READY") describe *past* states of this project and
remain accurate as history in README's own roadmap-by-roadmap record — they
are not the current critical path and must not be read as such.

### CRW1-A closure evidence

```text
PR:            #150
merge SHA:      f7b2647e388c3bc2ea90e1ba9f75d4fcc91234e9
approved HEAD:  85b79fa6744b6e7edf6a8ccc8800dd6529a15811
approved TREE:  99301251da8ffdf65040aeba89dc3abbf1b1a8e5
post-merge CI:  run 35103324158 — PASS (attempt 1: one known transient
                Firefox live-network poiTiles timeout, unrelated to this
                docs-only change — see README's #19.7F-B4B precedent;
                attempt 2: 7/7 success)

CRW1A-R01: CLOSED_ON_MAIN   CRW1A-R02: CLOSED_ON_MAIN
C-1: CLOSED_ON_MAIN   C-2: CLOSED_ON_MAIN   C-3: RECORDED_ON_MAIN
C-4: CLOSED_ON_MAIN   A-4: CLOSED_ON_MAIN
```

### CRW1-B closure evidence

```text
PR:            #152
merge SHA:      7039f9cb4e11332838eca4a03c5f87aaca089fd7
approved HEAD:  74e29e804cc3bc5baac13143183f9afe0622c652
approved TREE:  82b8f398b63d5ead920589f5e49538dba9bc940a
post-merge CI:  run 35144019276 — PASS (7/7, attempt 1, exact merge SHA)

Node contract:  package.json engines 22.x + .npmrc engine-strict=true +
                .nvmrc 22; unsupported Node24 fails closed (EBADENGINE);
                supported Node22 CI passes (unit 3951/3951/0/0, Linux)
Cypress:        container Node 22.21.0; installed/executed Cypress both
                15.21.1, no mismatch

CRW1B-R01: CLOSED_ON_MAIN
B-5: CLOSED_ON_MAIN
```

### CRW1-C closure evidence

```text
PR:            #154
merge SHA:      735d24bebe93ef8ac67219df0c759d46745109b8
approved HEAD:  70d6d13462c69cc086aa991fb4ce3b67294649f3
approved TREE:  334edcd5e51ed336efc92d2a720dd8528a1d6ff2
post-merge CI:  run 35219569594 — PASS (7/7, attempt 1, exact merge SHA)

Governance metadata: PR template (durable, no volatile CI/review/merge
                state); bug-report + feature-request issue forms
                (structurally valid, no fabricated labels/assignees);
                issue-template config (`blank_issues_enabled: true`, no
                fabricated contact links); security-reporting boundary
                explicit (public form prohibits suspected-vulnerability/
                sensitive-security disclosure, no private channel
                fabricated, SECURITY.md accurately described as
                architecture, not a reporting process)
CODEOWNERS:     INTENTIONALLY_OMITTED — solo-maintainer repository, no
                distinct ownership partition, no code-owner review
                enforcement; revisit if that changes

CRW1C-R01: CLOSED_ON_MAIN   CRW1C-R02: CLOSED_ON_MAIN
B-2: CLOSED_ON_MAIN
```

### CRW1-D closure evidence

```text
PR:             #157
merge SHA:      a0874ad2c2350e9ada3a7e81d81604a5c0683c13
approved HEAD:  048f1a6cd5614bf3576ade1c268e840d75dbd2dc
approved TREE:  012011f5aeb202032243163090bf7cb55888e797
post-merge CI:  run 35262739969 — PASS (7/7, attempt 1, exact merge SHA)
post-merge Supply-Chain Audit: run 35262739875 — PASS (audit-drift-check,
                attempt 1, exact merge SHA, event push)

Supply-chain monitoring: versioned and operational on `main` — Dependabot
                (`npm` + `github-actions` ecosystems, weekly), a
                dependency-review gate on manifest-changing PRs
                (`actions/dependency-review-action`, fails on `high`
                severity), and a scheduled/PR/push audit-drift check
                (`scripts/diagnostics/audit-drift-check.js`) with an
                identity-aware (package + GHSA advisory id, not aggregate
                count) accepted-advisory baseline and fail-closed
                PASS/VIOLATION/INFRA_ERROR semantics. This does not claim
                all supply-chain risk is eliminated: two high-severity
                advisories (`js-yaml`/`GHSA-2883-xcg3-v3hh`,
                `serialize-javascript`/`GHSA-5c6j-r48x-rmvq`) remain
                explicitly reviewed, reachability-analyzed accepted debt as
                of this closure — 0 new/unaccepted high or critical
                advisories at certification time.

CRW1D-R01: CLOSED_ON_MAIN   CRW1D-R02: CLOSED_ON_MAIN
CRW1D-R03: CLOSED           CRW1D-R04: CLOSED
B-3: CLOSED_ON_MAIN
```

### CRW2-A2 closure evidence

```text
PR:             #162
merge SHA:      d6c344c1e9ce9190c65a22867ae3da1e60f14926
approved HEAD:  c1148fb8d0fe1dbc27caf34d7d2664bf2d05181f
approved TREE:  7df6bd749a38e6851eb877c31e0c17475fa3fbe2
merge method:   standard two-parent (parent1 3fcfcecd8b407483a8786bcd49086a409aaae12e,
                parent2 c1148fb8d0fe1dbc27caf34d7d2664bf2d05181f)
post-merge CI:  run 35321066886 — PASS (7/7, attempt 1, exact merge SHA, event push)
post-merge QA Agent evaluation: PASS — all six versions confirmed live on
                main (v1-v5 Execution policy: INFORMATIONAL / Blocking
                decision: NON-BLOCKING; v6 Execution policy: STRICT), no
                continue-on-error/masking on any regression step.

Formal evaluation execution-policy decision: versioned and operational on
                `main` — a durable decision record
                (`docs/evaluation-execution-policy-v1.md`) plus a single
                runtime authority (`scripts/ai/evaluation/execution-policy.js`,
                `VERSION_POLICY` + `resolvePolicyForVersion()` +
                `resolveExitCode()`) fail-closed on any unrecognized
                version/status/policy. `v1`-`v5`: `INFORMATIONAL` (report
                `REGRESSED` truthfully, never block). `v6`: `STRICT` (only
                an exact match to its reviewed baseline exits 0). This does
                not change any version's actual CI-facing behavior — it
                formalizes and centralizes six previously scattered, implicit
                exit-code decisions. 253/253 evaluation tests pass. No
                public-API/package change (`npm pack --dry-run`: 80 files,
                shasum `6edcaeae3fae5bc280d90359a623c978c4c11d44`, unchanged).

CRW2A2-R01: CLOSED_ON_MAIN   CRW2A2-R02: CLOSED_ON_MAIN
CRW2A2-R03: CLOSED_ON_MAIN   CRW2A2-R04: CLOSED
CRW2A2-R05: CLOSED           CRW2A2-R06: CLOSED
A-2: CLOSED_ON_MAIN
```

### CRW2-B1 closure evidence

```text
PR:             #164
merge SHA:      dc11f24f3659f5f7a483abf69911f1f4db7aa930
approved HEAD:  8ed870c144400b5d1a709bbea8bdcd46a7dc8313
approved TREE:  922617a143794f9c69dde599656525dee551ce32
merge method:   standard two-parent (parent1 d5c902e4f5ffb966a8b258ac06b27f0df47d10c8,
                parent2 8ed870c144400b5d1a709bbea8bdcd46a7dc8313)
post-merge CI:  run 35345973684 — PASS (7/7, attempt 1, exact merge SHA, event push)

Versioned branch inventory: versioned and operational on `main` — a durable
                decision record (`docs/branch-inventory-v1.md`) plus a
                single, schema-versioned, fail-closed runtime authority
                (`scripts/diagnostics/branch-inventory.js`: `MANIFEST`
                schemaVersion 1, `validateManifest()`,
                `classifyBranch()`, `getCurrentBranch()`). HYBRID model: one
                named long-lived branch (`main`, protected) plus thirteen
                evidenced transient/automation classes (`feature`, `docs`,
                `chore`, `fix`, `corrective`, `refactor`, `experiment`,
                `evidence`, `independence`, `installation`, `proof`,
                `spike`, `dependabot`). Fail-closed both directions: an
                invalid/malformed manifest (including own-property-hardened
                prototype-inheritance resistance) never produces an
                authoritative classification (`INVALID_MANIFEST`); an
                unrecognized branch never becomes privileged (`UNKNOWN`).
                48/48 focused tests pass, 4043/4051 full relevant suite (8
                pre-existing skips, 0 failures). No public-API/package
                change (`npm pack --dry-run`: 80 files, shasum
                `6edcaeae3fae5bc280d90359a623c978c4c11d44`, unchanged). Live
                branch protection was not mutated by this work.

CRW2B1-R01: CLOSED_ON_MAIN   CRW2B1-R02: CLOSED_ON_MAIN
CRW2B1-R03: CLOSED_ON_MAIN   CRW2B1-R04: CLOSED
CRW2B1-R05: CLOSED           CRW2B1-R06: CLOSED_ON_MAIN
CRW2B1-R07: CLOSED           CRW2B1-R08: CLOSED
B-1: CLOSED_ON_MAIN
```

### CRW2-B4 closure evidence

```text
PR:             #166
merge SHA:      a58338b1289fbe8040d5b4c139e63be4410ecbf4
approved HEAD:  7c6a00b831069d1a9f04c659c20303fd0e36d19c
approved TREE:  8bae84d2c025be99755534806f61534797fb1244
merge method:   standard two-parent (parent1 5853f1127d81c0a3bbf4d206d237fd95c62b6414,
                parent2 7c6a00b831069d1a9f04c659c20303fd0e36d19c)
post-merge CI:  run 35372235589 — PASS (7/7, attempt 1, exact merge SHA, event push)

Fail-closed test-infrastructure verification: the external installation
                proof's shared fixture (a real `npm pack` + `npm install`
                into a temp external repo, ~14 dependent tests) built
                inside a `before()` hook whose thrown error node:test
                re-reports, verbatim, against every dependent test
                independently — reproduced with a real `node --test`
                child process: exit code already reliably non-zero
                (fail-closed, no false green, no silent skip), but the
                identical raw root-cause stack was duplicated across all
                14 dependent failures, reading as "14 independent
                defects" instead of "1 shared infrastructure failure"
                (misleading test evidence, not a false-pass defect).
                Fixed: the fixture now builds inside one explicit,
                first-run "ID-2 bootstrap" test; every dependent test is
                registered through a local `test()` wrapper that checks a
                module-level `bootstrapError` first — on a bootstrap
                failure each dependent still fails closed (never `PASS`,
                never `SKIP`) but carries a short `TEST_INFRA_SETUP_FAILED`
                pointer instead of re-deriving the full raw error; the real
                root cause now surfaces exactly once, in the bootstrap
                test's own failure. A dedicated real-runner proof suite
                (`test/installation/external-repository-proof-fail-closed.test.js`)
                independently confirms, via genuine `node --test
                --test-reporter=tap` child processes (not self-referential
                unit tests): the pre-fix cascade reproduces from the base
                commit; the post-fix pattern still exits non-zero on a
                required setup failure; every dependent failure carries
                the short marker; no dependent test can `PASS` or `SKIP`
                on a bootstrap failure (proven per-dependent, not by an
                ambiguous absence check); and a succeeding bootstrap still
                lets every dependent run and pass normally. Every child
                `node --test` spawn explicitly strips `NODE_TEST_*` from
                its environment (otherwise Node silently treats the child
                as an already-coordinated recursive worker and skips it
                entirely — exit 0, no output, misleadingly "successful").
                6/6 proof-suite tests pass, 15/15 external installation
                proof tests pass, 4050/4058 full relevant suite (8
                pre-existing, unrelated skips, 0 failures). No
                public-API/package change (`npm pack --dry-run`: 80 files,
                shasum `6edcaeae3fae5bc280d90359a623c978c4c11d44`,
                unchanged).

CRW2B4-R01: CLOSED   CRW2B4-R02: CLOSED
CRW2B4-R03: CLOSED   CRW2B4-R04: CLOSED
B-4: CLOSED_ON_MAIN
```

### CRW2-B6 closure evidence

```text
PR:             #168
merge SHA:      c2e11fa31a3378355cef7498814f89ee789f427a
approved HEAD:  2ad7cbd9b0c4a74ec071fcb306b4721a44c96740
approved TREE:  9ffb26e65e05b118c9a52f57e9b1a6a837cf5d38
merge method:   standard two-parent (parent1 2505cd21272b899cef5658d7a1e2035e4acc0cbe,
                parent2 2ad7cbd9b0c4a74ec071fcb306b4721a44c96740)
post-merge CI:  run 35429454890 — PASS (7/7, attempt 1, exact merge SHA, event push)

Versioned governance/process knowledge: a durable catalog
                (`docs/governance-process-v1.md` at B-6 closure — since
                superseded by v2, then v3; current authority:
                `docs/governance-process-v3.md`) now indexes this
                repository's existing versioned contracts
                (`docs/branch-inventory-v1.md`, `docs/evaluation-
                execution-policy-v1.md`, `docs/qa-generation-contracts-
                v1.md`) by subject/version/normative-source/executable-
                authority, and states an explicit, subject-scoped
                authority hierarchy (executable authority > versioned
                normative contract > canonical lifecycle/status
                authority > descriptive project documentation >
                historical evidence). Records, for the first time
                durably: the independent-review requirement and the
                self-approval/self-merge/self-closure prohibition
                (separation by role and turn, not by tool/human
                identity); that granting merge authorization and
                executing the merge are separate steps in separate
                turns/missions; the standard-two-parent-merge, exact-
                head, post-merge-certification-on-exact-SHA, zero-open-
                new-defect, and metadata-truth-synchronization rules
                this project already practiced but had never recorded;
                and a fail-closed conflict-handling rule (never a
                "newest wins" heuristic). Defines an atomic
                version-transition model (Case A: successor + predecessor
                supersession marker + catalog update all land in one
                reviewed PR, with the predecessor remaining canonically
                `CURRENT` on `main` until that exact PR merges; Case B:
                narrow catalog-repair exception only) with deterministic
                pre-/post-merge authority and no intermediate ambiguous
                state, plus explicit change-control categories
                (editorial, catalog synchronization, normative change,
                retirement, emergency correction). States the future
                `RAG`/`MEM` discovery-entry-point relationship without
                implementing any retrieval, embedding, persistence, or
                resolver. Docs-only: no runtime/executable/workflow/
                package change. No public-API/package change (`npm pack
                --dry-run`: 80 files, shasum
                `6edcaeae3fae5bc280d90359a623c978c4c11d44`, unchanged).

CRW2B6-R01: CLOSED   CRW2B6-R02: CLOSED   CRW2B6-R03: CLOSED
CRW2B6-R04: CLOSED   CRW2B6-R05: CLOSED   CRW2B6-R06: CLOSED
CRW2B6-R07: CLOSED   CRW2B6-R08: CLOSED   CRW2B6-R09: CLOSED
B-6: CLOSED_ON_MAIN
```

### CONFORMANCE-INTEGRATION-CHECK evidence

```text
evaluated main:       c5f7c21cb5ce25cae3649c93796a7ad6c6c3e37a
evaluated TREE:       ffe895e883f2eed33438302be3338bb81b2c8258
current-main CI:      35434036530 — PASS (event push, exact evaluated SHA)

required inputs:
B-3: CLOSED_ON_MAIN
A-2: CLOSED_ON_MAIN
B-1: CLOSED_ON_MAIN
B-4: CLOSED_ON_MAIN
B-6: CLOSED_ON_MAIN

all five closures:                               PRESERVED
cross-PR consistency:                            PASS
policy/runtime compatibility:                     PASS
package/public API:                               PASS
roadmap coherence:                                PASS
branch/workflow/evaluation/governance contracts:  AGREE
unresolved integration defect:                    ABSENT
zero-open-new-defect:                             PASS
repository mutation during check:                 NONE

CONFORMANCE-INTEGRATION-CHECK: PASS
```

This check was performed read-only — it created no branch, commit, or PR,
and found no BLOCKER/HIGH/MEDIUM/LOW/INFO integration finding. Its `PASS`
result satisfies the second half of the Architecture Conformance Gate
barrier (§6); combined with all five findings above being
`CLOSED_ON_MAIN`, the Architecture Conformance Gate became `READY`. As of
this check, Gate **execution** had not started and its own findings
(`A-1`, `A-3`, `D-2`) were all open — Gate execution subsequently began
(see [ACG-A3 closure evidence](#acg-a3-closure-evidence) below for the
current state). Nothing downstream (`AISEC`/`MEM`/`RAG`/`LEARN`) is
activated by this evidence.

### ACG-A3 closure evidence

Point-in-time evidence as of ACG-A3 certification; later changes are
annotated inline and recorded in [ACG-A1 closure
evidence](#acg-a1-closure-evidence).

```text
ACG-A3:          COMPLETE_ON_MAIN
A-3:             CLOSED_ON_MAIN

implementation PR: #171
reviewed HEAD:   44b9577933b9e620111b42a9d39ca493e6c499ff
reviewed TREE:   9579978e0d0076f71e82192e555c47cce747fd46
merge SHA:       75ebd422fa62bc00330f7f76c5b0bae42395b2b7
merge method:    standard two-parent (parent1 3376de650844b841393cbfa516ae0f5313d192f1,
                 parent2 44b9577933b9e620111b42a9d39ca493e6c499ff;
                 merge TREE == reviewed TREE)
post-merge CI:   run 35453122605 — PASS (7/7, attempt 1, exact merge SHA, event push)

architecture decision:   SEPARATE_BOUNDED_CONTEXTS
normative contract at ACG-A3 certification:
                         docs/architecture-model-boundary-v1.md (v1, CURRENT at
                         that certification; ACG-D2 proposes v2 as its Case-A
                         successor, same decision)
allowed adapter:         RequirementArtifact[] -> #22 evidence
                         (`ingestRequirementArtifactsAsEvidence`, internal)
artifact evidence profile: 4000 per projected artifact / 20000 aggregate;
                         direct-text #22B contract preserved
EvidenceRef ownership:   `buildCanonicalEvidenceBundle` (single builder)
governance process:      docs/governance-process-v2.md CURRENT at ACG-A3
                         certification (v1 SUPERSEDED;
                         ARCHITECTURE_MODEL_BOUNDARY registered); v2 has
                         since been superseded by v3 via ACG-A1
public API / package:    PRESERVED at ACG-A3 certification (19 root
                         exports; 80 files; shasum
                         `3cf3ceda0f5e51f172177e71b99143b2b825aedf`); the
                         package surface was later narrowed to 45 files by
                         ACG-A1

ACG-A3-R01: CLOSED   ACG-A3-R02: CLOSED   ACG-A3-R03: CLOSED
zero-open-new-defect: PASS

A-1: UNCHANGED / OPEN   D-2: UNCHANGED / OPEN   (as of ACG-A3 certification)
A-3: CLOSED_ON_MAIN
```

`RequirementArtifact`/`RequirementModel` and `TestDesignArtifact`/
`TestCaseModel` are separate bounded contexts and are not implicitly
interchangeable; the one explicit, opt-in, one-directional seam is
`RequirementArtifact[]` → `#22` evidence. `docs/architecture-model-boundary-v1.md`
was the normative contract at `ACG-A3` certification; `ACG-D2` carries that
unchanged decision forward in `docs/architecture-model-boundary-v2.md`. This
evidence block is a proof summary, not a duplicate of either. `A-3` is the first Gate-owned finding to close; as of this
certification the Architecture Conformance Gate was `ACTIVE` /
`IN_EXECUTION` and **not** closed (`A-1`, `D-2` open — both have since
closed; see [ACG-A1 closure evidence](#acg-a1-closure-evidence) and
[ACG-D2 closure evidence](#acg-d2-closure-evidence) for the current state).
Nothing downstream is activated by this evidence.

### ACG-A1 closure evidence

```text
ACG-A1:          COMPLETE_ON_MAIN
A-1:             CLOSED_ON_MAIN

implementation PR: #173
reviewed HEAD:   53821768bad21a4a4a90006e7f18b4dab223051b
reviewed TREE:   3917802c17b19755ae1c1c4e76835e68e86c5da2
merge SHA:       6490ebd50549320e651fe5f61a03d9df6ad7076b
merge method:    standard two-parent (parent1 4e3b8e5cac6426907ed1c65e28f2bb2ef2ccfded,
                 parent2 53821768bad21a4a4a90006e7f18b4dab223051b;
                 merge TREE == reviewed TREE)
post-merge CI:   run 35523396947 — PASS (7/7, attempt 1, exact merge SHA, event push)
post-merge supply-chain:
                 run 35523396982 — PASS (attempt 1, exact merge SHA, event push)
dependency review:
                 run 35513315088 attempt 3 — PASS (pull_request-only
                 control; Dependency Graph enabled)

architecture decision:   PRIVATE_GENERATIVE_SURFACE
normative contract at ACG-A1 certification:
                         docs/package-surface-v1.md (v1, CURRENT at that
                         certification; ACG-D2 proposes v2 as its Case-A
                         successor, same decision)
package:                 1.0.0; 45 files; 19 root exports; 5 exports keys;
                         shasum `cbbea05237a25d35df5cd026b9e58441bbcc1060`
private #22/#23:         NOT_SHIPPED
repository-only CI helpers: NOT_SHIPPED
governance process:      docs/governance-process-v3.md CURRENT
                         (v1, v2 SUPERSEDED; PACKAGE_GOVERNANCE versioned)

ACG-A1-R01: CLOSED   ACG-A1-R02: CLOSED   CRW1-D-R05: CLOSED
ACG-A1-M01: CLOSED   ACG-A1-M02: CLOSED
zero-open-new-defect: PASS

A-1: CLOSED_ON_MAIN   A-3: CLOSED_ON_MAIN   D-2: OPEN
```

The #22/#23 generative implementation is repository-private: it is not a
supported package API and is physically excluded from the npm package,
while the supported public surface remains exactly the 19 root exports and
the explicit `package.json` `exports` subpaths.
`docs/package-surface-v1.md` was the normative contract at `ACG-A1`
certification; `ACG-D2` carries the same `PRIVATE_GENERATIVE_SURFACE` decision
forward in `docs/package-surface-v2.md`. This evidence block is a proof summary,
not a duplicate of either. `R01` removed three unreachable
repository-only CI helpers from the package, `R02` made the installed-artifact
async executor proof non-vacuous, and `CRW1-D-R05` restored the Dependency
Graph so the `B-3` Dependency Review control is operational again (`B-3`
remains `CLOSED_ON_MAIN`). `A-1` is the second Gate-owned finding to close;
`D-2` was open at this certification — the repository still intentionally
contained both `scripts/ai/test-design.js` and `scripts/ai/test-design/`,
and excluding the directory from the package did not resolve that
collision. `D-2` has since closed via `ACG-D2`; see [ACG-D2 closure
evidence](#acg-d2-closure-evidence) for the current state. The Architecture
Conformance Gate was `ACTIVE` / `IN_EXECUTION` and not closed at this
certification; it has since closed -- see [Gate closure
evidence](#architecture-conformance-gate-closure-evidence) for the current
state. Nothing downstream is activated by this evidence.

### ACG-D2 closure evidence

```text
ACG-D2:          COMPLETE_ON_MAIN
D-2:             CLOSED_ON_MAIN

implementation PR: #175
reviewed HEAD:   03597c1a0aa7e54506d3c1ebef91bc038126d07c
reviewed TREE:   9ccc87e22e369c706f787c988d6bf9c13a75c17a
merge SHA:       b4602291320f5ddb7583eb5ca1dc4ff3a5031f83
merge method:    standard two-parent (parent1 7201f8b1b6b32befe945d95daea06e1c65abae57,
                 parent2 03597c1a0aa7e54506d3c1ebef91bc038126d07c;
                 merge TREE == reviewed TREE)
post-merge CI:   run 35827154067 — PASS (7/7, attempt 1, exact merge SHA, event push)
post-merge supply-chain:
                 run 35827154066 — PASS (attempt 1, exact merge SHA, event push;
                 triggered by this workflow's own package.json push path filter)
dependency review:
                 run 35618721002 attempt 1 — PASS (pull_request-only
                 control, exact pre-merge HEAD)

decision:                RENAME_PRIVATE_GENERATIVE_DIRECTORY
old private path:        scripts/ai/test-design/
new private path:        scripts/ai/generative-test-design/
deterministic RTI:       scripts/ai/test-design.js (path/identity unchanged)
ACG-A3 adapter:          scripts/ai/generative-test-design/evidence-ingestion.js
                         (`ingestRequirementArtifactsAsEvidence`; `A-3`
                         decision `SEPARATE_BOUNDED_CONTEXTS` unaffected)
package:                 1.0.0; 45 files; 19 root exports; 5 exports keys;
                         manifest path set unchanged by the rename
tarball shasum:          NON-CANONICAL / checkout-EOL-dependent (not part of
                         `PACKAGE_GOVERNANCE`) — clean-checkout examples:
                         LF `6054bb15550edd98629921494306c916b326d79e`,
                         CRLF `b0c71f4c37851606a845bdbef2d0746e373e7d5e`
package-surface:         docs/package-surface-v2.md CURRENT
                         (v1 SUPERSEDED; A1_DECISION unchanged)
architecture boundary:   docs/architecture-model-boundary-v2.md CURRENT
                         (v1 SUPERSEDED; A-3 decision unchanged)
governance process:      docs/governance-process-v3.md CURRENT
                         (PACKAGE_GOVERNANCE -> v2, ARCHITECTURE_MODEL_BOUNDARY -> v2;
                         no governance-v4)

ACG-D2-F1: CLOSED   ACG-D2-F2: CLOSED   ACG-D2-F3: CLOSED   ACG-D2-F4: CLOSED
ACG-D2-M01: CLOSED  ACG-D2-M02: CLOSED
zero-open-new-defect: PASS

A-1: CLOSED_ON_MAIN   A-3: CLOSED_ON_MAIN   D-2: CLOSED_ON_MAIN
```

The repository-level namespace collision between the deterministic RTI
module `scripts/ai/test-design.js` and the private `#22` generative
directory is resolved: the directory was renamed to
`scripts/ai/generative-test-design/`, and `require("./test-design")`
resolves unambiguously to the file. No public export, root API count,
exports-map key, or package file-membership changed; the tarball shasum
changed only because `package.json`'s `files` exclusion and, transiently
during review, `README.md`'s bytes changed — it is illustrative evidence,
not part of the governed surface. `docs/package-surface-v1.md` and
`docs/architecture-model-boundary-v1.md` are both `SUPERSEDED` by their
`v2` successors under governance-process-v3's Case A; both underlying
architectural decisions (`PRIVATE_GENERATIVE_SURFACE`, and
`SEPARATE_BOUNDED_CONTEXTS`) are unchanged — only the executable path of
the private directory moved. `D-2` is the third and final Gate-owned
finding to close; all three (`A-1`, `A-3`, `D-2`) are now
`CLOSED_ON_MAIN`. The Architecture Conformance Gate was `ACTIVE` /
`IN_EXECUTION` and not closed at this certification -- Gate closure was a
separate certification step; it has since closed -- see [Gate closure
evidence](#architecture-conformance-gate-closure-evidence) for the current
state. Nothing downstream is activated by this evidence.

### Architecture Conformance Gate closure evidence

```text
ARCHITECTURE CONFORMANCE GATE:   COMPLETE_ON_MAIN

closure certification:  APPROVED (independent Gate-level review; a
                         review-only pass against exact main
                         a5ca7ae5b1f4aee9803ed535cf5b3d180d2e25ff --
                         no repository diff)
closure authorization:  YES

Gate-owned findings:
  A-1: CLOSED_ON_MAIN  (`ACG-A1`, PR #173; see closure evidence above)
  A-3: CLOSED_ON_MAIN  (`ACG-A3`, PR #171; see closure evidence above)
  D-2: CLOSED_ON_MAIN  (`ACG-D2`, PR #175; see closure evidence above)
additional Gate-owned findings:  0
blocking architecture debt:      0

governance coherence (re-verified at Gate closure, not re-decided):
  package-surface:              v2 CURRENT (v1 SUPERSEDED)
  architecture-model-boundary:  v2 CURRENT (v1 SUPERSEDED)
  governance-process:           v3 CURRENT
  public API:                   19 root exports / 5 exports keys -- unchanged
  package:                      45 files -- unchanged
  namespace (`D-2`):             scripts/ai/test-design.js FILE;
                                 scripts/ai/test-design/ ABSENT;
                                 scripts/ai/generative-test-design/ DIRECTORY

zero-open-new-defect:  PASS

AISEC execution:   NOT_STARTED
MEM/RAG/LEARN:     NOT_STARTED
```

Per the roadmap's own [§15](#15-final-target-state) sequencing, `AISEC-1`
became the next active gate at that point. `AISEC-1` has since closed too
(see [AISEC-1 closure evidence](#aisec-1-closure-evidence) below), and
`AISEC-2` had since become the roadmap-designated next active gate;
`AISEC-2` has since closed too (see [AISEC-2 closure
evidence](#aisec-2-closure-evidence) below); `AISEC-3` had since become the
roadmap-designated next active gate and has since closed too (see [AISEC-3
closure evidence](#aisec-3-closure-evidence) below); `AISEC-4` was then designated
the next active gate, and a later owner decision inserted `GOV-AUTO-1` before it
(see [§6](#gov-auto-1--governance-pre-review-framework) and [§7](#7-owner-phase-order-decision)), so `GOV-AUTO-1` became the roadmap-designated next active gate at that point --
a roadmap-level designation only (its design/reconciliation has since been
merged and post-merge certified, its implementation was then `NOT_STARTED`, and Wave 0 has
since been merged and post-merge certified -- see [GOV-AUTO-1 Wave 0 evidence](#gov-auto-1-wave-0-evidence);
see [GOV-AUTO-1 design/reconciliation evidence](#gov-auto-1-designreconciliation-evidence) below).
This closure sync performs the canonical `ROADMAP.md` state transition
for a Gate-level review already independently certified as `APPROVED` (a
review-only pass, no repository diff); it does not itself re-perform that
review, and it does not start any `AISEC`/`MEM`/`RAG`/`LEARN`
implementation. `A-1`, `A-3` and `D-2` are unchanged by this evidence.
Nothing downstream is activated by this evidence.

### AISEC-1 closure evidence

The block below records the point-in-time state at this stage's certification.
For current AISEC-4, AISEC-5, AISEC-6 and AISEC-7 completion and the next stage, see
[AISEC-4 closure evidence](#aisec-4-closure-evidence),
[AISEC-5 closure evidence](#aisec-5-closure-evidence),
[AISEC-6 closure evidence](#aisec-6-closure-evidence) and
[AISEC-7 closure evidence](#aisec-7-closure-evidence).

```text
AISEC-1:          COMPLETE_ON_MAIN
Artifact:         docs/agentic-threat-model-v1.md

research PR:       #178
original HEAD:     664d85607bc310ffe92ad1bd0b18f3384b6a8d08
                   (independent review: NOT APPROVED -- MEDIUM-1)
corrective C1:     0678e20ddb74077c91a6b9382159169a273f0915
                   (independent review: NOT APPROVED -- MEDIUM-2)
corrective C2:     6cf8ae57bb38ee06edc650059cd1b9ce6d1444c8
                   (independent review: APPROVED)
merge SHA:         fcb7fb54220a186c9bba0f883a8ba993624d9fb4
merge method:      standard two-parent (parent1 1c43b0b176af7d1ab2a1452be2e5e5328992d45f,
                   parent2 6cf8ae57bb38ee06edc650059cd1b9ce6d1444c8;
                   merge TREE == reviewed TREE)
post-merge CI:     run 35866042990 -- PASS (7/7, attempt 1, exact merge SHA, event push)

MEDIUM-1:          CLOSED_ON_MAIN (RTI/#22 prompt data-boundary control was
                   under-credited; corrected -- 5/5 prompt modules verified)
MEDIUM-2:          CLOSED_ON_MAIN (AT-01 risk recalibration used the wrong
                   dimension; corrected to match the AT-06 precedent)
zero-open-new-defect: PASS

AT-01 (indirect prompt injection):  MEDIUM (Likelihood Low-Med, Impact High,
                   Authority Impact Medium) -- prompt-level DATA-boundary
                   control credited; deterministic enforcement not claimed
AT-07 (approval provenance not authenticated): CRITICAL -- open system risk,
                   owned by AISEC-3/AISEC-6, not remediated by this research
AT-16 (confused deputy): MEDIUM -- open system risk, owned by AISEC-3
SEC-I1..SEC-I10:   10 security invariants defined

AISEC-2:           NOT_STARTED
AISEC-3..AISEC-7:  NOT_STARTED
MEM/RAG/LEARN:     NOT_STARTED
```

`AISEC-1` is the first stage of the Agentic Trust & Security Foundation to
close: a repository-grounded agentic threat model now exists on `main`,
independently reviewed through two corrective rounds and post-merge
certified. This is a **research and architecture-input artifact, not a
security-control implementation** -- `AISEC-1` `COMPLETE_ON_MAIN` means the
threat-model research lifecycle completed, not that any identified threat
is remediated. `AT-07` remains the highest-priority open system risk,
unchanged by this closure, owned by `AISEC-3` and `AISEC-6`. `AISEC-2`
had since become the roadmap-designated next active gate; `AISEC-2` has
since closed too (see [AISEC-2 closure evidence](#aisec-2-closure-evidence)
below). `AISEC-3` had since become the roadmap-designated next active gate
and has since closed too (see [AISEC-3 closure
evidence](#aisec-3-closure-evidence) below). `AISEC-4` was then designated the next active gate, and a later owner
decision inserted `GOV-AUTO-1` before it (see [§6](#gov-auto-1--governance-pre-review-framework) and
[§7](#7-owner-phase-order-decision)), so per [§15](#15-final-target-state)
`GOV-AUTO-1` was then the roadmap-designated next active gate -- a sequencing
designation only; at that time neither `GOV-AUTO-1` nor `AISEC-4` execution had
begun (the `GOV-AUTO-1` design/reconciliation has since been merged and
post-merge certified while its implementation was then `NOT_STARTED` -- Wave 0 has
since been merged and post-merge certified, see [GOV-AUTO-1 Wave 0 evidence](#gov-auto-1-wave-0-evidence) -- and
`AISEC-4` was still `NOT_STARTED` at that point; see [GOV-AUTO-1 design/reconciliation evidence](#gov-auto-1-designreconciliation-evidence) below). `AISEC-4` has since completed its research/design lifecycle; see
[AISEC-4 closure evidence](#aisec-4-closure-evidence). No runtime, public API, or package surface change accompanies this
evidence.

### AISEC-2 closure evidence

The block below records the point-in-time state at this stage's certification.
For current AISEC-4, AISEC-5, AISEC-6 and AISEC-7 completion and the next stage, see
[AISEC-4 closure evidence](#aisec-4-closure-evidence),
[AISEC-5 closure evidence](#aisec-5-closure-evidence),
[AISEC-6 closure evidence](#aisec-6-closure-evidence) and
[AISEC-7 closure evidence](#aisec-7-closure-evidence).

```text
AISEC-2:          COMPLETE_ON_MAIN
Artifact:         docs/prompt-indirect-injection-study-v1.md

research PR:       #180
original HEAD:     54807ba53ef4e69967c8fcb7d4cc45a0379841ee
                   (independent HEAVY review: NOT APPROVED -- LOW-1, LOW-2)
corrective C1:     f19948a337fda6ee9acea36c862b7618112150b7
                   (independent HEAVY re-review: APPROVED)
merge SHA:         37472b98f84b0edefdc55834534a0ce11f79dac3
merge method:      standard two-parent (parent1 cfb5be348f72493e1fc17146e4c7932c779654a9,
                   parent2 f19948a337fda6ee9acea36c862b7618112150b7;
                   merge TREE == reviewed TREE)
post-merge CI:     run 35881918606 -- PASS (7/7, attempt 1, exact merge SHA, event push)

LOW-1:             CLOSED_ON_MAIN (builder-count wording contradicted the
                   verified 5-to-6 population model; corrected)
LOW-2:             CLOSED_ON_MAIN (Sec.17 pointed to OQ-4 instead of OQ-1;
                   corrected)
zero-open-new-defect: PASS

model-call inventory: 7 (C1..C7) -- independently confirmed complete
prompt DATA boundaries: 6/6 builders -- independently verified
scenario catalog:  PI-01..PI-15 (15 scenarios)
behavioral fixtures: 5 (F-01..F-05) specified -- concepts and assertions
                   only, no harness implemented (AISEC-7's)

system security risks (NOT remediated by this research):
  CRITICAL: 0
  HIGH:     1  (PI-06, confirms AT-03 -- generated content re-entry)
  MEDIUM:   8
  LOW:      4
  DESIGN-TIME: 2  (PI-14/PI-15, MEM/RAG -- not implemented)

AISEC-3:           NOT_STARTED
AISEC-4..AISEC-7:  NOT_STARTED
MEM/RAG/LEARN:     NOT_STARTED
```

`AISEC-2` is the second stage of the Agentic Trust & Security Foundation to
close: a repository-grounded deep study of direct and indirect prompt
injection now exists on `main`, independently HEAVY-reviewed, corrected
once, and post-merge certified. This is a **research artifact refining**
`docs/agentic-threat-model-v1.md`, **not a security-control
implementation** -- `AISEC-2` `COMPLETE_ON_MAIN` means the study's own
lifecycle completed, not that any identified injection risk is remediated.
PI-06 (confirming AT-03, generated-content re-entry) remains this study's
highest-rated current system risk, unchanged by this closure. AT-07 and
AT-16 remain open system risks, unaffected by this closure, still owned by
`AISEC-3`/`AISEC-6`. `AISEC-3` had since become the roadmap-designated next
active gate and has since closed too (see [AISEC-3 closure
evidence](#aisec-3-closure-evidence) below). `AISEC-4` was then designated the next active gate, and a later owner
decision inserted `GOV-AUTO-1` before it (see [§6](#gov-auto-1--governance-pre-review-framework) and
[§7](#7-owner-phase-order-decision)), so per [§15](#15-final-target-state)
`GOV-AUTO-1` was then the roadmap-designated next active gate -- a sequencing
designation only; at that time neither `GOV-AUTO-1` nor `AISEC-4` execution had
begun (the `GOV-AUTO-1` design/reconciliation has since been merged and
post-merge certified while its implementation was then `NOT_STARTED` -- Wave 0 has
since been merged and post-merge certified, see [GOV-AUTO-1 Wave 0 evidence](#gov-auto-1-wave-0-evidence) -- and
`AISEC-4` was still `NOT_STARTED` at that point; see [GOV-AUTO-1 design/reconciliation evidence](#gov-auto-1-designreconciliation-evidence) below). `AISEC-4` has since completed its research/design lifecycle; see
[AISEC-4 closure evidence](#aisec-4-closure-evidence). No runtime, public API, or package surface change accompanies this
evidence.

### AISEC-3 closure evidence

The block below records the point-in-time state at this stage's certification.
For current AISEC-4, AISEC-5, AISEC-6 and AISEC-7 completion and the next stage, see
[AISEC-4 closure evidence](#aisec-4-closure-evidence),
[AISEC-5 closure evidence](#aisec-5-closure-evidence),
[AISEC-6 closure evidence](#aisec-6-closure-evidence) and
[AISEC-7 closure evidence](#aisec-7-closure-evidence).

```text
AISEC-3:          COMPLETE_ON_MAIN
Artifact:         docs/tool-privilege-credential-boundary-analysis-v1.md

research PR:       #182
original HEAD:     11bd8ce17dcd2c27cd7c506d4949eef55edbcd42
                   (independent HEAVY review: NOT APPROVED -- F-1 MEDIUM, F-2..F-5 LOW)
correctives:       C1..C10 (ten); independent HEAVY re-reviews NOT APPROVED for
                   C1..C9, then APPROVED for C10
approved HEAD:     1bd20a516ee513962d2354ac3743a4addc15123c
                   (independent HEAVY re-review: APPROVED; Senior Software
                   Developer review PASS; Security review PASS)
merge SHA:         4e008e5369681c1ebb0613a36a624b2b30b3082e
merge method:      standard two-parent (parent1 d50883256ee3b15cce9e82a733e9373a84fce8ae,
                   parent2 1bd20a516ee513962d2354ac3743a4addc15123c;
                   merge TREE == reviewed TREE 0feeff3eedb87eb319559c7e4b38be7237bbe39c)
post-merge CI:     run 36015058441 (event push, exact merge SHA) --
                   PASS_AFTER_JUSTIFIED_SAME-SHA_RERUN
                   attempt 1 FAILED: Cypress - firefox (known live-external-service
                   flake: poi_data_requests.cy.js / poiTiles timeout) and
                   Cypress - chrome (exit 1 after all 10/10 specs reported passing;
                   cause not established, not reproduced -- an unexplained CI
                   reliability observation, not attributed to the Markdown-only merge)
                   attempt 2: single failed-job-only rerun on the same merge SHA -- 7/7
                   (no rerun-until-green)

zero-open-new-defect: PASS (B0/H0/M0/L0 at the approved HEAD)

tool/component inventory: S1..S14; threat scenarios: TB-01..TB-20 (20);
open questions OQ3-1..OQ3-9; verification requirements VR-01..VR-13

system security risks (NOT remediated by this research):
  CRITICAL: 1  (TB-01, refines AT-07 -- forged approval accepted by #23F/#23G)
  HIGH:     2  (TB-12, TB-18)
  MEDIUM:   14
  LOW:      2  (+1 LOW-MED)

AISEC-4..AISEC-7:  NOT_STARTED
MEM/RAG/LEARN:     NOT_STARTED
```

`AISEC-3` is the third stage of the Agentic Trust & Security Foundation to
close: a repository-grounded analysis of the tools, privileges and credentials
of the agentic pipeline now exists on `main`, independently HEAVY-reviewed
through ten correctives and post-merge certified. This is a **research
artifact refining** `docs/agentic-threat-model-v1.md` and
`docs/prompt-indirect-injection-study-v1.md`, **not a security-control
implementation** -- `AISEC-3` `COMPLETE_ON_MAIN` means the study's own
lifecycle completed, not that any identified tool, privilege or credential
risk is remediated. TB-01 (refining AT-07) remains the highest-rated current
system risk, unchanged by this closure. The study's TB-20 High Authority
Impact rests on a documented derived inference (TB20-WF-INFERENCE) with a
stated Medium fallback; live GitHub repository settings it records are
point-in-time observations, not repository invariants. At closure time
`AISEC-4` was designated the next active gate; a later owner decision inserted
`GOV-AUTO-1` before it (see [§6](#gov-auto-1--governance-pre-review-framework) and
[§7](#7-owner-phase-order-decision)), so per [§15](#15-final-target-state)
`GOV-AUTO-1` was then the roadmap-designated next active gate -- a sequencing
designation only; at that time neither `GOV-AUTO-1` nor `AISEC-4` execution had
begun (the `GOV-AUTO-1` design/reconciliation has since been merged and
post-merge certified while its implementation was then `NOT_STARTED` -- Wave 0 has
since been merged and post-merge certified, see [GOV-AUTO-1 Wave 0 evidence](#gov-auto-1-wave-0-evidence) -- and
`AISEC-4` was still `NOT_STARTED` at that point; see [GOV-AUTO-1 design/reconciliation evidence](#gov-auto-1-designreconciliation-evidence) below). `AISEC-4` has since completed its research/design lifecycle; see
[AISEC-4 closure evidence](#aisec-4-closure-evidence). No runtime, public API, or package surface change accompanies this
evidence.

### AISEC-4 closure evidence

The next-stage designation in this block records the point-in-time state at
AISEC-4 closure. For current AISEC-5, AISEC-6 and AISEC-7 completion and the next stage, see
[AISEC-5 closure evidence](#aisec-5-closure-evidence),
[AISEC-6 closure evidence](#aisec-6-closure-evidence) and
[AISEC-7 closure evidence](#aisec-7-closure-evidence).

```text
Stage:                 AISEC-4 — Data Exfiltration & Cross-Project Isolation
Status:                COMPLETE_ON_MAIN
Artifact:              docs/data-exfiltration-cross-project-isolation-v1.md
research/design PR:    #212
final reviewed C2 HEAD: 4410703f4474ecc5173f9b0d27adf9f18670a896
reviewed TREE:         219dba487e4b153ed4108144adff59decae9b239
Senior HEAVY review:   APPROVED / FINDINGS NONE
Security HEAVY review: APPROVED / FINDINGS NONE
merge SHA:             591d0d825eb8040f66d4356bd205293d89d846d1
merge method:          STANDARD_TWO_PARENT
parent1:               35c8d72a06aa86c94bd0550e6d66715c5e27edb3
parent2:               4410703f4474ecc5173f9b0d27adf9f18670a896
merge TREE:            219dba487e4b153ed4108144adff59decae9b239
post-merge CI:         run 37471091125 / SUCCESS
                       event push / branch main / required jobs 7/7 SUCCESS
                       exact SHA 591d0d825eb8040f66d4356bd205293d89d846d1 certified
Management Issue #211: CLOSED / COMPLETED for research/design phase

XI-01:                 OPEN / MEDIUM
XI-02:                 OPEN / MEDIUM
both findings:
  confirmed reachability: YES
  impact:                 SUPPORTED_INFERENCE
  current remote exploit: NOT_DEMONSTRATED
Product Owner disposition (both XI findings):
  IMPLEMENTATION_REQUIRED_BEFORE_CONTROLLED_RELEASE_WHEN_AFFECTED_CAPABILITY_ENABLED
AISEC-4 predecessor findings closed/re-rated: NONE (AT-* / PI-* / TB-* unchanged)
Next mainline stage:   AISEC-5 — Agentic Security Verification Strategy
                       NOT_STARTED / NEXT / NOT ACTIVATED
```

AISEC-4 completed its governed research/design lifecycle; neither XI finding
is `CLOSED_ON_MAIN`. Until implementation and independent verification, the
affected capability/path must either remain disabled or be constrained by a
separately demonstrated trusted/provenance-bound input contract. This recorded
owner disposition is not finding closure, remediation, waiver, risk acceptance
or severity re-rating. No predecessor AT-*, PI-* or TB-* finding receives a
new disposition from this sync; none is closed, reopened or re-rated.
*(Point-in-time at AISEC-4 closure. Present-day: `XI-01` and `XI-02` have since
been remediated under their own separate authorization and are each
`CLOSED_ON_MAIN / REMEDIATED` (PR #238; see [TSB-F04 + TSB-F07 + XI-01 + XI-02
remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence)); no
`AT-*`, `PI-*` or `TB-*` finding changed.)*

At that AISEC-4 closure sync, AISEC-5 was NEXT in the mainline sequence and
remained `NOT_STARTED`; that sync did not activate AISEC-5 or grant
implementation/research authority, and separate Product Owner authorization
was required before starting it. AISEC-5 has since completed its research/design
lifecycle; see [AISEC-5 closure evidence](#aisec-5-closure-evidence).
AISEC-6 follows AISEC-5, and AISEC-7 follows AISEC-6; AISEC-6 has since also
completed its research/design lifecycle (see
[AISEC-6 closure evidence](#aisec-6-closure-evidence)), and AISEC-7 has since
also completed (see [AISEC-7 closure evidence](#aisec-7-closure-evidence)). The
later MEM/RAG/LEARN, Full Project Strict Audit and Productization order is
unchanged. The Type & Schema Boundary Audit remains a distinct future gate.
*(Historical point-in-time sequencing as of AISEC-4 closure; this closure did not
certify the current first-release sequence, which is set by the later
[Controlled v1 decision](#subsequent-owner-decision--controlled-v1-two-stage-release-model)
in §7/§8.)*

That AISEC-4 ROADMAP-only implementation commit did not constitute LIGHT approval,
merge authorization, AISEC-5 authorization, XI remediation, risk acceptance or
finding closure. Its own lifecycle required PM verification → governed PR →
fresh automatic exact-head CI → independent LIGHT exact-head review → Product
Owner merge authorization → STANDARD_TWO_PARENT merge → topology verification
→ fresh automatic push-event CI on the exact merge SHA → final canonical
closure certification.

### AISEC-5 closure evidence

The next-stage designation, management-Issue OPEN entry and proposed
closure-sync approval/merge conditions in this block are **point-in-time
records from AISEC-5 closure preparation**, not present-day open gates.
For current AISEC-6 and AISEC-7 completion and the next stage, see
[AISEC-6 closure evidence](#aisec-6-closure-evidence) and
[AISEC-7 closure evidence](#aisec-7-closure-evidence).

```text
Stage:                 AISEC-5 — Agentic Security Verification Strategy
Status:                COMPLETE_ON_MAIN (research/design)
Artifact:              docs/agentic-security-verification-strategy-v1.md
Management Issue:      #214 — OPEN pending this closure sync's governed lifecycle
Governed PR:           #215
reviewed candidate HEAD: 4356723c100d8ed8d2c5e6bda5033f90479c533f
reviewed candidate TREE: 2493380ae6051ebf713eadd847c4080eb1e0ab92
candidate parent/base: 92f2fe360d657e0677001188f0bc5cc6d30ce0a3
candidate scope:       1 commit / 1 tracked file
                       docs/agentic-security-verification-strategy-v1.md / +829 -0
review class:          HEAVY
Independent Senior Software Developer / Architect: APPROVED / FINDINGS NONE
Independent Security: APPROVED / FINDINGS NONE
owner design disposition: OD-AISEC-5-DESIGN-DISPOSITION — APPROVED
merge authorization:   OD-AISEC-5-MERGE — APPROVED
merge SHA:             c415b5c2c6f02b6e24151f80827fe3baa1b116bd
merge method:          STANDARD_TWO_PARENT
parent1:               92f2fe360d657e0677001188f0bc5cc6d30ce0a3
parent2:               4356723c100d8ed8d2c5e6bda5033f90479c533f
merge TREE:            2493380ae6051ebf713eadd847c4080eb1e0ab92
fresh post-merge CI:   Cypress E2E Tests / run 37502272946 / run number 561
                       event push / branch main / attempt 1 / completed / success
                       exact SHA c415b5c2c6f02b6e24151f80827fe3baa1b116bd
                       exact TREE 2493380ae6051ebf713eadd847c4080eb1e0ab92
required jobs:         7/7 SUCCESS
                       Unit tests; Playwright Chromium; Cypress - chrome;
                       Cypress - edge; Cypress - firefox; QA Agent evaluation;
                       QA AI triage
XI-01:                 OPEN / MEDIUM / UNCHANGED
XI-02:                 OPEN / MEDIUM / UNCHANGED
owner disposition (both XI findings):
  IMPLEMENTATION_REQUIRED_BEFORE_CONTROLLED_RELEASE_WHEN_AFFECTED_CAPABILITY_ENABLED
AT-* / PI-* / TB-* disposition changes: NONE
Type & Schema Boundary Audit: DISTINCT FUTURE GATE / unchanged
Next mainline stage:   AISEC-6 — Security Architecture Decision Record
                       NOT_STARTED / NEXT / NOT ACTIVATED
AISEC-7:               NOT_STARTED
```

AISEC-5 delivered the governed verification strategy artifact, reviewed,
merged and post-merge certified on the exact identities above. Strategy completion
does not establish security certification, production readiness, Controlled
Release or higher-autonomy approval, or that every verification requirement is
currently satisfied. It does not remediate, close, re-rate, waive or accept risk
for XI-01/XI-02; both remain OPEN / MEDIUM with their immutable disposition.
Until implementation plus independent verification, the affected capability/path
must remain disabled or be constrained by a separately demonstrated
trusted/provenance-bound input contract. No AT/PI/TB finding is closed, reopened,
re-rated or otherwise given a new disposition by AISEC-5 or this sync.
*(Point-in-time at AISEC-5 closure. Present-day: XI-01 and XI-02 are each
CLOSED_ON_MAIN / REMEDIATED (PR #238; see [TSB-F04 + TSB-F07 + XI-01 + XI-02
remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence)).)*

The Type & Schema Boundary Audit remains a DISTINCT FUTURE GATE: AISEC-5 does
not satisfy, absorb, replace, close, certify or authorize it. AISEC-6 requires
separate future Product Owner authorization; neither AISEC-6 nor AISEC-7 is
activated or authorized by this sync. The downstream order remains AISEC-6 →
AISEC-7 → MEM-1 .. MEM-6 → RAG-1 .. RAG-12 → MEM-7 .. MEM-9 → LEARN-1 .. LEARN-9
→ Full Project Strict Audit → Productization. *(Historical point-in-time
sequencing and authorization state as of AISEC-5 closure; this closure did not
certify the current first-release sequence, which is set by the later
[Controlled v1 decision](#subsequent-owner-decision--controlled-v1-two-stage-release-model)
in §7/§8.)*

Authority for this ROADMAP-only implementation is
`OD-AISEC-5-ROADMAP-CLOSURE-SYNC — APPROVED`. The proposed canonical truth-sync
must itself complete PM identity/scope verification → governed PR → fresh
automatic exact-head CI → independent LIGHT documentation/governance review →
separate Product Owner merge authorization → STANDARD_TWO_PARENT merge → fresh
post-merge push certification before final canonical lifecycle closure. Issue
[#214](https://github.com/TarasovArtem/qa-ai-agent/issues/214) remains OPEN; its
closure is reserved for PM/PO after this sync's governed lifecycle completes.
This implementation is not independent LIGHT approval or merge authorization.

*(Historical point-in-time record of the AISEC-5 canonical ROADMAP closure
preparation. Present-day: closure [PR #216](https://github.com/TarasovArtem/qa-ai-agent/pull/216)
merged through `STANDARD_TWO_PARENT` commit
`5aa5a7abdfe3617256402289bf3196242023af07`; fresh
[push CI 37507834510](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/37507834510)
on that exact merge SHA completed successfully. Management
[Issue #214](https://github.com/TarasovArtem/qa-ai-agent/issues/214) is
`CLOSED`. The prior `OPEN pending` and closure-gate statements above describe
the pre-merge state of PR #216, **not** pending requirements for current FT0
documentation closure. Research/design PR #215 and ROADMAP closure PR #216
remain distinct.)*

### AISEC-6 closure evidence

The next-stage designation, management-Issue OPEN entry and proposed
closure-sync approval/merge conditions in this block are **point-in-time
records from AISEC-6 closure preparation**, not present-day open gates.
For current AISEC-7 completion and the next stage, see
[AISEC-7 closure evidence](#aisec-7-closure-evidence).

```text
Stage:                 AISEC-6 — Security Architecture Decision Record
Status:                COMPLETE_ON_MAIN (research/design)
Artifact:              docs/security-architecture-decision-record-v1.md
Management Issue:      #217 — OPEN pending this closure sync's governed lifecycle
Governed PR:           #218
reviewed candidate HEAD: 0a8008f46be53e8f506dc4dc28d91a723806ee3e
reviewed candidate TREE: aaf87173dd189b5b2ddb376bc8455ddcd02617fb
candidate parent/base: 5aa5a7abdfe3617256402289bf3196242023af07
candidate scope:       1 commit / 1 tracked file
                       docs/security-architecture-decision-record-v1.md / +1397 -0
review class:          HEAVY
exact-head CI:         Cypress E2E Tests / run 37513453146 / run number 564
                       event pull_request / exact HEAD 0a8008f46be53e8f506dc4dc28d91a723806ee3e
                       attempt 1: FAILURE (observed failed job: Cypress - firefox)
                       owner rerun disposition: OD-AISEC-6-CI-RERUN-1 — APPROVED
                       attempt 2: SUCCESS (same HEAD; required jobs 7/7 SUCCESS)
                       classification: PASS_AFTER_JUSTIFIED_SAME_HEAD_RERUN
                       (not CLEAN_FIRST_PASS; attempt-1 failure retained)
Independent Senior Software Developer / Architect HEAVY: APPROVED / FINDINGS NONE
Independent Security HEAVY: APPROVED / FINDINGS NONE
                       (both on exact HEAD 0a8008f46be53e8f506dc4dc28d91a723806ee3e /
                       TREE aaf87173dd189b5b2ddb376bc8455ddcd02617fb; the approvals apply
                       to that exact candidate and to the research/design architecture
                       artifact only)
owner architecture disposition: OD-AISEC-6-ARCHITECTURE-DISPOSITION — APPROVED
  SADR-01 .. SADR-12:  approved target security architecture decisions
  SAI-01 .. SAI-16:    approved architecture invariants
                       (target architecture requirements; not claimed implemented
                       or independently runtime-verified)
  ODR-01 .. ODR-09:    OWNER_DECISION_PENDING_BEFORE_AFFECTED_CAPABILITY_ENABLEMENT
  FI-01 .. FI-12:      FUTURE_IMPLEMENTATION_DEPENDENCY
  FV-01 .. FV-12:      FUTURE_VERIFICATION_DEPENDENCY
  FI/FV workstreams activated: NONE
merge authorization:   OD-AISEC-6-MERGE — APPROVED
merge SHA:             cd5ca2ef5c30fd1daa96863498de11748501af23
merge method:          STANDARD_TWO_PARENT
parent1:               5aa5a7abdfe3617256402289bf3196242023af07
parent2:               0a8008f46be53e8f506dc4dc28d91a723806ee3e
merge TREE:            aaf87173dd189b5b2ddb376bc8455ddcd02617fb
fresh post-merge CI:   Cypress E2E Tests / run 37519985398 / run number 565
                       event push / branch main / attempt 1 / completed / success
                       exact SHA cd5ca2ef5c30fd1daa96863498de11748501af23
                       exact TREE aaf87173dd189b5b2ddb376bc8455ddcd02617fb
required jobs:         7/7 SUCCESS
                       Unit tests; Playwright Chromium; Cypress - chrome;
                       Cypress - edge; Cypress - firefox; QA Agent evaluation;
                       QA AI triage
XI-01:                 OPEN / MEDIUM / UNCHANGED
XI-02:                 OPEN / MEDIUM / UNCHANGED
owner disposition (both XI findings):
  IMPLEMENTATION_REQUIRED_BEFORE_CONTROLLED_RELEASE_WHEN_AFFECTED_CAPABILITY_ENABLED
AT-* / PI-* / TB-* disposition changes: NONE
Controlled Release:    NOT APPROVED
full autonomy:         NOT APPROVED
Type & Schema Boundary Audit: DISTINCT FUTURE GATE / NOT SATISFIED
Next mainline stage:   AISEC-7 — Adversarial Security Test Harness
                       NOT_STARTED / NEXT / NOT ACTIVATED
MEM/RAG/LEARN:         NOT ACTIVATED
```

AISEC-6 delivered the governed Security Architecture Decision Record, reviewed,
merged and post-merge certified on the exact identities above. Its exact-head PR
CI passed only after an owner-approved same-HEAD rerun of the failed attempt 1;
that history is recorded as `PASS_AFTER_JUSTIFIED_SAME_HEAD_RERUN`, not as a
clean first pass. The approved `SADR-01`..`SADR-12` decisions and
`SAI-01`..`SAI-16` invariants are the approved **target** security architecture:
architecture definition is not remediation, and this record does not state or
imply that they are implemented or independently runtime-verified.
`ODR-01`..`ODR-09` remain owner decisions pending before the affected capability
is enabled; `FI-01`..`FI-12` and `FV-01`..`FV-12` remain future implementation
and verification dependencies, and no FI/FV workstream is activated.

AISEC-6 completion does not satisfy runtime authentication, authorization
enforcement, sandboxing, credential isolation, cross-project isolation
implementation, Controlled Release, full autonomy, the Type & Schema Boundary
Audit or AISEC-7 executable evidence. It does not remediate, close, re-rate,
waive or accept risk for XI-01/XI-02, and it makes no release-safety claim; both
remain OPEN / MEDIUM with their immutable disposition. Until implementation plus
independent verification, the affected capability/path must remain disabled or
be constrained by a separately demonstrated trusted/provenance-bound input
contract. No AT/PI/TB finding is closed, reopened, re-rated or otherwise given a
new disposition by AISEC-6 or this sync. *(Point-in-time at AISEC-6 closure.
Present-day: XI-01 and XI-02 are each CLOSED_ON_MAIN / REMEDIATED (PR #238; see
[TSB-F04 + TSB-F07 + XI-01 + XI-02 remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence)); that
remediation does not implement or verify the `SAI`/`FI`/`FV` set as a whole.)*

The Type & Schema Boundary Audit remains a DISTINCT FUTURE GATE: AISEC-6 does
not execute, satisfy, absorb, replace, close, certify or authorize it, and its
repository-wide future scope is unchanged. AISEC-7 requires separate future
Product Owner authorization; it is not activated or authorized by this sync,
and no MEM/RAG/LEARN stage is activated. The downstream order remains AISEC-7 →
MEM-1 .. MEM-6 → RAG-1 .. RAG-12 → MEM-7 .. MEM-9 → LEARN-1 .. LEARN-9 → Full
Project Strict Audit → Productization. *(Historical point-in-time sequencing and
authorization state as of AISEC-6 closure; this closure did not certify the
current first-release sequence. The later
[Controlled v1 decision](#subsequent-owner-decision--controlled-v1-two-stage-release-model)
in §7/§8 inserts the Controlled-v1 release path after `AISEC-7`; `AISEC-7` was
later conditionally pre-authorized by Issue #222 and has since completed — see
[AISEC-7 closure evidence](#aisec-7-closure-evidence).)*

Authority for this ROADMAP-only implementation is
`OD-AISEC-6-ROADMAP-CLOSURE-SYNC — APPROVED`. The proposed canonical truth-sync
must itself complete PM identity/scope verification → governed PR → fresh
automatic exact-head CI → independent LIGHT documentation/governance review →
separate Product Owner merge authorization → STANDARD_TWO_PARENT merge → topology
verification → fresh post-merge push certification before final canonical
lifecycle closure. Issue
[#217](https://github.com/TarasovArtem/qa-ai-agent/issues/217) remains OPEN; its
closure is reserved for PM/PO after this sync's governed lifecycle completes.
This implementation is not independent LIGHT approval or merge authorization.

*(Historical point-in-time record of the AISEC-6 canonical ROADMAP closure
preparation. Present-day: closure [PR #219](https://github.com/TarasovArtem/qa-ai-agent/pull/219)
merged through `STANDARD_TWO_PARENT` commit
`9148d71c1c586b61c771754ccb3986490e57e4c6`; fresh
[push CI 37582777205](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/37582777205)
on that exact merge SHA completed successfully. Management
[Issue #217](https://github.com/TarasovArtem/qa-ai-agent/issues/217) is
`CLOSED`. The prior `OPEN pending` and closure-gate statements above describe
the pre-merge state of PR #219, **not** pending requirements for current FT0
documentation closure. Research/design PR #218 and ROADMAP closure PR #219
remain distinct.)*

### AISEC-7 closure evidence

```text
Stage:                 AISEC-7 — Adversarial Security Test Harness
Status:                COMPLETE_ON_MAIN
Management Issue:      #222 — OPEN during this ROADMAP closure-sync lifecycle
Implementation PR:     #224 — MERGED
Artifacts:             docs/aisec-7-adversarial-security-test-harness-v1.md
                       test/security/aisec-7/**
merged scope:          16 tracked files / +3916 -0 (parent1 → merge)
final reviewed C2 HEAD: 39a16329423307473c84054aa10e41e81653c493
reviewed TREE:         0334fffb1b7fbdaa9c361548c2fbea43aa807bda
review class:          HEAVY
Architecture HEAVY:    APPROVED / blocking findings = 0
Security HEAVY:        APPROVED / blocking findings = 0
                       (both on exact C2 HEAD 39a16329423307473c84054aa10e41e81653c493 /
                       TREE 0334fffb1b7fbdaa9c361548c2fbea43aa807bda)
owner exact-head disposition: OD-AISEC-7-C2-EXACT-HEAD-DISPOSITION — APPROVED
merge authorization:   OD-AISEC-7-MERGE — APPROVED
merge SHA:             94c4057b6c9f07bf2cb49d92e92a523fa60c5e8d
merge method:          STANDARD_TWO_PARENT
parent1:               114f6aea070cd1fd1d3c71f874a76e88dc25a35b
parent2:               39a16329423307473c84054aa10e41e81653c493
merge TREE:            0334fffb1b7fbdaa9c361548c2fbea43aa807bda
TREE preserved:        YES (merge TREE = reviewed C2 TREE)
fresh post-merge CI:   Cypress E2E Tests / run 37654225673 / run number 577
                       event push / branch main / completed / success
                       exact SHA 94c4057b6c9f07bf2cb49d92e92a523fa60c5e8d
required jobs:         7/7 SUCCESS
post-merge certification: PASS
SEC-01:                RESOLVED ON REVIEWED EXACT HEAD
SEC-02:                RESOLVED ON REVIEWED EXACT HEAD
SEC-03:                RESOLVED
XI-01:                 OPEN / MEDIUM / UNCHANGED
XI-02:                 OPEN / MEDIUM / UNCHANGED
owner disposition (both XI findings):
  IMPLEMENTATION_REQUIRED_BEFORE_CONTROLLED_RELEASE_WHEN_AFFECTED_CAPABILITY_ENABLED
C2-SR-01:              LOW / NON-BLOCKING / UNRESOLVED (carried review debt)
C2-SR-02:              LOW / NON-BLOCKING / UNRESOLVED (carried review debt)
AT-* / PI-* / TB-* disposition changes: NONE
Controlled Release:    NOT APPROVED
full autonomy:         NOT APPROVED
Type & Schema Boundary Audit: NOT_STARTED / NEXT / DISTINCT CONTROLLED-V1 GATE /
                       NOT ACTIVATED
MEM/RAG/LEARN:         NOT ACTIVATED
```

`AISEC-7` delivered the governed Adversarial Security Test Harness, reviewed under
`HEAVY` Architecture and Security review on the exact C2 identities above,
owner-dispositioned at that exact head, separately merge-authorized, merged with a
`STANDARD_TWO_PARENT` merge whose TREE equals the reviewed TREE, and post-merge
certified on a fresh push-event CI run on the exact merge SHA. `SEC-01` and
`SEC-02` are resolved on the reviewed exact head and `SEC-03` is resolved.
`C2-SR-01` and `C2-SR-02` remain `LOW`, non-blocking and **unresolved**: they are
carried review debt, not fixed, closed or waived by `AISEC-7` or this sync.

**Meaning of `AISEC-7` `COMPLETE_ON_MAIN`.** It means the Adversarial Security
Test Harness lifecycle is complete. It does **not** mean:

- the product is secure in every enabled capability;
- Controlled Release is approved;
- `XI-01`/`XI-02` are remediated;
- `AISEC-6` `FI`/`FV` dependencies are all implemented;
- the Type & Schema Boundary Audit has been executed;
- Full Autonomy is approved.

`XI-01` and `XI-02` remain `OPEN / MEDIUM / UNCHANGED` with their immutable
disposition; `AISEC-7` and this sync do not close, waive, re-rate, remediate or
accept risk for either. Until implementation plus independent verification, the
affected capability/path must remain disabled or be constrained by a separately
demonstrated trusted/provenance-bound input contract. No `AT`/`PI`/`TB` finding is
closed, reopened, re-rated or otherwise given a new disposition, and no `ODR`
disposition or `FI`/`FV` workstream is activated.

The Type & Schema Boundary Audit is the canonical next eligible Controlled-v1
gate: `NOT_STARTED / NEXT / NOT ACTIVATED`. `AISEC-7` does not execute, satisfy,
absorb, certify or authorize it; "NEXT" designates eligibility only, and its start
requires its own separate authorization. No `MEM`/`RAG`/`LEARN` stage is
activated. The remaining canonical sequence is unchanged: Type & Schema Boundary
Audit → applicable Controlled-v1 release blockers / required remediations →
Controlled-v1 supported package/API/CLI/productization boundary → `qa-agent-demo`
external E2E validation → QA AI Agent v1.0 Controlled Agent Release → MEM-1 ..
MEM-6 → RAG-1 .. RAG-12 → MEM-7 .. MEM-9 → LEARN-1 .. LEARN-9 → Full Project
Strict Audit → Full-Autonomy productization / release.

Authority for this ROADMAP-only implementation is
`OD-AISEC-7-CANONICAL-CLOSURE-SYNC — APPROVED`. Its review class is `HEAVY` by
explicit Product Owner requirement (not downgraded to `LIGHT` for being
ROADMAP-only). The proposed canonical truth-sync must itself complete PM
identity/scope verification → governed PR → fresh automatic exact-head CI →
fresh independent Architecture/Governance `HEAVY` review and fresh independent
Security/Governance Consistency `HEAVY` review → Product Owner exact-head
disposition → separate merge authorization → `STANDARD_TWO_PARENT` merge → fresh
automatic push-event CI on the exact merge SHA → post-merge certification before
final canonical lifecycle closure. Issue
[#222](https://github.com/TarasovArtem/qa-ai-agent/issues/222) remains OPEN; its
closure is reserved for PM/PO after this sync's governed lifecycle completes.
This implementation is not independent review approval or merge authorization.

*(Historical point-in-time record as of the `AISEC-7` canonical closure sync.
Present-day: that sync merged via PR #225 and Issue #222 is `CLOSED /
COMPLETED`; the Type & Schema Boundary Audit has since run under its own
authorization and is `COMPLETE_ON_MAIN` — see [Type & Schema Boundary Audit
closure evidence](#type--schema-boundary-audit-closure-evidence); `XI-01` and
`XI-02` have since been remediated under their own separate authorization and
are each `CLOSED_ON_MAIN / REMEDIATED` (PR #238), with the `AISEC-7` XI cases
now passing — see [TSB-F04 + TSB-F07 + XI-01 + XI-02 remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence);
`C2-SR-01` and `C2-SR-02` are unchanged.)*

### Type & Schema Boundary Audit closure evidence

```text
Stage:                 Type & Schema Boundary Audit
Status:                COMPLETE_ON_MAIN
                       (implementation merged and post-merge certified;
                       canonical lifecycle closure is pending this ROADMAP
                       sync's own certification)
Management Issue:      #226 — OPEN during this closure-sync lifecycle
Implementation PR:     #227 — MERGED
Artifact:              docs/type-schema-boundary-audit-v1.md
final reviewed HEAD:   fbe68f7b56592d1e18c0615f61c8b8ca841c4174
reviewed TREE:         9a01c6399b982e88c27c01a4994ca54992de74db
exact-head PR CI:      Cypress E2E Tests / run 37768690650 / run number 584
                       event pull_request / exact HEAD
                       fbe68f7b56592d1e18c0615f61c8b8ca841c4174 / 7/7 SUCCESS
audit review class:    HEAVY
Senior Software Developer / Engineer HEAVY: APPROVED
Security HEAVY:        APPROVED
blocking audit-artifact defects: 0
blocking security-audit defects: 0
unauthorized risk acceptance:    NONE
owner exact-head finding disposition:
                       OD-TYPE-SCHEMA-AUDIT-FINDING-DISPOSITION — APPROVED
merge authorization:   OD-TYPE-SCHEMA-AUDIT-MERGE — APPROVED
merge SHA:             7a4e4b9a7d9bab82d4258eee488075b70ba8aa75
merge method:          STANDARD_TWO_PARENT
parent1:               9e09027c1973171b168ae25edbfecae79e4a2dc3
parent2:               fbe68f7b56592d1e18c0615f61c8b8ca841c4174
merge TREE:            9a01c6399b982e88c27c01a4994ca54992de74db
TREE preserved:        YES (merge TREE = reviewed TREE)
post-merge CI:         Cypress E2E Tests / run 37773244861 / run number 585
                       event push / branch main / attempt 1
                       exact merge SHA 7a4e4b9a7d9bab82d4258eee488075b70ba8aa75
                       completed / success / 7/7 SUCCESS
post-merge certification: PASS

Inventory:             439 baseline tracked files
                         55 BOUNDARY_SURFACE
                         47 CONTRACT_MODEL
                         78 BOUNDARY_SUPPORT
                        226 TEST / FIXTURE
                         33 NO_RELEVANT_BOUNDARY
                          0 UNKNOWN
                       180 relevant non-test files
Material boundaries:   46 total
                       16 PASS / 22 PARTIAL / 8 GAP / 0 UNKNOWN / 0 N/A

New product findings:  7 (1 MEDIUM / 6 LOW; all OPEN; all CONDITIONAL)
  (point-in-time at audit certification; present-day
  TSB-F01/TSB-F03/TSB-F04/TSB-F05/TSB-F06/TSB-F07: CLOSED_ON_MAIN /
  REMEDIATED — see TSB-F01 + TSB-F03, TSB-F05, TSB-F06 + ADV-01 and
  TSB-F04 + TSB-F07 + XI-01 + XI-02 remediation closure evidence below;
  TSB-F02 remains OPEN / LOW / CONDITIONAL)
  TSB-F01:             MEDIUM / OPEN / CONDITIONAL
  TSB-F02:             LOW / OPEN / CONDITIONAL
  TSB-F03:             LOW / OPEN / CONDITIONAL
  TSB-F04:             LOW / OPEN / CONDITIONAL
  TSB-F05:             LOW / OPEN / CONDITIONAL
  TSB-F06:             LOW / OPEN / CONDITIONAL
  TSB-F07:             LOW / OPEN / CONDITIONAL
  closed / waived / risk-accepted / remediated: NONE

Existing findings (unchanged by the audit or this sync):
  (point-in-time at audit certification; present-day XI-01/XI-02:
  CLOSED_ON_MAIN / REMEDIATED — see TSB-F04 + TSB-F07 + XI-01 + XI-02
  remediation closure evidence below)
  XI-01:               OPEN / MEDIUM / UNCHANGED
  XI-02:               OPEN / MEDIUM / UNCHANGED
  owner disposition (both XI findings):
    IMPLEMENTATION_REQUIRED_BEFORE_CONTROLLED_RELEASE_WHEN_AFFECTED_CAPABILITY_ENABLED
  C2-SR-01:            LOW / NON-BLOCKING / UNRESOLVED
  C2-SR-02:            LOW / NON-BLOCKING / UNRESOLVED
  TB-01 / TB-10 / TB-15: UNCHANGED

ADV-01:                security advisory (bounded timeout/body-read time
                       behavior); accepted by Product Owner as a downstream
                       TSB-F06 corrective requirement; NOT a separate audit
                       finding; no re-rating of TSB-F06 severity/status
                       (present-day: SATISFIED WITH TSB-F06, PR #235)

Controlled Release:    NOT APPROVED
full autonomy:         NOT APPROVED
MEM/RAG/LEARN:         NOT ACTIVATED
Next mainline stage:   applicable Controlled-v1 release blockers / required
                       remediation — NOT_STARTED / NEXT / NOT ACTIVATED
Closure-sync authority: OD-TYPE-SCHEMA-AUDIT-CANONICAL-CLOSURE — APPROVED
Closure-sync review class: LIGHT
```

The Type & Schema Boundary Audit delivered the repository-wide, non-sampling
audit artifact
[`docs/type-schema-boundary-audit-v1.md`](docs/type-schema-boundary-audit-v1.md),
reviewed under `HEAVY` Senior Software Developer / Engineer and Security review
on the exact identities above, owner-dispositioned at that exact head,
separately merge-authorized, merged with a `STANDARD_TWO_PARENT` merge whose
TREE equals the reviewed TREE, and post-merge certified on a fresh push-event CI
run on the exact merge SHA.

**Meaning of the audit's `COMPLETE_ON_MAIN`.** Audit completion is evidence and
finding classification, **not remediation**. It does **not** mean:

- any `TSB-F01`..`TSB-F07` finding is fixed, closed, waived or risk-accepted —
  at audit certification all seven were `OPEN` and `CONDITIONAL` (point-in-time;
  present-day: `TSB-F01` and `TSB-F03`, later `TSB-F05`, later `TSB-F06`
  (with `ADV-01`), and later `TSB-F04` and `TSB-F07`, have since been
  remediated by their own separate lifecycles and are `CLOSED_ON_MAIN /
  REMEDIATED` — see [TSB-F01 + TSB-F03 remediation closure
  evidence](#tsb-f01--tsb-f03-remediation-closure-evidence), [TSB-F05
  remediation closure evidence](#tsb-f05-remediation-closure-evidence),
  [TSB-F06 + ADV-01 remediation closure
  evidence](#tsb-f06--adv-01-remediation-closure-evidence) and [TSB-F04 +
  TSB-F07 + XI-01 + XI-02 remediation closure
  evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence);
  `TSB-F02` remains `OPEN / LOW / CONDITIONAL`);
- `XI-01`/`XI-02` are remediated or closed (point-in-time; present-day: both
  have since been remediated by their own separate lifecycle and are
  `CLOSED_ON_MAIN / REMEDIATED`, PR #238);
- any capability is authorized for enablement;
- Controlled Release or Full Autonomy is approved.

Disabling or excluding a capability from the Controlled-v1 supported scope is
**not** risk acceptance: it only determines whether a conditional finding is a
release blocker for that release scope, and the finding stays `OPEN`.

**Owner finding disposition (preserved as approved by
`OD-TYPE-SCHEMA-AUDIT-FINDING-DISPOSITION`):**

- `TSB-F01` — implementation required before Controlled v1 when Safe
  Application is enabled; for the target Controlled-v1 Safe Application chain
  it is a **release blocker**. Future corrective review requires `HEAVY`
  Architecture + Security review.
- `TSB-F03` — implementation required before Controlled v1 when Controlled
  Execution is enabled; for target Controlled Execution it is a **release
  blocker**. Preferred sequencing may coordinate `TSB-F01` + `TSB-F03` into one
  consumer-revalidation hardening stream if scope remains justified.
- `TSB-F05` — architecture decision required before implementation; if the
  Controlled-v1 supported surface uses ProjectProfile-consuming capabilities it
  is a **release blocker until architecture decision + remediation**. This
  disposition does **not** authorize breaking public-contract narrowing; any
  compatibility / versioning / deprecation decision or breaking contract change
  requires its own separately governed architecture decision and implementation
  authorization.
- `TSB-F06` — implementation required for every affected network surface
  enabled in Controlled v1; future corrective design includes the `ADV-01`
  bounded-time requirement.
- `TSB-F02` — `OPEN`; deferred as a Controlled-v1 blocker only while no
  supported enabled consumer relies solely on the affected approval gates; if
  such a consumer is introduced it becomes a **release blocker /
  implementation required**.
- `TSB-F04` — if triage / PR reporting is disabled and outside the
  Controlled-v1 supported scope, not a blocker for that release scope; if
  enabled, **release blocker / implementation required before enablement**.
- `TSB-F07` — same triage capability condition as `TSB-F04`; its future
  corrective is coordinated with `XI-01`/`XI-02`, but the scopes remain
  distinct.
- `XI-01`/`XI-02` remain
  `IMPLEMENTATION_REQUIRED_BEFORE_CONTROLLED_RELEASE_WHEN_AFFECTED_CAPABILITY_ENABLED`.

**Preferred remediation sequencing — NOT ACTIVATED.** This is planning /
sequencing only under `WIP = 1` (no parallel engineering streams). It does
**not** authorize implementation and does **not** activate remediation. The
approved preferred order is:

1. `TSB-F01` + `TSB-F03` — authority escalation / Safe Application /
   Controlled Execution hardening;
2. `TSB-F05` — architecture decision first, then implementation only if
   applicable;
3. `TSB-F06` + `ADV-01` — enabled network surfaces and bounded-time
   requirement;
4. `TSB-F02` — only if a dependent supported consumer is introduced;
5. `TSB-F04` + `TSB-F07` + `XI-01` + `XI-02` — before triage capability
   enablement.

This record states no remediation branch, PR, implementation scope or technical
design beyond that approved disposition. *(Present-day: step 1 is
`COMPLETE_ON_MAIN / CLOSED` (PR #230); step 2, `TSB-F05`, is `COMPLETE_ON_MAIN /
CLOSED` (architecture decision PR #232, implementation PR #233); step 3,
`TSB-F06` + `ADV-01`, is `COMPLETE_ON_MAIN / CLOSED` (PR #235); step 4,
`TSB-F02`, remains conditional and its trigger is not currently met; step 5,
`TSB-F04` + `TSB-F07` + `XI-01` + `XI-02`, is `COMPLETE_ON_MAIN / CLOSED`
(architecture decision PR #237, implementation PR #238). The order itself is
unchanged.)*

**Next stage.** Applicable Controlled-v1 release blockers / required
remediations (including the `TSB-F05` architecture decision where applicable)
are the canonical next eligible stage: `NOT_STARTED / NEXT / NOT ACTIVATED`.
"NEXT" designates sequencing eligibility only; each remediation or architecture
decision requires its own separate authorization. This sync starts no
remediation, implements nothing, accepts no risk, authorizes no capability
enablement and changes no package/public API. Controlled-v1 productization
remains `NOT_STARTED`, Controlled Release remains `NOT APPROVED`, and
`MEM`/`RAG`/`LEARN` remain `NOT ACTIVATED`.

Authority for this ROADMAP-only implementation is
`OD-TYPE-SCHEMA-AUDIT-CANONICAL-CLOSURE — APPROVED`; its review class is
`LIGHT` (ROADMAP-only canonical lifecycle/status synchronization; no
executable, runtime, security-enforcement, workflow, package or API surface
change). The proposed canonical truth-sync must itself complete PM
identity/scope verification → governed PR → fresh automatic exact-head CI →
independent `LIGHT` documentation/governance review → separate Product Owner
merge authorization → `STANDARD_TWO_PARENT` merge → fresh automatic push-event
CI on the exact merge SHA → post-merge certification before final canonical
lifecycle closure. Issue
[#226](https://github.com/TarasovArtem/qa-ai-agent/issues/226) remains OPEN
until this ROADMAP sync itself passes review, merge and post-merge
certification; its closure is reserved for PM/PO. This implementation is not
independent review approval or merge authorization.

*(Historical point-in-time record as of the Type & Schema Boundary Audit
canonical closure sync. Present-day: that sync merged via PR #228 and Issue #226
is `CLOSED / COMPLETED`; `TSB-F01` + `TSB-F03` have since been remediated under
their own authorization and are `CLOSED_ON_MAIN / REMEDIATED` — see [TSB-F01 +
TSB-F03 remediation closure
evidence](#tsb-f01--tsb-f03-remediation-closure-evidence); `TSB-F05` has since
also been remediated under its own authorization and is `CLOSED_ON_MAIN /
REMEDIATED` — see [TSB-F05 remediation closure
evidence](#tsb-f05-remediation-closure-evidence); `TSB-F06` (with `ADV-01`
satisfied) has since also been remediated under its own authorization and is
`CLOSED_ON_MAIN / REMEDIATED` — see [TSB-F06 + ADV-01 remediation closure
evidence](#tsb-f06--adv-01-remediation-closure-evidence); `TSB-F04` and
`TSB-F07`, together with the separate `XI-01` and `XI-02` findings, have since
also been remediated under their own authorization and are each
`CLOSED_ON_MAIN / REMEDIATED` — see [TSB-F04 + TSB-F07 + XI-01 + XI-02
remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence).)*

### TSB-F01 + TSB-F03 remediation closure evidence

```text
Stage:                 TSB-F01 + TSB-F03 — Consumer-Side Authority
                       Revalidation Hardening
Status:                COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
                       (canonical lifecycle closure pending this ROADMAP
                       sync's own certification)
Implementation PR:     #230 — MERGED
reviewed HEAD:         6162b8803a3ea148253f94d8d518909a4cec0a51
reviewed TREE:         cbe1a8db3a1d3a75800fbd29340fa0592f834ef6
implementation parent: 814d33205aac1fe10017cbccee7d592d6f7dccbf
exact-head PR CI:      Cypress E2E Tests / run 37812400869 / run number 605
                       event pull_request / exact HEAD
                       6162b8803a3ea148253f94d8d518909a4cec0a51 / 7/7 SUCCESS
Architecture HEAVY:    APPROVED
Security HEAVY:        APPROVED
review disposition:    Architecture MINOR-1 =
                       DEFERRED / NON-BLOCKING REGRESSION-TEST DEBT
merge SHA:             7d9b7f1ee0c263d1c0397b77723d173eb759c665
merge method:          STANDARD_TWO_PARENT
parent1:               814d33205aac1fe10017cbccee7d592d6f7dccbf
parent2:               6162b8803a3ea148253f94d8d518909a4cec0a51
merge TREE:            cbe1a8db3a1d3a75800fbd29340fa0592f834ef6
TREE preserved:        YES (merge TREE = reviewed TREE)
post-merge CI:         Cypress E2E Tests / run 37818254607 / run number 606
                       event push / branch main / attempt 1
                       exact merge SHA 7d9b7f1ee0c263d1c0397b77723d173eb759c665
                       completed / success / 7/7 SUCCESS
post-merge certification: PASS

TSB-F01:               CLOSED_ON_MAIN / REMEDIATED
TSB-F03:               CLOSED_ON_MAIN / REMEDIATED
TSB-F02:               OPEN / LOW / CONDITIONAL (unchanged)
TSB-F04:               OPEN / LOW / CONDITIONAL (unchanged)
TSB-F05:               OPEN / LOW / CONDITIONAL (unchanged)
TSB-F06:               OPEN / LOW / CONDITIONAL (unchanged)
TSB-F07:               OPEN / LOW / CONDITIONAL (unchanged)
present-day totals:    closed/remediated 2 / open/conditional 5
severity re-rating:    NONE

Unchanged (not closed, re-rated, waived or risk-accepted):
  ADV-01, XI-01, XI-02, C2-SR-01, C2-SR-02, H02-C5,
  TB-01, TB-10, TB-15, TB-18, TSB-U02

Controlled-v1 release blockers / remediation:
  step 1: TSB-F01 + TSB-F03   COMPLETE_ON_MAIN / CLOSED
  next:   TSB-F05 — ARCHITECTURE DECISION FIRST
                              NOT_STARTED / NEXT / NOT ACTIVATED
Controlled-v1 productization: NOT_STARTED
Controlled Release:    NOT APPROVED
full autonomy:         NOT APPROVED
MEM/RAG/LEARN:         NOT ACTIVATED
Closure-sync authority: OD-TSB-F01-F03-CANONICAL-CLOSURE — APPROVED
Closure-sync review class: LIGHT
```

**`TSB-F01` closure semantics.** The remediation on `main` establishes
consumer-side `GeneratedChangeSet` authority revalidation, including: an
own-data / accessor-safe snapshot boundary; a closed schema;
construction-contract re-derivation; exact `AutomationPlan` `plannedChanges`
correspondence; duplicate / extra / missing rejection; framework-prefix
enforcement; the shared protected-path policy; CREATE / MODIFY /
base-content semantics; review-package fail-closed rejection; Safe Application
rejection before filesystem mutation; and zero-write adversarial behavior. It
does **not** establish authenticated approval identity or keyed/authenticating
digests, does **not** solve every path-alias class, does **not** provide global
sandboxing and does **not** resolve every `GeneratedChangeSet`-related risk.

**`TSB-F03` closure semantics.** Controlled Execution now validates
`AppliedChangeSetRecord` v1 at consumption: it enforces a closed schema, binds
record changes one-to-one to `GeneratedChangeSet` changes, binds path,
operation, `beforeDigest` and `afterDigest` to the exact approved content,
rejects extra / missing / substituted entries, rejects before execution-target
authority and preserves ZERO SPAWN on mismatch. It does **not** solve
authenticated approval provenance: the independently confirmed forge-both
residual stays within the existing `H02-C5` / `TB-01` / `TB-18` scope.

Closing these two findings does **not** make Safe Application or Controlled
Execution globally risk-free, does not authorize any capability enablement and
changes no other finding's disposition.

**Preserved review debt and observations.** Architecture `MINOR-1` remains
`DEFERRED / NON-BLOCKING REGRESSION-TEST DEBT`: dedicated permanent regression
cases are absent for a forged `automationPlanId` and for an omitted CREATE
`baseContentDigest`. It is not fixed, closed, waived, re-rated or accepted as
risk. Architecture INFO observations preserved: the overall vs. per-entry
`AppliedChangeSetRecord` status relation; the ordering contract follows #23F
construction but is not separately documented in the record schema; bounded
duplicate plan/context validation; snapshot/self-digest ordering before builder
size-bound enforcement. Security INFO observations preserved: the forge-both
residual remains approval-authenticity scope; future direct-validator callers
must not validate a hostile object and then re-read the hostile original;
malformed containers may produce generic fail-closed diagnostics.

**Next stage.** The `TSB-F05` architecture decision is the canonical next
eligible step: `NOT_STARTED / NEXT / NOT ACTIVATED`. The approved later
sequencing is unchanged and not activated: `TSB-F06` + `ADV-01`; then `TSB-F02`
only if its dependent supported consumer becomes applicable; then `TSB-F04` +
`TSB-F07` + `XI-01` + `XI-02` before triage capability enablement. Each requires
its own separate authorization.

Authority for this ROADMAP-only implementation is
`OD-TSB-F01-F03-CANONICAL-CLOSURE — APPROVED`; its review class is `LIGHT`
(ROADMAP-only canonical lifecycle/status synchronization after an already
`HEAVY`-reviewed, merged and post-merge-certified implementation; no executable,
runtime, security-enforcement, workflow, package or API surface change). The
proposed canonical truth-sync must itself complete governed PR → fresh automatic
exact-head CI → independent `LIGHT` documentation/governance review → separate
Product Owner merge authorization → `STANDARD_TWO_PARENT` merge → fresh automatic
push-event CI on the exact merge SHA → post-merge certification before final
canonical lifecycle closure. This implementation is not independent review
approval or merge authorization.

*(Historical point-in-time record as of the `TSB-F01` + `TSB-F03` canonical
closure sync, including its finding table, `closed/remediated 2 /
open/conditional 5` totals and `TSB-F05` "NEXT" designation. Present-day: that
sync merged via PR #231; `TSB-F05` has since completed its architecture decision
(PR #232) and implementation (PR #233) under its own authorization and is
`CLOSED_ON_MAIN / REMEDIATED` — see [TSB-F05 remediation closure
evidence](#tsb-f05-remediation-closure-evidence); `TSB-F06` + `ADV-01` has
since also been remediated (PR #235) and `TSB-F06` is `CLOSED_ON_MAIN /
REMEDIATED` — see [TSB-F06 + ADV-01 remediation closure
evidence](#tsb-f06--adv-01-remediation-closure-evidence); `TSB-F04` +
`TSB-F07` + `XI-01` + `XI-02` has since also been remediated (PR #238) and each
is `CLOSED_ON_MAIN / REMEDIATED` — see [TSB-F04 + TSB-F07 + XI-01 + XI-02
remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence).)*

### TSB-F05 remediation closure evidence

```text
Stage:                 TSB-F05 — strict snapshotting ProjectProfile contract
Status:                COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
                       (canonical lifecycle closure pending this ROADMAP
                       sync's own certification)
Design PR:             #232 — MERGED
                       (merge eeb5e6fcd451e2782339a02ca972a9f90b54fb71;
                       post-merge CI run 37907343893 / run number 611
                       event push / 7/7 SUCCESS)
Governing design:      docs/tsb-f05-project-profile-contract-decision-v1.md
Implementation PR:     #233 — MERGED
reviewed HEAD:         5a776dcf780f7ad6c0c9888b7801b3f078736bca
reviewed TREE:         7836c4a4373dc60e57e08d292490c6f59b51fba5
implementation base:   eeb5e6fcd451e2782339a02ca972a9f90b54fb71
exact-head PR CI:      Cypress E2E Tests / run 37913321603 / run number 612
                       event pull_request / exact HEAD
                       5a776dcf780f7ad6c0c9888b7801b3f078736bca
                       completed / success / 7/7 SUCCESS
Architecture HEAVY:    APPROVED_WITH_NON_BLOCKING_FINDINGS
Security HEAVY:        APPROVED_WITH_NON_BLOCKING_FINDINGS
blocking findings:     0
merge SHA:             78356eee700df81517f36ba454a9794cf7170a83
merge method:          STANDARD_TWO_PARENT
parent1:               eeb5e6fcd451e2782339a02ca972a9f90b54fb71
parent2:               5a776dcf780f7ad6c0c9888b7801b3f078736bca
merge TREE:            7836c4a4373dc60e57e08d292490c6f59b51fba5
TREE preserved:        YES (merge TREE = reviewed TREE)
post-merge CI:         Cypress E2E Tests / run 37926677869 / run number 613
                       event push / branch main / attempt 1
                       exact merge SHA 78356eee700df81517f36ba454a9794cf7170a83
                       completed / success / 7/7 SUCCESS
post-merge certification: PASS

TSB-F01:               CLOSED_ON_MAIN / REMEDIATED (PR #230; unchanged)
TSB-F03:               CLOSED_ON_MAIN / REMEDIATED (PR #230; unchanged)
TSB-F05:               CLOSED_ON_MAIN / REMEDIATED
TSB-F02:               OPEN / LOW / CONDITIONAL (unchanged)
TSB-F04:               OPEN / LOW / CONDITIONAL (unchanged)
TSB-F06:               OPEN / LOW / CONDITIONAL (unchanged)
TSB-F07:               OPEN / LOW / CONDITIONAL (unchanged)
present-day totals:    closed/remediated 3 / open/conditional 4
severity re-rating:    NONE

Preserved review findings (OPEN / PRESERVED; not closed, waived,
re-rated or risk-accepted):
  Architecture INFO:   ARCH-I1, ARCH-I2, ARCH-I3, ARCH-I4
  Security INFO:       SEC-I1, SEC-I2, SEC-I3, SEC-I4

Unchanged (not closed, re-rated, waived or risk-accepted):
  ADV-01, XI-01, XI-02, C2-SR-01, C2-SR-02, H02-C5,
  TB-01, TB-10, TB-15, TB-18, TSB-U02,
  Architecture MINOR-1 (TSB-F01/F03; DEFERRED / NON-BLOCKING
  REGRESSION-TEST DEBT), AISEC-6 SADR / FI / FV future dependencies

Controlled-v1 release blockers / remediation:
  step 1: TSB-F01 + TSB-F03   COMPLETE_ON_MAIN / CLOSED
  step 2: TSB-F05             COMPLETE_ON_MAIN / CLOSED
  next:   TSB-F06 + ADV-01    NOT_STARTED / NEXT / NOT ACTIVATED
Controlled-v1 productization: NOT_STARTED
qa-agent-demo external E2E validation: NOT_STARTED
Controlled Release:    NOT APPROVED
full autonomy:         NOT APPROVED
MEM/RAG/LEARN:         NOT_STARTED / NOT ACTIVATED
Closure-sync authority: Product Owner authorization of the TSB-F05 canonical
                       closure lifecycle — APPROVED
Closure-sync review class: LIGHT
```

**`TSB-F05` closure semantics.** The remediation on `main` establishes the
approved ProjectProfile D1 contract recorded in
[`docs/tsb-f05-project-profile-contract-decision-v1.md`](docs/tsb-f05-project-profile-contract-decision-v1.md),
including: strict central ProjectProfile inspection; rejection of hostile
Proxy / accessor / descriptor forms; a closed top-level contract; a strict
`knownProjectConstraints` array contract; bounded strings and bounded
diagnostics; single-read semantics; detached authoritative snapshots with deep
freeze; migration of the governed ProjectProfile consumers to the central
boundary; installed-package adversarial proof; and Package Surface v3 behavior
for ProjectProfile.
[`docs/package-surface-v3.md`](docs/package-surface-v3.md) supersedes
[`docs/package-surface-v2.md`](docs/package-surface-v2.md) **only** for
ProjectProfile (`assertValidProjectProfile`) behavior; v2 remains authoritative
for every other part of the package surface.

Closing `TSB-F05` does **not** mean: that every repository trust boundary is
fixed; that all `TSB` findings are closed; that Unicode / bidi / surrogate
hardening beyond the approved D1 scope is complete; that repository-root /
context binding is solved; that approval provenance / authentication is solved;
that `XI-01`/`XI-02` are remediated; or that Controlled Release or Full Autonomy
is approved. It authorizes no capability enablement and changes no other
finding's disposition.

**Preserved review findings.** The exact-head `HEAVY` reviews of PR #233
recorded zero blocking findings and eight INFO observations, all preserved
`OPEN` without closure, waiver, re-rating or risk acceptance. Architecture:
`ARCH-I1` — `docs/package-surface-v2.md` still reads `Status: CURRENT` without a
v3 pointer, and docs indexes do not list v3; `ARCH-I2` — the v3 "Not
root-exported" table lists the root-exported assert; `ARCH-I3` — an
already-authoritative snapshot is re-inspected (idempotently) in
`buildFailureReport` / `computeRelevantKnowledge` / `buildSystemPrompt`;
`ARCH-I4` — a residual dead `isPlainObject` guard remains in the #22
`buildPositiveProjection`. Security: `SEC-I1` — unknown key names are echoed in
diagnostics (bounded and escaped; design-approved); `SEC-I2` — the private
`buildFailureReport` default parameter performs a read-only history read before
the body assert; `SEC-I3` — `automation-plan-generator` revalidates
`RepositoryContext.guidance` more weakly than D1 (unchanged, outside the D1
consumer scope); `SEC-I4` — cross-realm objects/arrays are rejected
(fail-closed). Package-surface documents are not modified by this sync, and
`ARCH-I1`/`ARCH-I2` are not resolved here.

**Next stage.** `TSB-F06` + `ADV-01` is the canonical next eligible step:
`NOT_STARTED / NEXT / NOT ACTIVATED`, eligible only after this closure sync's own
certified lifecycle completes. The approved later sequencing is unchanged and
not activated: `TSB-F02` only if its dependent supported consumer becomes
applicable; then `TSB-F04` + `TSB-F07` + `XI-01` + `XI-02` before triage
capability enablement. Each requires its own separate authorization.

Authority for this ROADMAP-only implementation is the Product Owner's
authorization of the `TSB-F05` canonical closure lifecycle; its review class is
`LIGHT` (ROADMAP-only canonical lifecycle/status synchronization after an
already `HEAVY`-reviewed, merged and post-merge-certified implementation; no
executable, runtime, security-enforcement, workflow, package or API surface
change). The proposed canonical truth-sync must itself complete governed PR →
fresh automatic exact-head CI → independent `LIGHT` documentation/governance
review → separate Product Owner merge authorization → `STANDARD_TWO_PARENT`
merge → fresh automatic push-event CI on the exact merge SHA → post-merge
certification before final canonical lifecycle closure. This implementation is
not independent review approval or merge authorization.

*(Historical point-in-time record as of the `TSB-F05` canonical closure sync,
including its finding table, `closed/remediated 3 / open/conditional 4` totals,
`ADV-01` "unchanged" listing and `TSB-F06` + `ADV-01` "NEXT" designation.
Present-day: that sync merged via PR #234 (merge
`d37bcda2479c8d2edce6bdfb8d51b6d419d5327b`; push-event CI run 37930373141 / run
number 615 SUCCESS); `TSB-F06` + `ADV-01` has since been implemented under its
own authorization and `TSB-F06` is `CLOSED_ON_MAIN / REMEDIATED` with `ADV-01`
satisfied — see [TSB-F06 + ADV-01 remediation closure
evidence](#tsb-f06--adv-01-remediation-closure-evidence); `TSB-F04` +
`TSB-F07` + `XI-01` + `XI-02` has since also been remediated (PR #238) and each
is `CLOSED_ON_MAIN / REMEDIATED` — see [TSB-F04 + TSB-F07 + XI-01 + XI-02
remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence).)*

### TSB-F06 + ADV-01 remediation closure evidence

```text
Stage:                 TSB-F06 + ADV-01 — bounded remote-response /
                       triage-text availability corrective
Status:                COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
                       (canonical lifecycle closure pending this ROADMAP
                       sync's own certification)
Authority:             OD-TSB-F06-ADV-01 — APPROVED
Implementation PR:     #235 — MERGED
reviewed HEAD:         b2139fda8d195b754d4c4c00e91081ebfd4c9f71
reviewed TREE:         57f9dd0c4d2b6e051271a92ff44642a1cfb2a2cd
implementation base:   d37bcda2479c8d2edce6bdfb8d51b6d419d5327b
C0:                    937d5e96a5d2c4577fbea9448103e38ab972a01f
                       (CI run 37935259246 / run number 616 / failure:
                       0 test failures, stall tests cancelled; C0 was
                       not itself approved)
C1:                    b2139fda8d195b754d4c4c00e91081ebfd4c9f71
                       test-only CI corrective (tests only; no production
                       code changed); accepted by governance and by both
                       independent HEAVY reviews at this exact HEAD
exact-head PR CI:      Cypress E2E Tests / run 37936073237 / run number 617
                       event pull_request / exact HEAD
                       b2139fda8d195b754d4c4c00e91081ebfd4c9f71
                       completed / success / 7/7 SUCCESS
Architecture HEAVY:    APPROVED_WITH_NON_BLOCKING_FINDINGS
Security HEAVY:        APPROVED_WITH_NON_BLOCKING_FINDINGS
blocking findings:     0
merge SHA:             30bca0183f1ffe75f87db9694f5e91a914ed4d73
merge method:          STANDARD_TWO_PARENT
parent1:               d37bcda2479c8d2edce6bdfb8d51b6d419d5327b
parent2:               b2139fda8d195b754d4c4c00e91081ebfd4c9f71
merge TREE:            57f9dd0c4d2b6e051271a92ff44642a1cfb2a2cd
TREE preserved:        YES (merge TREE = reviewed TREE)
post-merge CI:         Cypress E2E Tests / run 37943496977 / run number 618
                       event push / branch main / attempt 1
                       exact merge SHA 30bca0183f1ffe75f87db9694f5e91a914ed4d73
                       completed / success / 7/7 SUCCESS
post-merge certification: PASS

TSB-F01:               CLOSED_ON_MAIN / REMEDIATED (PR #230; unchanged)
TSB-F03:               CLOSED_ON_MAIN / REMEDIATED (PR #230; unchanged)
TSB-F05:               CLOSED_ON_MAIN / REMEDIATED (PR #233; unchanged)
TSB-F06:               CLOSED_ON_MAIN / REMEDIATED
TSB-F02:               OPEN / LOW / CONDITIONAL (unchanged; condition not
                       currently triggered)
TSB-F04:               OPEN / LOW / CONDITIONAL (unchanged)
TSB-F07:               OPEN / LOW / CONDITIONAL (unchanged)
present-day totals:    closed/remediated 4 / open/conditional 3
severity re-rating:    NONE
ADV-01:                SATISFIED WITH TSB-F06; not a separate Type & Schema
                       Boundary Audit finding; not counted in TSB totals

Preserved review findings (OPEN / PRESERVED; not closed, waived,
re-rated or risk-accepted):
  Architecture INFO:   ARCH-F06-I1, ARCH-F06-I2, ARCH-F06-I3, ARCH-F06-I4
  Security INFO:       SEC-F06-I1 (pre-existing; not introduced by PR #235;
                       outside TSB-F06 scope; future governance intake)
  Earlier lifecycles:  ARCH-I1..ARCH-I4, SEC-I1..SEC-I4 (TSB-F05; unchanged)

Unchanged (not closed, re-rated, waived or risk-accepted):
  XI-01, XI-02, C2-SR-01, C2-SR-02, H02-C5,
  TB-01, TB-05, TB-10, TB-15, TB-16, TB-18, TB-19, AT-04, U-03, TSB-U02,
  Architecture MINOR-1 (TSB-F01/F03; DEFERRED / NON-BLOCKING
  REGRESSION-TEST DEBT), AISEC-6 SADR / FI / FV future dependencies

Controlled-v1 release blockers / remediation:
  step 1: TSB-F01 + TSB-F03   COMPLETE_ON_MAIN / CLOSED
  step 2: TSB-F05             COMPLETE_ON_MAIN / CLOSED
  step 3: TSB-F06 + ADV-01    COMPLETE_ON_MAIN / CLOSED
  step 4: TSB-F02             OPEN / LOW / CONDITIONAL — condition not
                              currently triggered
  next:   TSB-F04 + TSB-F07 + XI-01 + XI-02
                              NOT_STARTED / NEXT / NOT ACTIVATED
Controlled-v1 productization: NOT_STARTED
qa-agent-demo external E2E validation: NOT_STARTED
Controlled Release:    NOT APPROVED
full autonomy:         NOT APPROVED
MEM/RAG/LEARN:         NOT_STARTED / NOT ACTIVATED
Closure-sync authority: OD-TSB-F06-CANONICAL-CLOSURE — APPROVED
Closure-sync review class: LIGHT
```

**`TSB-F06` closure semantics.** The remediation on `main` establishes bounded
availability behavior over `TSB-F06`'s canonical affected surfaces: bounded
acquisition of remote response bodies; byte limits enforced before complete
buffering or parsing; exact-cap acceptance and over-cap rejection; deterministic
body-read deadlines; bounded stalled-body, slow-drip and endless-response
behavior; decoded-byte protection for compressed / decompressed response
payloads; and bounded triage model text before fence stripping / JSON parse.
Package / public exports are unchanged. `ADV-01`'s bounded timeout / body-read
time requirement is incorporated into and satisfied by this `TSB-F06`
remediation; `ADV-01` is not a separate audit finding.

Closing `TSB-F06` does **not** mean: that remote hosts are trusted; that `TB-15`
is closed; that every response-related threat is solved; that all JSON
CPU-complexity risks are eliminated; that triage has a closed output schema;
that `TSB-F04` or `TSB-F07` is closed; that `XI-01`/`XI-02` are closed; that all
`TSB` findings are closed; or that Controlled Release (or Full Autonomy) is
approved. It authorizes no capability enablement and changes no other finding's
disposition.

**Preserved review findings.** The exact-head `HEAVY` reviews of PR #235
recorded zero blocking findings and five INFO observations, all preserved
`OPEN` without closure, waiver, re-rating or risk acceptance. Architecture:
`ARCH-F06-I1` — the Azure aggregate / batch transport cap is a bounded,
fail-closed operational limitation; `ARCH-F06-I2` — strict UTF-8 decoding is an
accepted compatibility narrowing / fail-closed hardening; `ARCH-F06-I3` — a
compressed response's `Content-Length` near the cap can be conservatively
rejected early; `ARCH-F06-I4` — `collect-history` concurrent memory use is
bounded but potentially material. Security: `SEC-F06-I1` — the existing triage
invalid-JSON diagnostic path can place a short attacker-controlled fragment of
model output into CI stderr via the native `JSON.parse` error message. It
predates PR #235, was not introduced by it, lies outside `TSB-F06`'s canonical
remediation scope and is not a reason to reopen `TSB-F06`; it remains future
governance intake. It is naturally related to later `TSB-F04` work but is
**not** merged into `TSB-F04` and is **not** authorized by this record.

#### TSB-F02 conditional-trigger check at the TSB-F06 closure sync

`TSB-F02`'s owner disposition makes it a Controlled-v1 blocker only if a
supported enabled consumer other than #23F application relies on
`validateApprovedGeneratedChangeSetReview` or `validateApprovedTestDesignReview`
without independent per-decision checks (see
[`docs/type-schema-boundary-audit-v1.md`](docs/type-schema-boundary-audit-v1.md),
`TSB-F02`). On `main` `30bca0183f1ffe75f87db9694f5e91a914ed4d73`:

- the only runtime caller of either gate is #23F
  `scripts/ai/test-automation/change-set-application.js`, which independently
  re-requires per-change APPROVE decisions (`verifyApprovedChangeBinding`) after
  the gate — the consumer the audit explicitly exempts;
- `validateApprovedTestDesignReview` has no runtime caller; the evaluation
  scorer imports only the record builder, as an observational measurement and
  not an authorization path;
- neither gate is root-exported, and both modules' directories
  (`scripts/ai/test-automation`, `scripts/ai/generative-test-design`) are
  excluded from the published package `files`;
- the Controlled-v1 supported high-level surface does not yet exist
  (Controlled-v1 productization is `NOT_STARTED`).

Result: the `TSB-F02` trigger is **not currently met**. `TSB-F02` stays `OPEN /
LOW / CONDITIONAL` (not closed, waived, re-rated or risk-accepted), and if such
a consumer is later introduced (including by Controlled-v1 productization),
`TSB-F02` becomes a release blocker / implementation required before that
consumer is enabled.

**Next stage.** `TSB-F04` + `TSB-F07` + `XI-01` + `XI-02` is the canonical next
eligible step: `NOT_STARTED / NEXT / NOT ACTIVATED`, eligible only after this
closure sync's own certified lifecycle completes and only under its own separate
authorization. "NEXT" designates sequencing eligibility only; this record
creates no branch, Issue, design or implementation for it and does not
authorize it.

Authority for this ROADMAP-only implementation is
`OD-TSB-F06-CANONICAL-CLOSURE — APPROVED`; its review class is `LIGHT`
(ROADMAP-only canonical lifecycle/status synchronization after an already
`HEAVY`-reviewed, merged and post-merge-certified implementation; no
executable, runtime, security-enforcement, workflow, package or API surface
change). The proposed canonical truth-sync must itself complete governed PR →
fresh automatic exact-head CI → independent `LIGHT` documentation/governance
review → separate Product Owner merge authorization → `STANDARD_TWO_PARENT`
merge → fresh automatic push-event CI on the exact merge SHA → post-merge
certification before final canonical lifecycle closure. This implementation is
not independent review approval or merge authorization.

*(Historical point-in-time record as of the `TSB-F06` + `ADV-01` canonical
closure sync, including its finding table, `closed/remediated 4 /
open/conditional 3` totals, `XI-01`/`XI-02` "unchanged" listing and `TSB-F04` +
`TSB-F07` + `XI-01` + `XI-02` "NEXT" designation. Present-day: that sync merged
via PR #236 (merge `acf127024ea1fe76eb9945e8bbf26d32b54cb772`; push-event CI
run 37947681273 / run number 620 SUCCESS); `TSB-F04` + `TSB-F07` + `XI-01` +
`XI-02` has since completed its architecture decision (PR #237) and
implementation (PR #238) under its own authorization, and each of the four is
`CLOSED_ON_MAIN / REMEDIATED` — see [TSB-F04 + TSB-F07 + XI-01 + XI-02
remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence).
`ARCH-F06-I1`..`ARCH-F06-I4` and `SEC-F06-I1` remain `OPEN / PRESERVED`.)*

### TSB-F04 + TSB-F07 + XI-01 + XI-02 remediation closure evidence

This is historical point-in-time evidence of PR #238 and its canonical
closure sync. Its productization `NOT_STARTED` and next-stage annotations
describe that earlier certification, not the current state. Current stages
and sequence are recorded in the Stage 4 certification block above.

```text
Stage:                 TSB-F04 + TSB-F07 + XI-01 + XI-02 — canonical triage
                       trust-boundary remediation (closed provider-result
                       contract; closed persisted context contract; current-
                       invocation binding; closed separate History contract)
Status:                COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
                       (canonical lifecycle closure pending this ROADMAP
                       sync's own certification)

Design PR:             #237 — MERGED
governing design:      docs/triage-boundary-contract-decision-v1.md
design authority:      OD-TRIAGE-BOUNDARY-DESIGN, -C1, -C2 — APPROVED
final reviewed design HEAD: f93468870dc0302c419aeebe1e6819455d638f32 (C2)
final reviewed design TREE: cdd29c6a1d365fa6feffcf1c154630e9d6812c3a
design Architecture HEAVY: APPROVED_WITH_NON_BLOCKING_FINDINGS (C2)
design Security HEAVY: APPROVED_WITH_NON_BLOCKING_FINDINGS (C2)
design merge SHA:      00074717072e3471ff3e35b63ef3ee68ded2057f
design post-merge CI:  Cypress E2E Tests / run 37958667400 / run number 624
                       event push / exact SHA
                       00074717072e3471ff3e35b63ef3ee68ded2057f
                       completed / success / 7/7 SUCCESS

Implementation PR:     #238 — MERGED
reviewed HEAD:         878e9648c9e5fbdb3e16ac167ba29cd71cd13ba5
reviewed TREE:         7b6ca33d4afb85899dfcf2d545a007799f247729
implementation base:   00074717072e3471ff3e35b63ef3ee68ded2057f
exact-head PR CI:      Cypress E2E Tests / run 37965902929 / run number 625
                       event pull_request / exact HEAD
                       878e9648c9e5fbdb3e16ac167ba29cd71cd13ba5
                       completed / success / 7/7 SUCCESS
Architecture / Software Engineering HEAVY:
                       APPROVED_WITH_NON_BLOCKING_FINDINGS
Security HEAVY:        APPROVED_WITH_NON_BLOCKING_FINDINGS
blocking findings:     0
merge SHA:             8aa7c5191e662942f1d73539c740904d385c646d
merge method:          STANDARD_TWO_PARENT
parent1:               00074717072e3471ff3e35b63ef3ee68ded2057f
parent2:               878e9648c9e5fbdb3e16ac167ba29cd71cd13ba5
merge TREE:            7b6ca33d4afb85899dfcf2d545a007799f247729
TREE preserved:        YES (merge TREE = reviewed TREE)
post-merge CI:         Cypress E2E Tests / run 38043445498 / run number 626
                       event push / branch main
                       exact merge SHA 8aa7c5191e662942f1d73539c740904d385c646d
                       completed / success / 7/7 required jobs SUCCESS
post-merge certification: PASS

Finding transitions (four separate identities; not collapsed):
  TSB-F04:             OPEN / LOW / CONDITIONAL
                       → CLOSED_ON_MAIN / REMEDIATED / POST-MERGE CERTIFIED
  TSB-F07:             OPEN / LOW / CONDITIONAL
                       → CLOSED_ON_MAIN / REMEDIATED / POST-MERGE CERTIFIED
  XI-01:               OPEN / MEDIUM / UNCHANGED
                       → CLOSED_ON_MAIN / REMEDIATED / POST-MERGE CERTIFIED
  XI-02:               OPEN / MEDIUM / UNCHANGED
                       → CLOSED_ON_MAIN / REMEDIATED / POST-MERGE CERTIFIED
severity re-rating:    NONE

Type & Schema Boundary Audit findings (present-day):
  TSB-F01:             CLOSED_ON_MAIN / REMEDIATED (PR #230; unchanged)
  TSB-F03:             CLOSED_ON_MAIN / REMEDIATED (PR #230; unchanged)
  TSB-F05:             CLOSED_ON_MAIN / REMEDIATED (PR #233; unchanged)
  TSB-F06:             CLOSED_ON_MAIN / REMEDIATED (PR #235; unchanged)
  TSB-F04:             CLOSED_ON_MAIN / REMEDIATED (PR #238)
  TSB-F07:             CLOSED_ON_MAIN / REMEDIATED (PR #238)
  TSB-F02:             OPEN / LOW / CONDITIONAL (unchanged; trigger FALSE)
present-day totals:    closed/remediated 6 / open/conditional 1
ADV-01:                SATISFIED WITH TSB-F06; NOT A SEPARATE TSB FINDING;
                       not counted in TSB totals
XI findings:           separate from the seven TSB findings; not counted in
                       TSB totals
  XI-01:               CLOSED_ON_MAIN / REMEDIATED
  XI-02:               CLOSED_ON_MAIN / REMEDIATED

SEC-F06-I1:            OPEN / PRESERVED / OUTSIDE SCOPE (unchanged; not
                       remediated, absorbed or merged into TSB-F04)

Preserved non-blocking review debt (OPEN / PRESERVED; not closed, waived,
re-rated, risk-accepted or represented as resolved):
  Implementation Architecture MINOR:
                       ARCH-IMPL-m01 (producer-side total-context byte cap
                       asymmetry; Security HEAVY: ACCEPTABLE_NON_BLOCKING)
  Implementation Architecture INFO (6; preserved as recorded by the
                       Architecture HEAVY review, without separate IDs)
  Implementation Security INFO:
                       SEC-IMPL-I01, SEC-IMPL-I02, SEC-IMPL-I03, SEC-IMPL-I04
  Design Security INFO (C2):
                       SEC-C2-I01, SEC-C2-I02, SEC-C2-I03, SEC-C2-I04,
                       SEC-C2-I05, SEC-C2-I06, SEC-C2-I07
  Earlier lifecycles:  ARCH-F06-I1..ARCH-F06-I4 (TSB-F06; unchanged),
                       ARCH-I1..ARCH-I4, SEC-I1..SEC-I4 (TSB-F05; unchanged)

Unchanged (not closed, re-rated, waived or risk-accepted):
  C2-SR-01, C2-SR-02, H02-C5,
  TB-01, TB-05, TB-10, TB-15, TB-16, TB-18, TB-19, AT-04, U-03, TSB-U02,
  Architecture MINOR-1 (TSB-F01/F03; DEFERRED / NON-BLOCKING
  REGRESSION-TEST DEBT), AISEC-6 SADR / ODR / FI / FV future dependencies,
  AISEC-7 target cases H01-T, H05-T, H06-T (IMPLEMENTATION_BLOCKED)

Controlled-v1 release blockers / remediation:
  step 1: TSB-F01 + TSB-F03   COMPLETE_ON_MAIN / CLOSED
  step 2: TSB-F05             COMPLETE_ON_MAIN / CLOSED
  step 3: TSB-F06 + ADV-01    COMPLETE_ON_MAIN / CLOSED
  step 4: TSB-F02             OPEN / LOW / CONDITIONAL — trigger FALSE
  step 5: TSB-F04 + TSB-F07 + XI-01 + XI-02
                              COMPLETE_ON_MAIN / CLOSED / REMEDIATED /
                              POST-MERGE CERTIFIED
next eligible:         Controlled-v1 supported package/API/CLI/
                       productization boundary
                       NOT_STARTED / NEXT / NOT ACTIVATED
qa-agent-demo external E2E validation: NOT_STARTED
Controlled Release:    NOT APPROVED
full autonomy:         NOT APPROVED
MEM/RAG/LEARN:         NOT_STARTED / NOT ACTIVATED
Closure-sync authority: OD-TRIAGE-BOUNDARY-CANONICAL-CLOSURE — APPROVED
Closure-sync review class: LIGHT
```

**Closure semantics (per finding).** Following the design's finding-to-control
traceability, no finding closes merely as a side effect of another control:

- `TSB-F04` — the triage provider result is validated against a closed, bounded
  schema with exact result cardinality and exact result-to-failed-test binding;
  stale, duplicate, missing and unknown results are rejected, and the reported
  test identity is reconstructed from the locally validated failure snapshot
  before any report is persisted.
- `TSB-F07` — the persisted non-History `context.json` follows a versioned,
  closed, bounded contract with real Cypress / Playwright variants, field /
  count / total-artifact bounds, snapshots and fail-closed producer and consumer
  validation.
- `XI-01` — persisted context is bound to independently trusted current
  invocation state under two explicit modes with no implicit fallback:
  `github-actions-v1` (repository / commit SHA / run id / run attempt
  freshness) and `local-v1` (a fresh orchestrator-supplied invocation id);
  contradictory mode state fails closed, and FULL PROJECT INDEPENDENCE / local
  execution remains supported.
- `XI-02` — History is a closed separate `history.json` contract with
  project / framework eligibility and bounded metrics; embedded
  `context.history` is rejected, and one validated History projection feeds both
  prompt and report.

The `AISEC-7` current cases `H01-C1`, `H05-C1`, `H05-C2`, `H06-C1` and `H06-C2`
now record `PASS` on `main`. Package / root exports are unchanged; the new
`scripts/ai/triage-boundary-contract.js` authority is internal.

Closing these four findings does **not** mean: that triage is globally
risk-free; that the invocation binding is authentication (it establishes
label consistency and freshness, not producer authenticity); that the
`AISEC-7` target cases `H01-T` / `H05-T` / `H06-T` or the `AISEC-6` `FI` /
`FV` dependencies (an authenticated principal → project → repository → root →
run join) are satisfied; that `TSB-F02` or `SEC-F06-I1` is resolved; that the
Architecture / Security INFO observations above are resolved; that any
capability is authorized for enablement; that Controlled-v1 productization,
`qa-agent-demo` validation or any `MEM`/`RAG`/`LEARN` stage has started; or that
Controlled Release or Full Autonomy is approved.

**Preserved review debt.** The exact-head `HEAVY` reviews of PR #238 recorded
zero blocking findings. Architecture: `ARCH-IMPL-m01` — the context collector
and browser-context aggregator do not check the analyzer's total context byte
cap on their own output, so producer-valid context can be rejected by the
analyzer as too large (the Security review classified this
`ACCEPTABLE_NON_BLOCKING`: availability of advisory triage only, controlled by
the same principal that controls the job); six INFO observations — CI exercised
only the zero-failure triage branch; a refused aggregation leaves the previous
Playwright `context.json` in place; an ad hoc diagnostic code and a duplicated
truncation-marker literal; the report test-identity title may now be `null`;
custom adapter extras are now rejected; operator consequences of "Re-run failed
jobs" are not documented. Security: `SEC-IMPL-I01` — the aggregator still reads
browser-input JSON without a byte bound (pre-existing; the analyzer re-reads
through the bounded reader); `SEC-IMPL-I02` — relevant-file caps count UTF-16
code units rather than bytes; `SEC-IMPL-I03` — `SECURITY.md` still states that
adapters may attach arbitrary extra fields, which now fail closed;
`SEC-IMPL-I04` — diagnostics may echo bounded alphanumeric key names (never
values) from provider or persisted input. The design-stage Security INFO
observations `SEC-C2-I01`..`SEC-C2-I07` (binding gives freshness, not
authenticity; local invocation-id reuse is an accepted residual; partial re-run
fails closed; History is not freshness-bound and remains advisory; new
diagnostics must not echo persisted values; a stale local `ai-report.json` can
remain; numeric caps recorded) are carried forward unchanged. All of the above
remain `OPEN / PRESERVED` downstream observations / debt under their existing
classifications; none is closed, waived, re-rated or risk-accepted by this
record.

#### TSB-F02 conditional-trigger re-check at the triage-boundary closure sync

PR #238 changed no caller of `validateApprovedGeneratedChangeSetReview` or
`validateApprovedTestDesignReview`: no file under
`scripts/ai/test-automation/` or `scripts/ai/generative-test-design/` is in its
diff, root / package exports are unchanged, and the Controlled-v1 supported
high-level surface still does not exist. The finding of the [TSB-F02
conditional-trigger
check](#tsb-f02-conditional-trigger-check-at-the-tsb-f06-closure-sync) therefore
holds on `main` `8aa7c5191e662942f1d73539c740904d385c646d`: the trigger is
**FALSE**, and `TSB-F02` stays `OPEN / LOW / CONDITIONAL` (not closed, waived,
re-rated or risk-accepted). If a dependent supported consumer is later
introduced (including by Controlled-v1 productization), `TSB-F02` becomes a
release blocker / implementation required before that consumer is enabled.

**Next stage.** The Controlled-v1 supported package/API/CLI/productization
boundary is the canonical next eligible step: `NOT_STARTED / NEXT / NOT
ACTIVATED`, eligible only after this closure sync's own certified lifecycle
completes and only under its own separate authorization. "NEXT" designates
sequencing eligibility only; this record creates no branch, Issue, design or
implementation for it and does not authorize it.

Authority for this ROADMAP-only implementation is
`OD-TRIAGE-BOUNDARY-CANONICAL-CLOSURE — APPROVED`; its review class is `LIGHT`
(documentation/governance-only canonical lifecycle synchronization after an
already `HEAVY`-reviewed, merged and post-merge-certified implementation; no
executable, runtime, security-enforcement, workflow, package or API surface
change). The proposed canonical ROADMAP closure becomes final lifecycle truth
only after this documentation-only closure PR itself completes fresh automatic
exact-head CI → independent `LIGHT` documentation/governance review → separate
Product Owner merge authorization → `STANDARD_TWO_PARENT` merge → fresh
automatic push-event CI on the exact merge SHA → post-merge certification. This
implementation is not independent review approval or merge authorization.

### GOV-AUTO-1 design/reconciliation evidence

This section records the point-in-time state at that certification. Later-wave
status and dependency availability below describe that time; for current stage
closure, see [Wave 5 / Stage 1G closure evidence](#gov-auto-1-wave-5--stage-1g-closure-evidence).

```text
GOV-AUTO-1 DESIGN/RECONCILIATION: MERGED + POST-MERGE CERTIFIED
GOV-AUTO-1 IMPLEMENTATION (at design closure):  NOT_STARTED
                                  (historical; superseded -- Wave 0 has since been
                                  merged + certified, see the Wave 0 evidence below;
                                  overall stage then NOT COMPLETE_ON_MAIN)
Artifact:         docs/gov-auto-1-design-reconciliation-v1.md

design PR:         #185
approved HEAD:     3c6f99970ac92c1f98a1383237a3ed23a2ea697c
approved TREE:     f9ea9ee0d5636ecee59dfce516fcbc38ec2ed1a1
merge SHA:         4b8d9cccc325ffd2b0ce49868bf4ca7b606356af
merge method:      standard two-parent (merge TREE == approved TREE)
                   parent1 d53580f6e1cf08631f994d754c80ededda535a40
                   parent2 3c6f99970ac92c1f98a1383237a3ed23a2ea697c
pre-merge CI:      run 36102469572 (event pull_request, exact approved HEAD) --
                   attempt 1, 7/7, CLEAN_FIRST_PASS
post-merge CI:     run 36105646213 (event push, exact merge SHA) --
                   attempt 1, 7/7, CLEAN_FIRST_PASS

C7 independent re-review:  APPROVED
                   Senior Software Developer PASS; Security PASS; Governance PASS
review-chain independence: LIMITED throughout -- same-session role separation
                           (the HEAVY review chain, C7 approval included)
findings at approval:      B0 / H0 / M0 / L0; INFO 3 (non-blocking); L-11 CLOSED
zero-open-blocking-design-defect: PASS

selected relationship:     Model A -- Composition
1A owner:                  shared Git identity, diff scope, trusted base/policy context
1F owner:                  shared CI-run evidence
GOV-VERIFY-1:              tracked; not cancelled; not absorbed; owns merge-specific
                           residue only (PACK_DIFF, BRANCH_PROTECTION_STATUS,
                           merge conformance, post-merge push proof)

implementation waves (recorded at design closure; none started then):
                   Wave 0  shared contracts, readiness aggregator, path/process safety
                   Wave 1  1A + 1B
                   Wave 2  1C + 1D
                   Wave 3  1E
                   Wave 4  1F
                   Wave 5  1G (independent framework validation)

AISEC-4:                       NOT_STARTED
Type & Schema Boundary Audit:  distinct future gate (not satisfied by this design)
```

`GOV-AUTO-1` design/reconciliation is the first sub-phase of the stage to close:
a repository-grounded architecture and the canonical `GOV-VERIFY-1`
reconciliation now exist on `main`, `HEAVY`-reviewed through seven correctives (C1..C7) and post-merge certified. This is a **design artifact, not an
implementation** -- the stage's own implementation lifecycle (implementation,
deterministic tests, adversarial fixtures, independent Senior Software Developer
and Security review, exact-head authorization, standard two-parent merge,
post-merge certification, canonical closure) had not begun at design closure (Wave 0
has since been merged and post-merge certified; see [GOV-AUTO-1 Wave 0 evidence](#gov-auto-1-wave-0-evidence)), and `GOV-AUTO-1` was then
**not** `COMPLETE_ON_MAIN`; it has since completed (see [Wave 5 closure
evidence](#gov-auto-1-wave-5--stage-1g-closure-evidence)). The design defines readiness as framework attestation
only (`READY`, `HUMAN_REVIEW_REQUIRED`, `NOT_READY`): `NOT_READY` does not bar
independent human review and `READY` never authorizes a merge. The
`GOV-VERIFY-1` governance pause on overlapping implementation was to be released only when the
ROADMAP synchronization that records this evidence was itself reviewed under the required review lifecycle gate (review independence LIMITED -- same-session role separation), merged and post-merge certified -- a condition since satisfied (see
[GOV-AUTO-1 ROADMAP synchronization closure evidence](#gov-auto-1-roadmap-synchronization-closure-evidence)) -- and even then shared
Git-identity, diff-scope and CI-evidence facts must come from the `1A`/`1F`
interfaces. Review-chain independence was LIMITED throughout -- the `HEAVY` review chain, including the C7 approval, used same-session role separation -- and is recorded as such; the three INFO findings were non-blocking.
The future whole-project Type & Schema Boundary Audit remains a separate gate,
and `AISEC-4` was `NOT_STARTED` at that certification. For its current
research/design closure, see [AISEC-4 closure evidence](#aisec-4-closure-evidence).
No runtime, public API or package surface
change accompanies this evidence.

### GOV-AUTO-1 ROADMAP synchronization closure evidence

This section records the point-in-time state at that certification. Later-wave
status and dependency availability below describe that time; for current stage
closure, see [Wave 5 / Stage 1G closure evidence](#gov-auto-1-wave-5--stage-1g-closure-evidence).

```text
GOV-AUTO-1 ROADMAP SYNC:           CERTIFIED_ON_MAIN
GOV-AUTO-1 IMPLEMENTATION (at sync closure):  NOT_STARTED
WAVE 0 (at sync closure):          NOT_STARTED  (then the next governed step)
                                   (historical; superseded -- Wave 0 has since been
                                   merged + certified, see the Wave 0 evidence below)

sync PR:           #186   (merged 2026-09-25T09:07:57Z)
authorized HEAD:   b01e3c19f80053f35218988a05d0f28ed0397234
authorized TREE:   d65e78d711c96e63752982225a044d23f6e2b646
merge SHA:         27d5d165c3dff6cc773ae71e9f47fd32d8a14288
merge method:      standard two-parent (merge TREE == authorized TREE)
                   parent1 4b8d9cccc325ffd2b0ce49868bf4ca7b606356af
                   parent2 b01e3c19f80053f35218988a05d0f28ed0397234
pre-merge CI:      run 36110787947 (event pull_request, exact authorized HEAD) --
                   attempt 1, 7/7, CLEAN_FIRST_PASS
post-merge CI:     run 36116727398 (event push, exact merge SHA) --
                   attempt 1, 7/7, CLEAN_FIRST_PASS

final review:      APPROVED (class LIGHT); LOW-1 CLOSED by corrective C1
findings at approval: B0 / H0 / M0 / L0 / INFO0
review independence:  LIMITED -- same-session role separation
merge authorization:  ratified by the project owner (this applies to merge
                      authorization, not to review independence)

GOV-VERIFY-1 design-reconciliation governance pause:  SATISFIED
                   duplicate shared implementation: still NOT allowed
                   shared facts come from the 1A / 1F interfaces; where they did
                   not yet exist (at sync closure) the overlap was a technical dependency
                   (historical; the 1A interfaces have since been delivered by Wave 1 --
                   see the Wave 1 evidence below -- and the 1F dependency remains binding);
                   merge-specific residue stays GOV-VERIFY-1-owned
AISEC-4:                       NOT_STARTED
Type & Schema Boundary Audit:  distinct future gate
```

The two conditions the roadmap waited on -- the synchronization recording the
`GOV-AUTO-1` design being reviewed under the required review lifecycle gate (review independence LIMITED -- same-session role separation), merged and post-merge certified,
and the live `ROADMAP.md` being re-read -- were satisfied at that certification by `PR #186` and its
post-merge push run. That factual closure-evidence update changed no
architecture, ownership, readiness semantics or stage order, did not start
`Wave 0` or any `GOV-AUTO-1` or `GOV-VERIFY-1` implementation, did not mark
`GOV-AUTO-1` `COMPLETE_ON_MAIN`, and did not activate `AISEC-4`. The release of
the design-reconciliation pause is not permission to reimplement facts owned by
`1A`/`1F`.

### GOV-AUTO-1 Wave 0 evidence

This section records the point-in-time state at that certification. Later-wave
status and dependency availability below describe that time; for current stage
closure, see [Wave 5 / Stage 1G closure evidence](#gov-auto-1-wave-5--stage-1g-closure-evidence).

```text
GOV-AUTO-1 WAVE 0:                 MERGED + POST-MERGE CERTIFIED
GOV-AUTO-1 IMPLEMENTATION (at Wave 0 certification):  ACTIVE  (Waves 1-5 then NOT_STARTED;
                                   overall stage NOT COMPLETE_ON_MAIN)
Scope:             scripts/governance/** (shared kernel) + the package.json
                   test:unit glob only; no supported package surface change

Wave 0 PR:         #188   (merged 2026-09-25T13:57:16Z)
authorized HEAD:   61cdc14372b194af6876c9b22eff279106f73327
authorized TREE:   977ed26ceeec11169a67d82da49187b876c3e9ae
merge SHA:         dc05c498a6f0550d66196b6cafdb1480c34004a6
merge method:      STANDARD_TWO_PARENT (merge TREE == authorized TREE)
                   parent1 a2b6a9e76f16d306841dff2eb13f2691416b4341
                   parent2 61cdc14372b194af6876c9b22eff279106f73327
pre-merge CI:      run 36141904531 (event pull_request, exact authorized HEAD) --
                   attempt 1, 7/7, CLEAN_FIRST_PASS
                   Dependency Review 36141904645 SUCCESS;
                   Supply-Chain Audit 36141904677 SUCCESS
post-merge CI:     run 36144275379 (event push, exact merge SHA) --
                   attempt 1, 7/7, CLEAN_FIRST_PASS
                   Supply-Chain Audit 36144275323 SUCCESS (supporting)

review class:      HEAVY (Senior Software Developer review + Security review)
correctives:       C1, C2, C3, each followed by an exact-head re-review
final review:      APPROVED (Senior Software Developer preservation APPROVED;
                   Security APPROVED; combined APPROVED)
zero-open-actual-defect: PASS (all findings CLOSED; no open B/H/M/L)
review independence: LIMITED -- same-session role separation
merge authorization: exact HEAD + exact TREE, by the project owner

WAVE 0 KERNEL PRESENT ON MAIN:             YES
FULL GOV-AUTO PRE-REVIEW CAPABILITY:       NOT YET COMPLETE
Wave 1 (at Wave 0 certification):  NOT_STARTED  (then the next governed implementation step)
Waves 2-5 (then):              NOT_STARTED
1A / 1B / 1C / 1D / 1E / 1F / 1G (then):  NOT_STARTED
GOV-VERIFY-1 shared-fact dependency on 1A / 1F (then):  STILL BINDING
                               (historical; superseded for 1A -- Wave 1 has since been merged +
                               certified, see the Wave 1 evidence below; the 1F dependency remains binding)
AISEC-4:                       NOT_STARTED
Type & Schema Boundary Audit:  distinct future gate (not satisfied by Wave 0)
```

Wave 0 was reviewed under the required `HEAVY` review lifecycle gate; review
independence was LIMITED -- same-session role separation -- and is recorded as
such. It delivers the shared kernel on `main`: result/verdict contracts, the
error model, manifest validation, dependency-graph validation, the readiness
aggregator, repository path and process safety primitives, and redaction. It contains
no repository-specific governance check: at that time `1A`-`1G` were all `NOT_STARTED`, so the
framework could not yet attest arbitrary PRs and the complete target-tip capability
expands wave by wave. `FIRST_INTRODUCTION` / `NO_TARGET_FRAMEWORK` described the
introduction of this kernel (framework readiness `NOT_READY`, no self-certification);
the kernel now exists on `main`, but no later capability was claimed at that time. Wave 1
(`1A` + `1B`) was then the next governed implementation step and had not begun; it has
since been merged and post-merge certified (see [GOV-AUTO-1 Wave 1 evidence](#gov-auto-1-wave-1-evidence)).

At Wave 0 certification, `GOV-AUTO-1` was `ACTIVE` and was **not**
`COMPLETE_ON_MAIN`. `1A` remains the canonical owner of shared Git identity, diff
scope and trusted base/policy context facts and `1F` of shared CI-run evidence;
neither existed at that time, so the overlapping portion of `GOV-VERIFY-1` stayed a technical
dependency on those interfaces and must not be reimplemented. This is a factual
lifecycle record: it changes no architecture, ownership, readiness semantics,
review rule or stage order, starts no `Wave 1`, `GOV-VERIFY-1` or `AISEC-4` work,
and no runtime, public API or package surface change accompanies it.

### GOV-AUTO-1 Wave 1 evidence

This section records the point-in-time state at that certification. Later-wave
status and dependency availability below describe that time; for current stage
closure, see [Wave 5 / Stage 1G closure evidence](#gov-auto-1-wave-5--stage-1g-closure-evidence).

```text
GOV-AUTO-1 WAVE 1:                 MERGED + POST-MERGE CERTIFIED  (1A + 1B)
GOV-AUTO-1 IMPLEMENTATION (at Wave 1 certification):  ACTIVE  (Waves 2-5 then
                                   NOT_STARTED; overall stage NOT COMPLETE_ON_MAIN;
                                   Wave 2 has since been merged and post-merge
                                   certified, see the Wave 2 evidence below)
Scope:             scripts/governance/** only (35 files, +6827/-5); no
                   package.json change; no supported package surface change
                   (npm pack: 0 governance files)

Wave 1 PR:         #190   (merged 2026-09-25T19:41:34Z)
authorized HEAD:   fdb4bbb7e90a3897fb3b86ce2f8b24a12e146157
authorized TREE:   af7ac0a8307622120a50c77fa3874f5548f51e62
merge SHA:         a262bab7411348d4016da601072eb7c0f798d5d0
merge method:      STANDARD_TWO_PARENT (merge TREE == authorized TREE)
                   parent1 20d7562c4c0a3f80ccfe24f7bb718f5fdb3be9ab
                   parent2 fdb4bbb7e90a3897fb3b86ce2f8b24a12e146157
pre-merge CI:      run 36178633047 (event pull_request, exact authorized HEAD) --
                   attempt 1, 7/7, CLEAN_FIRST_PASS
                   (Dependency Review / Supply-Chain Audit not triggered:
                   no dependency or manifest change)
post-merge CI:     run 36181228179 (event push, exact merge SHA) --
                   attempt 1, 7/7, CLEAN_FIRST_PASS

review class:      HEAVY (Senior Software Developer review + Security review)
review history:    initial review NOT APPROVED; Corrective C1; C1 re-review
                   NOT APPROVED; Corrective C2; C2 re-review APPROVED
findings:          W1-SEC-H1, W1-SEC-M1, W1-SEC-M2, W1-SEC-M3, W1-SEC-L1,
                   W1-DEV-L1, W1-DEV-L2 -- all CLOSED
final review:      APPROVED (Senior Software Developer preservation APPROVED;
                   Security APPROVED; combined APPROVED)
zero-open-actual-defect: PASS (all findings CLOSED; no open B/H/M/L)
review independence: LIMITED -- same-session role separation
merge authorization: exact HEAD + exact TREE, by the project owner

WAVE 1 CODE (1A + 1B) PRESENT ON MAIN:     YES
FULL GOV-AUTO PRE-REVIEW CAPABILITY:       NOT YET COMPLETE
1A / 1B:                       MERGED + POST-MERGE CERTIFIED
Wave 2 (at Wave 1 certification):  NOT_STARTED  (then the next governed implementation
                               step; Wave 2 has since been merged and post-merge
                               certified, see the Wave 2 evidence below)
1C / 1D / 1E / 1F / 1G (then): NOT_STARTED
Waves 3-5 (then):              NOT_STARTED
GOV-VERIFY-1 shared 1A dependency:                SATISFIED
GOV-VERIFY-1 1F (CI-evidence) technical dependency:  STILL BINDING
GOV-VERIFY-1 fully unblocked:  NO
Wave 1 CAPABILITY_LAG:         no longer current (historical; see below)
AISEC-4:                       NOT_STARTED
Type & Schema Boundary Audit:  distinct future gate (not satisfied by Wave 1)
```

Wave 1 was reviewed under the required `HEAVY` review lifecycle gate; review
independence was LIMITED -- same-session role separation -- and is recorded as
such. Final exact-head approval followed the C1 and C2 corrective cycles, and all
seven B/H/M/L findings were closed before merge. It delivers on `main`: for `1A`,
Git identity, the changed-file set, diff-scope validation, secret scanning and suppression
application; for `1B`, Markdown structure (tables, fences, headings, anchors, links)
and identifier/reference integrity. It contains no `1C`-`1G` capability and no
`GOV-VERIFY-1` residue.

Before PR #190 was merged the Wave 1 capabilities were in `CAPABILITY_LAG` relative to
the protected target; since the certified merge they exist on protected `main`. That is
a statement about the current state only: the general `CAPABILITY_LAG` and
`FIRST_INTRODUCTION` rules are unchanged. At Wave 1 certification, `GOV-AUTO-1`
was `ACTIVE` and was **not**
`COMPLETE_ON_MAIN`: the framework is not operational end to end until the later waves
land, and this record is not a production-readiness claim. The governance code is not
part of the supported npm package surface.

`1A` remains the canonical owner of shared Git identity, diff scope and trusted
base/policy context facts and `1F` of shared CI-run evidence (Model A -- Composition).
The `1A` interfaces now exist, so the shared `1A` dependency of `GOV-VERIFY-1` is
satisfied and `GOV-VERIFY-1` must consume them; `1F` does not exist yet, so its
technical dependency stays binding and `GOV-VERIFY-1` is not fully unblocked. Wave 2
(`1C` evidence and provenance; `1D` risk / source / method consistency) was then the
next governed implementation step and had not begun; it has since been merged and
post-merge certified (see [GOV-AUTO-1 Wave 2 evidence](#gov-auto-1-wave-2-evidence)).
This is a factual lifecycle record: it changes no architecture, ownership, readiness
semantics, review rule or stage order, starts no `1F`, `GOV-VERIFY-1` or `AISEC-4`
work, and no runtime, public API or package surface change accompanies it.

### GOV-AUTO-1 Wave 2 evidence

This section records the point-in-time state at that certification. Later-wave
status and dependency availability below describe that time; for current stage
closure, see [Wave 5 / Stage 1G closure evidence](#gov-auto-1-wave-5--stage-1g-closure-evidence).

```text
GOV-AUTO-1 WAVE 2:                 MERGED + POST-MERGE CERTIFIED  (1C + 1D)
GOV-AUTO-1 IMPLEMENTATION:         ACTIVE  (Waves 3-5 NOT_STARTED;
                                   overall stage NOT COMPLETE_ON_MAIN)
Scope:             scripts/governance/** only (13 files, +2391/-9); no
                   package.json change; no supported package surface change
                   (npm pack: 0 governance files)

Wave 2 PR:         #192   (merged 2026-09-27T17:58:23Z)
authorized HEAD:   093289201b62da6045ee81f20e52c582d5f03f35
authorized TREE:   79d43a26b501a530d2650d6aeaaba8d5353dae42
merge SHA:         7f7d48951f32d1bfcc4f93a22d792d7ad871aeb3
merge method:      STANDARD_TWO_PARENT (merge TREE == authorized TREE)
                   parent1 8f6c4c37346780b4016bacdccbff00ce254ac4ca
                   parent2 093289201b62da6045ee81f20e52c582d5f03f35
pre-merge CI:      run 36337436244 (event pull_request, exact authorized HEAD) --
                   attempt 1, 7/7, CLEAN_FIRST_PASS
post-merge CI:     run 36338902284 (event push, exact merge SHA) --
                   attempt 1, 7/7, CLEAN_FIRST_PASS
CI-REL-1 (Cypress/Edge teardown reliability) impact on this merge:  NONE

review class:      HEAVY (Senior Software Developer review + Security review)
review history:    initial review NOT APPROVED (eleven findings); Corrective
                   C1; C1 re-review NOT APPROVED (all eleven CLOSED, but the
                   corrective's own row-evidence binding introduced three new
                   findings); Corrective C2; C2 re-review NOT APPROVED (one of
                   the three, W2-C1-SEC-H1, REMAINS OPEN under adversarial
                   re-probe; one new finding); Corrective C3 (a canonical,
                   complete, duplicate-free 1C result-set contract); C3
                   re-review APPROVED
findings:          original eleven (W2-SEC-H1, W2-SEC-H2, W2-SEC-H3,
                   W2-SEC-M1, W2-SEC-M2, W2-DEV-M1, W2-DEV-M2, W2-SEC-L1,
                   W2-SEC-L2, W2-DEV-L1, W2-DEV-L2), plus W2-C1-SEC-H1,
                   W2-C1-SEC-M1, W2-C1-SEC-M2, plus W2-C2-SEC-M1 -- all
                   CLOSED; W2-C3-SEC-INFO1 is INFO-only, non-blocking
final review:      APPROVED (Senior Software Developer APPROVED; Security
                   APPROVED; combined APPROVED)
zero-open-actual-defect: PASS (all findings CLOSED; no open B/H/M/L; one INFO)
review independence: LIMITED -- same-session role separation
merge authorization: exact HEAD + exact TREE, by the project owner

WAVE 2 CODE (1C + 1D) PRESENT ON MAIN:     YES
FULL GOV-AUTO PRE-REVIEW CAPABILITY:       NOT YET COMPLETE
1A / 1B / 1C / 1D:              MERGED + POST-MERGE CERTIFIED
Wave 3:                        NOT_STARTED  (1E; next governed implementation step)
1E / 1F / 1G:                  NOT_STARTED
Waves 4-5:                     NOT_STARTED
GOV-VERIFY-1 shared 1A dependency:                SATISFIED
GOV-VERIFY-1 1F (CI-evidence) technical dependency:  STILL BINDING
GOV-VERIFY-1 fully unblocked:  NO
AISEC-4:                       NOT_STARTED
Type & Schema Boundary Audit:  distinct future gate (not satisfied by Wave 2)
```

Wave 2 was reviewed under the required `HEAVY` review lifecycle gate; review
independence was LIMITED -- same-session role separation -- and is recorded as
such. Final exact-head approval followed three corrective cycles: Corrective
C1 closed the original eleven findings but its own added row-evidence binding
introduced a new trust-integrity gap; Corrective C2's fix to that gap still
left one finding open under fresh adversarial reproduction (a minimal forged
evidence-projection object was still trusted as a clean dependent PASS) and
introduced one further finding; Corrective C3 closed both by introducing a
private, canonical, complete and duplicate-free 1C result-set contract that
`1D` must validate an `evidenceResult` against before trusting any row
projection from it. It delivers on `main`: for `1C`, evidence/provenance
validation (evidence class kept separate from conclusion strength, one class
per row, weakest-premise propagation with an explicit independent-evidence
escape, promotion wording flagged for human review); for `1D`, declared-total
vs. counted-row consistency, taxonomy-membership checks and research-method
contradiction detection, with `1D`'s `dependsOnEvidence` rules trusting `1C`'s
per-row evidence only through `1C`'s own canonical, validated result-set. It
contains no `1E`-`1G` capability and no `GOV-VERIFY-1` residue.

`1A` remains the canonical owner of shared Git identity, diff scope and
trusted base/policy context facts and `1F` of shared CI-run evidence (Model A
-- Composition); Wave 2 does not change that split -- it adds `1C`/`1D`
capability only, and `GOV-VERIFY-1`'s `1F` dependency stays binding until a
later wave delivers it. Wave 3 (`1E` delta review and protected fingerprints)
is the next governed implementation step and has not begun. This is a factual
lifecycle record: it changes no architecture, ownership, readiness semantics,
review rule or stage order, starts no `1E`, `1F`, `GOV-VERIFY-1` or `AISEC-4`
work, and no runtime, public API or package surface change accompanies it.

### GOV-AUTO-1 Wave 3 evidence

This section records the point-in-time state at that certification. Later-wave
status and dependency availability below describe that time; for current stage
closure, see [Wave 5 / Stage 1G closure evidence](#gov-auto-1-wave-5--stage-1g-closure-evidence).

```text
GOV-AUTO-1 WAVE 3:                 MERGED + POST-MERGE CERTIFIED  (1E)
GOV-AUTO-1 IMPLEMENTATION:         ACTIVE  (Waves 4-5 NOT_STARTED;
                                   overall stage NOT COMPLETE_ON_MAIN)
Scope:             scripts/governance/** only (7 files, +2666/-0); no
                   package.json change; no supported package surface change
                   (npm pack: 0 governance files)

Wave 3 PR:         #194   (merged 2026-09-28T12:02:42Z)
authorized HEAD:   8ea2f40a6058474115cb7f612350018f89d69af5
authorized TREE:   bf117de9bcb08e161450fd0934b682f6c190cc04
merge SHA:         2554de55d58e532b043abc560e9aa1ecf491efbb
merge method:      STANDARD_TWO_PARENT (merge TREE == authorized TREE)
                   parent1 064a11cd529d9bf5f887e24083195ccf45d64619
                   parent2 8ea2f40a6058474115cb7f612350018f89d69af5
pre-merge CI:      run 36413673758 (event pull_request, exact authorized HEAD) --
                   attempt 1, 7/7, CLEAN_FIRST_PASS
post-merge CI:     run 36419311673 (event push, exact merge SHA) --
                   attempt 1, 7/7, CLEAN_FIRST_PASS
CI-REL-1 (Cypress/Edge teardown reliability) impact on this merge:  NONE
                   (an earlier corrective-cycle PR CI attempt, at the
                   since-superseded Corrective C2 head, required a
                   human-authorized same-head Cypress-chrome rerun --
                   PASS_AFTER_JUSTIFIED_SAME_HEAD_RERUN; that head is not
                   part of the final authorized HEAD or this merge's own
                   evidence; the final Corrective C3 and C4 exact-head PR
                   runs, and this Wave 3 merge's own pre-merge and
                   post-merge runs, all passed on attempt 1; CI-REL-1's
                   root cause remains unresolved)

review class:      HEAVY (Senior Software Developer review + Security review)
review history:    original implementation; independent review NOT APPROVED
                   (W3-SEC-H1, W3-SEC-H2); Corrective C1; C1 re-review NOT
                   APPROVED (W3-SEC-H2 remained open under a residual
                   variant; new W3-C1-SEC-L1); Corrective C2; C2 re-review
                   NOT APPROVED (new W3-C2-SEC-M1; W3-SEC-H2 tracked
                   separately pending formal closure); Corrective C3; C3
                   re-review NOT APPROVED (new W3-C3-DEV-L1); Corrective C4;
                   C4 exact-head re-review APPROVED
findings:          W3-SEC-H1, W3-SEC-H2, W3-C1-SEC-L1, W3-C2-SEC-M1,
                   W3-C3-DEV-L1 -- all CLOSED; W3-C2-SEC-INFO1,
                   W3-C4-SEC-INFO1, W3-C4-SEC-INFO2, W3-C4-DEV-INFO1,
                   W3-C4-DEV-INFO2 and W3-C4-DEV-INFO3 are INFO-only,
                   non-blocking
final review:      APPROVED (Senior Software Developer APPROVED; Security
                   APPROVED; combined APPROVED)
zero-open-actual-defect: PASS (all findings CLOSED; no open B/H/M/L; six INFO)
review independence: LIMITED -- separate implementation/review sessions;
                   same-session Senior/Security role separation within each
                   review; no independent human reviewer claimed. PR #194
                   carries no formal GitHub review submission; the
                   independent reviews existed as conversational review
                   reports. Repository branch protection required zero
                   approving reviews (`required_approving_review_count: 0`),
                   so this did not block the merge; the distinction is
                   recorded here, not elided.
merge authorization: exact HEAD + exact TREE, by the project owner

WAVE 3 CODE (1E) PRESENT ON MAIN:          YES
FULL GOV-AUTO PRE-REVIEW CAPABILITY:       NOT YET COMPLETE
1A / 1B / 1C / 1D / 1E:         MERGED + POST-MERGE CERTIFIED
Wave 4:                        NOT_STARTED  (1F; next governed implementation step)
1F / 1G:                       NOT_STARTED
Wave 5:                        NOT_STARTED
GOV-VERIFY-1 shared 1A dependency:                SATISFIED
GOV-VERIFY-1 1F (CI-evidence) technical dependency:  STILL BINDING
GOV-VERIFY-1 fully unblocked:  NO
AISEC-4:                       NOT_STARTED
Type & Schema Boundary Audit:  distinct future gate (not satisfied by Wave 3)
```

Wave 3 was reviewed under the required `HEAVY` review lifecycle gate across
four corrective cycles before final exact-head approval. The original
implementation's independent review found two HIGH findings (`W3-SEC-H1`, a
forged or incomplete `topologicalOrder` that could grant false
`PRESERVATION_CHECK_ONLY` or silently drop an enabled domain from output; and
`W3-SEC-H2`, a duplicate pooled-evidence `checkId` resolved by order rather
than fail-closed). Corrective C1 closed both, but re-review found `W3-SEC-H2`
still open under a residual variant (evidence beyond a fixed processing
prefix was silently discarded) plus a new LOW finding (`W3-C1-SEC-L1`,
unsanitized caller-controlled diagnostic text). Corrective C2 closed the
residual truncation and the diagnostic-sanitization gap, but re-review found
a new MEDIUM finding (`W3-C2-SEC-M1`: a domain's declared covering-check list
beyond a fixed per-domain limit was silently truncated rather than rejected).
Corrective C3 closed that, but re-review found a further LOW/DEV finding
(`W3-C3-DEV-L1`: a present but malformed `coveringChecks` or
`recordedExtractorVersions` value was coerced to "no requirement" instead of
failing that domain closed). Corrective C4 closed it, and the exact-head
re-review of the C4 HEAD returned `APPROVED` (Senior Software Developer and
Security, combined). It delivers on `main`: for `1E`, `computeDeltaReview()`
-- protected-input fingerprinting (canonical `gov-fp-v1`), domain-level
effective review classifications (`PRESERVATION_CHECK_ONLY` /
`DEEP_REVIEW_REQUIRED` / `HUMAN_REVIEW_REQUIRED`), transitive
dependency-aware invalidation, required covering-check completeness
enforcement and fail-closed runtime validation of every part of its own
public interface (the graph, the pooled evidence records, the covering-check
declarations and the extractor-version map). It contains no `1F`/`1G`
capability, does not publish CI evidence or a machine-readable report
(`1F`'s scope), does not perform independent framework validation (`1G`'s
scope) and no `GOV-VERIFY-1` residue.

`1A` remains the canonical owner of shared Git identity, diff scope and
trusted base/policy context facts and `1F` of shared CI-run evidence (Model A
-- Composition); Wave 3 does not change that split -- it adds `1E` capability
only, and `GOV-VERIFY-1`'s `1F` dependency stays binding until a later wave
delivers it. Wave 4 (`1F` CI evidence and machine-readable reporting) is the
next governed implementation step and has not begun. This is a factual
lifecycle record: it changes no architecture, ownership, readiness semantics,
review rule or stage order, starts no `1F`, `1G`, `GOV-VERIFY-1` or `AISEC-4`
work, and no runtime, public API or package surface change accompanies it.

### GOV-AUTO-1 Wave 4 evidence

This section records the point-in-time state at that certification. Later-wave
status and dependency availability below describe that time; for current stage
closure, see [Wave 5 / Stage 1G closure evidence](#gov-auto-1-wave-5--stage-1g-closure-evidence).

```text
GOV-AUTO-1 WAVE 4:                 MERGED + POST-MERGE CERTIFIED  (1F)
GOV-AUTO-1 IMPLEMENTATION:         ACTIVE  (Wave 5 NOT_STARTED;
                                   overall stage NOT COMPLETE_ON_MAIN)
Scope:             scripts/governance/** only (26 files, +6911/-9); no
                   package.json / package-lock.json change; no workflow or
                   branch-protection change; no supported package surface
                   change (npm pack --dry-run: 45 entries, 0 governance files)

Wave 4 PR:         #196   (merged 2026-09-30T19:18:28Z)
authorized HEAD:   762a09e6e355075cbc1a7d67d7f5a458147304df  (Corrective C9)
authorized TREE:   a8abc923507d50eae0318fa7e95748a9ea523af5
authorized base:   bbe8cdf355175d650caf4b87a85c8921113f7492
merge SHA:         aecc332abb064b8b3e670dec0d6d0f4072f337c9
merge method:      STANDARD_TWO_PARENT (merge TREE == authorized TREE)
                   parent1 bbe8cdf355175d650caf4b87a85c8921113f7492
                   parent2 762a09e6e355075cbc1a7d67d7f5a458147304df
pre-merge CI:      run 36754982971 (event pull_request, exact authorized HEAD) --
                   attempt 1, 7/7 SUCCESS, CLEAN_FIRST_PASS
post-merge CI:     run 36764753507 (event push, exact merge SHA) --
                   attempt 1, 7/7 SUCCESS, CLEAN_FIRST_PASS
post-merge certification: PASS -- as reported by the separate post-merge
                   certification mission; the identities and both CI runs
                   above are independently observable GitHub metadata. That
                   mission ran in the same AI session as merge execution;
                   docs/governance-process-v3.md requires review independence
                   and separation of merge authorization from merge
                   execution, and states no separate-certifier requirement.
                   PR #196's body predates certification and still reads
                   "Post-merge certification: NOT PERFORMED"; this record is
                   the canonical certification record.

review class:      HEAVY (Senior Software Developer review + Security review)
review history:    original implementation; independent review CHANGES_REQUESTED
                   (W4-SEC-H1 HIGH, W4-DEV-M1, W4-DEV-L1); Correctives C1-C9,
                   each followed by an independent re-review (C1-C4 and C6-C8
                   CHANGES_REQUESTED; C5, a test-only corrective, APPROVED
                   with INFO findings carried open; those were then closed by
                   C6); C9 exact-head re-review APPROVED
findings:          every finding raised by the original review and the C1-C8
                   re-reviews (W4-SEC-H1 through W4-C8R-DEV-L1, as enumerated
                   in PR #196) CLOSED; separately, W4-C2-SEC-M1 (registered by
                   the implementer at Corrective C2) is DEFERRED, not closed
                   (see below)
final review:      APPROVED at exact HEAD 762a09e / TREE a8abc92 (open
                   BLOCKER 0, HIGH 0, MEDIUM 0, LOW 0, INFO 0 among current
                   in-scope review findings)
reported validation (final C9 review, Node v22.23.3):
                   Stage 1F 412/412 PASS; governance 1212 total / 1211 PASS /
                   0 FAIL / 1 SKIP; full unit 5355 total / 5346 PASS / 0 FAIL /
                   9 SKIP; npm pack --dry-run 45 entries, 0 governance files
reported validation (post-merge certification mission, Node v24 -- outside
                   the supported Node 22 engine range; a focused run, not a
                   repeated full Node 22 unit run):
                   focused post-merge tests 445/445 PASS; governance 1211 PASS /
                   0 FAIL / 1 SKIP
review independence: LIMITED -- separate implementation/review AI sessions;
                   no independent human reviewer claimed. PR #196 carries no
                   formal GitHub review submission; the independent reviews
                   existed as conversational review reports. Repository branch
                   protection required zero approving reviews, so this did not
                   block the merge; the distinction is recorded here, not elided.
merge authorization: exact HEAD + exact TREE + exact base, by the project owner
                   (recorded on PR #196); merge executed in a separate, later
                   mission

W4-C2-SEC-M1:      DEFERRED -- NON-BLOCKING for Stage 1F -- NOT CLOSED
                   (machine-collected failureSignature binding and normalization
                   for justified same-head CI reruns; registered at Corrective
                   C2 with an initial MEDIUM grade that was never independently
                   confirmed or re-graded; owner disposition recorded on PR #196)
binding condition: PASS_AFTER_JUSTIFIED_SAME_HEAD_RERUN stays structurally
                   unreachable: UNMET_TRUST_PREREQUISITES non-empty; no
                   operational determination authority; fail-closed rejection of
                   fabricated privileged PASS evidence -- until every trust
                   prerequisite is implemented, reviewed, merged and certified
                   under its own authorized gate
other deferred dependencies (all DEFERRED, none implemented by Wave 4;
                   mocked interfaces and schemas are not operational capability):
                   D4-A live authenticated determination provider; Stage 1A
                   base-anchored authorizedDeterminers policy and its
                   determinationMode / ownerAccountId extension; comment
                   edit-history / immutability qualification; independent
                   acceptance anchor; contributor-set provenance; live GitHub
                   CI-evidence adapter (1F has only an injectable seam); live
                   CI re-fetch at decision time; operational CLI / bootstrap
                   integration

WAVE 4 CODE (1F) PRESENT ON MAIN:          YES
FULL GOV-AUTO PRE-REVIEW CAPABILITY:       NOT YET COMPLETE
1A / 1B / 1C / 1D / 1E / 1F:   MERGED + POST-MERGE CERTIFIED
Wave 5:                        NOT_STARTED  (1G; next governed implementation step)
1G:                            NOT_STARTED
GOV-VERIFY-1 shared 1A dependency:                          SATISFIED
GOV-VERIFY-1 1F (CI-evidence) technical interface dependency:  SATISFIED
GOV-VERIFY-1 live CI-evidence provider:  NOT ESTABLISHED (injectable seam only)
GOV-VERIFY-1:                  tracked; not started by this record
AISEC-4:                       NOT_STARTED
Type & Schema Boundary Audit:  distinct future gate (not satisfied by Wave 4)
```

Wave 4 was reviewed under the required `HEAVY` review lifecycle gate across
nine corrective cycles before final exact-head approval. The original
implementation's independent review found a HIGH finding (`W4-SEC-H1`, a false
`PASS_AFTER_JUSTIFIED_SAME_HEAD_RERUN` reachable through the public
`collectCiEvidence()` interface from a caller-fabricated determination
identity and policy) plus a MEDIUM and a LOW development finding. Corrective C1's
fix proved incomplete on re-review; Corrective C2 closed `W4-SEC-H1` by moving
every determination behind a collector-side qualification boundary that grants
no authority from the adapter and has no acceptance branch while any trust
prerequisite is unmet. Correctives C3-C9 then closed a sequence of MEDIUM, LOW
and INFO findings in report completeness, missing-CI false-`READY` prevention,
run-evidence completeness, input snapshotting and `requiredJobs` validation;
the C9 exact-head re-review returned `APPROVED`. It delivers on `main`: for
`1F`, `collectCiEvidence()` and `buildReport()` (the two approved public
interfaces), the CI classification decision table, required-job completeness,
deterministic `pre-review.md` rendering and a two-phase CLI; and the
kernel-owned `revalidateEvidence()`. Every GitHub access is behind an
injectable adapter seam: there is no live GitHub adapter, no workflow file and
no branch-protection change. It contains no `1G` capability (independent
framework validation) and no `GOV-VERIFY-1` residue.

"Zero open current in-scope review findings" is not "no remaining technical or
security debt": `W4-C2-SEC-M1` and the deferred dependencies above stay open,
tracked and fail-closed, and this record neither closes nor schedules them.

`1A` remains the canonical owner of shared Git identity, diff scope and
trusted base/policy context facts and `1F` of shared CI-run evidence (Model A
-- Composition); Wave 4 delivers the `1F` interfaces, so `GOV-VERIFY-1`'s
`1F` technical interface dependency is now satisfied and it must consume them
rather than build a second CI-evidence collector, while a live, authenticated
CI-evidence provider is still not operationally established. Wave 5 (`1G`
independent framework validation) is the next governed implementation step
and has not begun. This is a factual lifecycle record: it changes no
architecture, ownership, readiness semantics, review rule or stage order,
starts no `1G`, `GOV-VERIFY-1` or `AISEC-4` work, and no runtime, public API
or package surface change accompanies it.


### GOV-AUTO-1 Wave 5 / Stage 1G closure evidence

This section records the point-in-time state and closure-sync conditions at
that certification. Its AISEC-4 next-stage designation is historical; for
current AISEC-4, AISEC-5, AISEC-6 and AISEC-7 completion and the next stage, see
[AISEC-4 closure evidence](#aisec-4-closure-evidence),
[AISEC-5 closure evidence](#aisec-5-closure-evidence),
[AISEC-6 closure evidence](#aisec-6-closure-evidence) and
[AISEC-7 closure evidence](#aisec-7-closure-evidence).

```text
GOV-AUTO-1 WAVE 5 / 1G: COMPLETE_ON_MAIN / MERGED + POST-MERGE CERTIFIED
GOV-AUTO-1:             COMPLETE_ON_MAIN
implementation PR:     #208
reviewed HEAD:         e49ac75130f4a086e502b1ef1cc83b40f51b90b8
reviewed TREE:         26db0c48ba8c9273e9be108763861f5fe5065c0d
pre-merge base:        a63015ea47a4fa9a5c5bf3b53d98a3d0786176b4
merge SHA:             4e33a1f704c6be1a69e27609ee2867a6ad19b0c5
merge method:          STANDARD_TWO_PARENT
parent1:               a63015ea47a4fa9a5c5bf3b53d98a3d0786176b4
parent2:               e49ac75130f4a086e502b1ef1cc83b40f51b90b8
merge TREE:            26db0c48ba8c9273e9be108763861f5fe5065c0d
TREE preserved:        YES
post-merge CI:         run 37206250941 — completed / success
                       event push, attempt 1, exact merge SHA, 7/7 SUCCESS
Senior Architect HEAVY: APPROVED; findings NONE; release-blocking 0
Independent Security:  APPROVED; findings NONE; release-blocking 0
                       independent hostile probes 156/156 PASS
prior 1G blocking Senior findings: CLOSED before final merge
1G capability ownership: NO EXECUTABLE CAPABILITY
public contract:       UNCHANGED (supported package/public surface unchanged)
frameworkVersion:      0.5.0 UNCHANGED
report schema:         1 UNCHANGED
schema range:          1..1 UNCHANGED
six capability identities: UNCHANGED
provider/platform adapter: NONE ADDED
W4-C2-SEC-M1:          DEFERRED / NON-BLOCKING / NOT CLOSED
Type & Schema Boundary Audit: DISTINCT FUTURE GATE / NOT SATISFIED
AISEC-4:               NOT_STARTED / NEXT ROADMAP-DESIGNATED MAINLINE GATE AFTER CLOSURE
Issue #200:            OPEN until this ROADMAP closure sync completes review,
                       merge and post-merge certification
```

This block is canonical closure synchronization of an already independently
reviewed, merged and post-merge-certified Stage 1G implementation. It does not
repeat or replace the Senior/Security review and does not start `AISEC-4`.
The proposed `COMPLETE_ON_MAIN` state becomes authoritative only when this
ROADMAP-only closure-sync change completes its own required `LIGHT` review,
authorized standard two-parent merge and fresh post-merge `push` certification.
Issue [#200](https://github.com/TarasovArtem/qa-ai-agent/issues/200) must remain
**OPEN** until those conditions are met; no issue metadata mutation occurs here.

Waves 0-5 are merged and post-merge certified; `1A`-`1F` retain their certified
capabilities and `1G` completes independent framework validation without owning
a new executable capability. Lifecycle completion does not establish a live
authenticated GitHub/provider adapter: none exists. Raw/public callers cannot
establish `PLATFORM_AUTHENTICATED`, and operator invocation remains capped by
`HUMAN_REVIEW_REQUIRED`.

`W4-C2-SEC-M1` remains `DEFERRED`, non-blocking and **not closed**. Stage 1G
does not solve it. `PASS_AFTER_JUSTIFIED_SAME_HEAD_RERUN` remains structurally
unreachable while its separately governed trust prerequisites are unmet.
The whole-project Type & Schema Boundary Audit remains a distinct future gate:
it is not satisfied, closed, certified or absorbed into `GOV-AUTO-1`.

After GOV-AUTO-1 canonical closure, `AISEC-4` was the next roadmap-designated
mainline gate and was `NOT_STARTED`; that sync granted no activation, start or
implementation authorization and started no downstream engineering stream.
`AISEC-4`, `AISEC-5` and `AISEC-6` have since completed their research/design
lifecycles (see [AISEC-4 closure evidence](#aisec-4-closure-evidence),
[AISEC-5 closure evidence](#aisec-5-closure-evidence) and
[AISEC-6 closure evidence](#aisec-6-closure-evidence)), and `AISEC-7` has
since become `COMPLETE_ON_MAIN` (see [AISEC-7 closure
evidence](#aisec-7-closure-evidence)), and so has the Type & Schema Boundary
Audit as its own separate lifecycle (see [closure
evidence](#type--schema-boundary-audit-closure-evidence)). Within applicable
Controlled-v1 release blockers / required remediations, `TSB-F01` + `TSB-F03`
are `COMPLETE_ON_MAIN / CLOSED` (PR #230), `TSB-F05` is `COMPLETE_ON_MAIN /
CLOSED` (PR #233), `TSB-F06` + `ADV-01` is `COMPLETE_ON_MAIN / CLOSED`
(PR #235), `TSB-F02` remains conditional (trigger not currently met),
`TSB-F04` + `TSB-F07` + `XI-01` + `XI-02` is `COMPLETE_ON_MAIN / CLOSED`
(PR #238). Controlled-v1 stages 1–3 are `COMPLETE_ON_MAIN`, Stage 4 design is
`APPROVED / MERGED / POST-MERGE CERTIFIED`, Stage 4A implementation is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`, and Stage 4B is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED` (see
[§7](#subsequent-owner-decision--controlled-v1-two-stage-release-model)); this
sync grants no activation.


### N-15 closure evidence

The N-15 `CLOSED_ON_MAIN` authority condition below is a **historical
point-in-time pre-merge gate** from the N-15 ROADMAP-only closure
preparation, not a current restriction on the FT0 closure PR #260.
The subsequent N-15 closure and its own certification are recorded below.

```text
finding:          N-15
corrective:       RP-32 — Approval Boundary Hardening
status:           CLOSED_ON_MAIN
implementation:   8f68cc85033bad1f62c13877c91fc044cee96fc1
F-1 corrective:  3f0d9c6451b741010281997cf32173f04c43475a
final review:     APPROVED_C3_INTEGRATED_HEAVY_PR203
approved HEAD:   1660a47424377c83cb7c54be375f11684754fe6d
approved TREE:   8163feff1a690db5e090f83f2340a1c5f0962c8f
merge PR:        #203
merge SHA:       395f3fd551ebe6fac4c15a103ab99f9d2e3ed8ee
post-merge CI:   run 37008663706 — PASS (7/7, attempt 1, exact merge SHA,
                 event push)

N-15 invariant:  approved bytes == applied bytes
F-1:             CLOSED_ON_MAIN — every applied target requires exactly one
                 APPROVE decision bound to the exact approved target
```

This is **canonical lifecycle closure synchronization only** for N-15. It
records the already independently reviewed, merged and post-merge-certified
RP-32/N-15 implementation; it is not new technical implementation and does not
repeat or replace the security review. This `CLOSED_ON_MAIN` record becomes
authoritative only after this ROADMAP-only closure-sync change itself completes
its required `LIGHT` independent review, merge and post-merge certification.

*(Historical point-in-time condition at N-15 closure preparation. Present-day:
N-15 canonical ROADMAP closure [PR #205](https://github.com/TarasovArtem/qa-ai-agent/pull/205)
merged as `STANDARD_TWO_PARENT` commit
`b3efb343db657d4beb45eda652a506872c276c07`, and fresh automatic
[push CI 37013051903](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/37013051903)
succeeded on that exact merge SHA. N-15 is `CLOSED_ON_MAIN`; its former
`LIGHT` review/merge/CI completion conditions are fulfilled, not currently
pending for this FT0 documentation closure. This does not close N-21 or
alter the separate #22F and AT-07/TB-01 boundaries.)*

The certified implementation reads the caller-supplied change set, review
package and review record once into owned, frozen snapshots before validation
and consumption, binds each applied target to the approved operation, path,
base digest, proposed content, proposed-content digest and target digest, and
requires exactly one matching `APPROVE` decision before filesystem access.
The F-1 contradictory/duplicate-approval gap is covered by regression tests
and is resolved on `main`.

PR #201 was **not** directly merged through a separate PR #201 merge mission.
GitHub automatically marked PR #201 merged/closed after PR #203 made its RP-32
commits reachable from `main`; PR #203 is the governed merge that carried the
reviewed integrated lineage to `main`.

N-21 ([Issue #202](https://github.com/TarasovArtem/qa-ai-agent/issues/202))
remains **OPEN** as a separate finding. Its reviewer-visible presentation
provenance scope is distinct from N-15's approval-to-application invariant and
does not block N-15 closure. This record does not close, re-grade or otherwise
change N-21.

The corresponding #22F approval-boundary behavior in
`validateApprovedTestDesignReview()` remains outside N-15/RP-32 scope; this
closure record makes no claim that it is fixed. AT-07/TB-01 approval
authenticity — who or what made an approval decision — is likewise unchanged
and outside N-15 closure.


### N-21 closure evidence

The N-21 conditional `CLOSED_ON_MAIN` authority, historical Issue #202
`OPEN` entry and post-certification metadata gate below record the **point-in-time
state at N-21 ROADMAP/SECURITY closure preparation**, not current requirements
for the distinct FT0 closure PR #260. Their verified present-day disposition
is recorded after the historical conditions in this section.

```text
finding:             N-21 — Human Review Presentation Integrity
closure path:        B_CONTROLLED_V1_RESTRICTION
status:              CLOSED_ON_MAIN
restriction PR:      #204
restriction merge:   02ebc544dbbf5327f5fd66303025d76439277475
restriction CI:      run 36999873684 — PASS (7/7, attempt 1, exact merge SHA,
                     event push)
final review:        APPROVED_C3_INTEGRATED_HEAVY_PR203
approved HEAD:       1660a47424377c83cb7c54be375f11684754fe6d
approved TREE:       8163feff1a690db5e090f83f2340a1c5f0962c8f
apply-time merge PR: #203
apply-time merge:    395f3fd551ebe6fac4c15a103ab99f9d2e3ed8ee
apply-time CI:       run 37008663706 — PASS (7/7, attempt 1, exact merge SHA,
                     event push)

Option A:            NOT IMPLEMENTED
R-5 return trigger:  NONE TRIGGERED at closure-readiness certification
```

This is **canonical lifecycle closure synchronization only** for N-21 under
the Product Owner-approved `B_CONTROLLED_V1_RESTRICTION` path. It records the
already reviewed and certified Controlled-v1 restriction plus the independently
reviewed, merged and post-merge-certified apply-time package-integrity
corrective. This proposed `CLOSED_ON_MAIN` state becomes authoritative only
after this ROADMAP/SECURITY closure-sync change itself completes independent
`HEAVY` review, standard two-parent merge and fresh post-merge `push`
certification on the exact merge SHA.

At N-21 closure-readiness certification, the supported surface had no
repository-owned #23E approval surface; Option A was **not implemented** and
no R-5 return trigger had occurred. That historical restriction supported
N-21 finding closure. Current lifecycle: Stage 3 introduced an R-5 return
trigger; Stage 4A implemented the OD-04 / Option A controls and Stage 4B
certified their narrow CLI activation on main. The private package closure is
shipped without a public approval export. `review show` remains non-authoritative;
only `review record` uses TAP-2, subject to validated target-owned config opt-in.
This does not close AT-07/TB-01 or the open presentation-binding guard.

`FUTURE_REVIEW_PRESENTATION_BINDING_GUARD` remains **OPEN** after N-21
finding closure. R-1 through R-5 remain the mandatory future activation
boundary: any R-5 return trigger requires renewed security design and Option A
before activation. Closing the finding does not weaken, satisfy or remove that
future guard and does not claim that a trusted reviewer presentation surface
exists at that historical closure. Current Stage 4B controls do not close
the open guard or strengthen reviewer/decision authenticity assurance.

Issue #202 acceptance criteria AC1-AC4 are satisfied by the certified
restriction/apply-time evidence. The distinct Product Owner closure-decision
portion of AC5 is approved by `OD-N21-CLOSE`; canonical AC5/lifecycle
completion is effective only when this closure-sync change itself is reviewed,
merged and post-merge certified. Issue #202 remains open until a separate
post-certification metadata-truth mission updates and closes it.

N-15 remains `CLOSED_ON_MAIN` and is not reopened. The #22F
`validateApprovedTestDesignReview()` boundary remains separately scoped and is
not closed or represented as fixed here. AT-07/TB-01 reviewer/decision
authenticity remains separately owned and unresolved by N-21 closure.

Issue #199 / PM-P0-02 still owns the outstanding release-dependency-matrix
follow-up for N-21; this closure does not silently satisfy or remove that
tracking task.

Earlier references that described N-21 as `OPEN` are point-in-time historical
records. Once this closure-sync lifecycle completes, this block is the
authoritative N-21 lifecycle record; the open
`FUTURE_REVIEW_PRESENTATION_BINDING_GUARD` remains separately authoritative
for future activation.

*(Historical point-in-time N-21 closure gate and Issue #202 status above.
Present-day: N-21 canonical ROADMAP/SECURITY closure
[PR #206](https://github.com/TarasovArtem/qa-ai-agent/pull/206) merged as
`STANDARD_TWO_PARENT` commit
`9b7e3269f09cffd60e5eac1728b3ad224c0b27c3`; fresh automatic
[push CI 37019574358](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/37019574358)
succeeded on that exact merge SHA (attempt 1). Management
[Issue #202](https://github.com/TarasovArtem/qa-ai-agent/issues/202) is
`CLOSED` (2026-10-02). N-21 is `CLOSED_ON_MAIN`. Its historical `HEAVY`
review/merge/push-CI and later Issue metadata-truth closure gates have
completed: they are **not** current FT0 merge or Issue-closure conditions.
N-15 and N-21 retain distinct closure PRs (#205 and #206).
`FUTURE_REVIEW_PRESENTATION_BINDING_GUARD`, R-1..R-5, #22F and
AT-07/TB-01 remain separately governed; no new waiver or release activation
is granted.)*

### OD-TPR-GEN-CONTEXT-I1 implementation evidence

```text
mission:             OD-TPR-GEN-CONTEXT-I1 — generate-stage project guidance
baseline:            main a32a6cd7e0a1bdc9917fc3abc7f692039591a145
                     (tree 5e15c577faf60d65887569772dd4dd3558e53c26)
design:              OD-TPR-GEN-CONTEXT-D1 (sha256 984e1525…d7fb, local)
dispositions:        PD-1 APPROVED LIMITED, PD-2 DEFERRED, PD-3 CONDITIONAL,
                     PD-4 APPROVED, PD-5 APPROVED LIMITED
production scope:    scripts/ai/test-automation/generate-change-set.js,
                     scripts/ai/test-automation/generate-change-set-prompt.js
status:              COMPLETE_ON_MAIN / POST-MERGE CERTIFIED (PR #263; I1 + C1)
```

Defect: the C6 (`generateChangeSet`) positive projection omitted the bound
repository context's ProjectProfile guidance, so a CREATE (`existingContent:
null`) reached the provider with no verified project facts and produced
non-existent selectors (TPR run `20261028T125527Z-05c21184836a5702`, 3×
REJECT). C5 already projects that guidance.

Change: `generateChangeSet()` validates optional `guidance` on the frozen
snapshot (exact keys `displayName`/`knownProjectConstraints`, ProjectProfile
v1 bounds, no control characters) before any provider call, and passes
`includeGuidance: true` so `buildPositiveProjection()` adds exactly those two
fields. The default stays the legacy projection, so the only other importer
(`regenerate-change-set.js`) is byte-for-byte unchanged. The static system
prompt declares guidance UNTRUSTED DATA (rule 6). Guidance absent: legacy
behavior. No change to CLI, artifact schemas, digest labels or algorithms,
`automationPlanDigest`/`repositoryContextDigest`/`changeSetDigest`/
`packageDigest` (golden-digest test against `a32a6cd7`), Stage 4 bindings,
exports, shipped files or the static module graph. Requirements/test-case
expansion (PD-2) is not implemented. The exact-head merge and fresh
post-merge push-CI prerequisites of PD-3 are now satisfied by PR #263; new
package identity, demo re-pin, live generation, apply, execution and TPR
publication remain separate PO-controlled lifecycle/operational gates.

#### OD-TPR-GEN-CONTEXT-I1/C1 — canonical closure evidence

**Implementation scope only:** OD-TPR-GEN-CONTEXT-I1 and its narrow SEC-01
corrective C1 are `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`. This is not
Technical Preview Release acceptance, publication, Stage 5 enablement or
authorization to execute generated code.

- Implementation PR [#263](https://github.com/TarasovArtem/qa-ai-agent/pull/263):
  two commits `f8b1ed492a4743879ac8c95ebd43098d7c5ee59b` (I1) and
  `62b4cc828bc1950e3e847730bb6bbbfefcefcdd3` (C1).
- Independent exact-head Architecture and Security re-reviews: **APPROVED**
  for HEAD `62b4cc828bc1950e3e847730bb6bbbfefcefcdd3`,
  TREE `513ca7f546686db2e9ddef01087995b283e320ff`.
  The SEC-01 LOW finding (explicit own `guidance: undefined` made a
  provider call) is **FIX VERIFIED**: malformed supplied guidance now
  fails structured validation before any provider call; omitted guidance
  remains backward-compatible. These are reviewer-session technical
  verdicts, not separate-account GitHub review submissions.
- PO-authorized `STANDARD_TWO_PARENT` merge:
  [`bff7b5d57c91e0c53d2c8e5837dda2e0be0ed28f`](https://github.com/TarasovArtem/qa-ai-agent/commit/bff7b5d57c91e0c53d2c8e5837dda2e0be0ed28f)
  with parents `a32a6cd7e0a1bdc9917fc3abc7f692039591a145` (main)
  and `62b4cc828bc1950e3e847730bb6bbbfefcefcdd3` (reviewed PR HEAD).
  Merge TREE: `513ca7f546686db2e9ddef01087995b283e320ff`.
- Fresh automatic
  [post-merge `push` CI run 40840839581](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/40840839581):
  event `push`, branch `main`, attempt 1, exact merge SHA
  `bff7b5d57c91e0c53d2c8e5837dda2e0be0ed28f`, **SUCCESS 7/7**.
- Scope preservation: C6 only projects the two approved ProjectProfile
  guidance fields to the existing provider as untrusted user-prompt DATA;
  C7 default projection, public contracts, schema, digest algorithms,
  Stage 4 approval/apply boundaries and `qa-agent execute` authority
  remain unchanged. PD-2 requirements/test-case expansion is DEFERRED.
- [Issue #199](https://github.com/TarasovArtem/qa-ai-agent/issues/199)
  remains **OPEN** for TPR/R1 release dependencies and acceptance.
  No new demo package was pinned or qualified here. No Gemini run,
  generated-spec Human Review/apply/Playwright execution, release
  distribution, TPR completion or Controlled Agent R1 readiness is
  certified or authorized by this I1/C1 closure.

## 9. AISEC — Agentic Trust / AI Security Foundation

```text
AISEC technical entry: APPROVED
  (the RTI Integrated Audit found no BLOCKER/HIGH/unresolved-MEDIUM
  finding that would block AISEC; RTI is no longer a technical blocker)

AISEC execution: AISEC-1 COMPLETE_ON_MAIN (research); AISEC-2 COMPLETE_ON_MAIN (research); AISEC-3 COMPLETE_ON_MAIN (research); AISEC-4 COMPLETE_ON_MAIN (research/design); AISEC-5 COMPLETE_ON_MAIN (research/design); AISEC-6 COMPLETE_ON_MAIN (research/design); AISEC-7 COMPLETE_ON_MAIN
  (was intentionally delayed by governance sequencing until Conformance
  Remediation and the Architecture Conformance Gate ran first, per §7's
  owner decision -- both have since completed. `AISEC-1` -- Agentic Threat
  Model Research -- is now closed on `main`; see [AISEC-1 closure
  evidence](#aisec-1-closure-evidence) in §8. `AISEC-2` -- Prompt /
  Indirect Injection Study -- is now also closed on `main`; see [AISEC-2
  closure evidence](#aisec-2-closure-evidence) in §8. `AISEC-3` -- Tool /
  Privilege / Credential Boundary Analysis -- is now also closed on `main`;
  see [AISEC-3 closure evidence](#aisec-3-closure-evidence) in §8. Per §15,
  GOV-AUTO-1 (inserted before AISEC-4 by a later owner decision, §7) is
  COMPLETE_ON_MAIN; its design/reconciliation and Waves 0-5 are merged and
  post-merge certified (see §8 Wave 5 closure evidence; the subsequent
  canonical closure PR #210 is also post-merge certified). AISEC-4 is COMPLETE_ON_MAIN for research/design; see
  [AISEC-4 closure evidence](#aisec-4-closure-evidence). AISEC-5 is also
  COMPLETE_ON_MAIN for research/design; see [AISEC-5 closure evidence](#aisec-5-closure-evidence).
  AISEC-6 is also COMPLETE_ON_MAIN for research/design; see
  [AISEC-6 closure evidence](#aisec-6-closure-evidence). AISEC-7 is also
  COMPLETE_ON_MAIN (PR #224); see [AISEC-7 closure evidence](#aisec-7-closure-evidence).
  The distinct Type & Schema Boundary Audit is COMPLETE_ON_MAIN (PR #227;
  post-merge certified; see §8 closure evidence). Within applicable
  Controlled-v1 release-blocker remediation, TSB-F01 + TSB-F03 are
  COMPLETE_ON_MAIN / CLOSED (PR #230; see §8 closure evidence), TSB-F05 is
  COMPLETE_ON_MAIN / CLOSED (PR #233; see §8 closure evidence),
  TSB-F06 + ADV-01 is COMPLETE_ON_MAIN / CLOSED (PR #235; see §8 closure
  evidence), TSB-F02 remains conditional (trigger not currently met),
  TSB-F04 + TSB-F07 + XI-01 + XI-02 is COMPLETE_ON_MAIN / CLOSED (PR #238;
  see §8 closure evidence); Controlled-v1 stages 1–3 are COMPLETE_ON_MAIN,
  Stage 4 design is APPROVED / MERGED / POST-MERGE CERTIFIED; Stage 4A
  implementation is COMPLETE_ON_MAIN / POST-MERGE CERTIFIED; Stage 4B
  is COMPLETE_ON_MAIN / POST-MERGE CERTIFIED;
  this sync activates nothing)
```

This distinction is load-bearing: **RTI does not block AISEC. Governance
sequencing does, on purpose.** A future reader must not conclude "AISEC was
blocked by RTI after `ca9bfa0`" — it was not; the project chose to run
conformance remediation first.

```text
AISEC-1  Agentic Threat Model Research                    COMPLETE_ON_MAIN
AISEC-2  Prompt / Indirect Injection Study                COMPLETE_ON_MAIN
AISEC-3  Tool / Privilege / Credential Boundary Analysis   COMPLETE_ON_MAIN
AISEC-4  Data Exfiltration & Cross-Project Isolation       COMPLETE_ON_MAIN
AISEC-5  Agentic Security Verification Strategy            COMPLETE_ON_MAIN
AISEC-6  Security Architecture Decision Record             COMPLETE_ON_MAIN
AISEC-7  Adversarial Security Test Harness                 COMPLETE_ON_MAIN
```

`AISEC-1` closed via `docs/agentic-threat-model-v1.md`; see [AISEC-1
closure evidence](#aisec-1-closure-evidence) in §8. `AISEC-2` closed via
`docs/prompt-indirect-injection-study-v1.md`; see [AISEC-2 closure
evidence](#aisec-2-closure-evidence) in §8. `AISEC-3` closed via
`docs/tool-privilege-credential-boundary-analysis-v1.md`; see [AISEC-3
closure evidence](#aisec-3-closure-evidence) in §8. `AISEC-4` closed its
research/design lifecycle via
[`docs/data-exfiltration-cross-project-isolation-v1.md`](docs/data-exfiltration-cross-project-isolation-v1.md);
see [AISEC-4 closure evidence](#aisec-4-closure-evidence) in §8. `AISEC-5` completed
its research/design lifecycle via
[`docs/agentic-security-verification-strategy-v1.md`](docs/agentic-security-verification-strategy-v1.md);
see [AISEC-5 closure evidence](#aisec-5-closure-evidence) in §8. `AISEC-6` — Security
Architecture Decision Record — completed its research/design lifecycle via
[`docs/security-architecture-decision-record-v1.md`](docs/security-architecture-decision-record-v1.md);
see [AISEC-6 closure evidence](#aisec-6-closure-evidence) in §8. Its approved
`SADR`/`SAI` decisions are target architecture, not implemented or
runtime-verified controls. `AISEC-7` — Adversarial Security Test Harness —
completed its lifecycle via
[`docs/aisec-7-adversarial-security-test-harness-v1.md`](docs/aisec-7-adversarial-security-test-harness-v1.md)
and `test/security/aisec-7/**` (PR #224); see [AISEC-7 closure
evidence](#aisec-7-closure-evidence) in §8. `XI-01`/`XI-02` have since been
remediated outside `AISEC-7`, under their own separate authorization, and are
each `CLOSED_ON_MAIN / REMEDIATED` (PR #238; see [TSB-F04 + TSB-F07 + XI-01 +
XI-02 remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence)), and
`C2-SR-01`/`C2-SR-02` remain `LOW / NON-BLOCKING / UNRESOLVED`.

**`AISEC-7` completion and next gate (current).** `AISEC-7` is
`COMPLETE_ON_MAIN`: the Adversarial Security Test Harness lifecycle is complete.
This does not mean the product is secure in every enabled capability, that
Controlled Release or Full Autonomy is approved, that `AISEC-7` itself
remediated `XI-01`/`XI-02` (they were remediated later by their own lifecycle,
PR #238), or that the `AISEC-6` `FI`/`FV` dependencies are implemented. Its
earlier activation contract (`OD-AISEC-7-START — PRE-AUTHORIZED`, Issue
[#222](https://github.com/TarasovArtem/qa-ai-agent/issues/222), conditional on
Issue #221's certified closure) is historical and remains recorded in Issue #222
and [§7](#subsequent-owner-decision--controlled-v1-two-stage-release-model).
`AISEC-7` did not execute, satisfy, absorb, certify or authorize the distinct
Type & Schema Boundary Audit; that audit ran under its own separate
authorization and is `COMPLETE_ON_MAIN` (PR #227; post-merge certified; see
[closure evidence](#type--schema-boundary-audit-closure-evidence)). Within
applicable Controlled-v1 release-blocker remediation, `TSB-F01` + `TSB-F03` are
`COMPLETE_ON_MAIN / CLOSED` (PR #230; see [TSB-F01 + TSB-F03 remediation closure
evidence](#tsb-f01--tsb-f03-remediation-closure-evidence)), `TSB-F05` is
`COMPLETE_ON_MAIN / CLOSED` (PR #233; see [TSB-F05 remediation closure
evidence](#tsb-f05-remediation-closure-evidence)), `TSB-F06` + `ADV-01` is
`COMPLETE_ON_MAIN / CLOSED` (PR #235; see [TSB-F06 + ADV-01 remediation closure
evidence](#tsb-f06--adv-01-remediation-closure-evidence)) and `TSB-F04` +
`TSB-F07` + `XI-01` + `XI-02` is `COMPLETE_ON_MAIN / CLOSED` (PR #238; see
[TSB-F04 + TSB-F07 + XI-01 + XI-02 remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence));
`TSB-F02` remains conditional (trigger not currently met). Controlled-v1 stages
1–3 are `COMPLETE_ON_MAIN`, Stage 4 design is
`APPROVED / MERGED / POST-MERGE CERTIFIED`, and
Stage 4B activation is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`;
Stage 4A is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`, each later step
requiring its own separate authorization.

`GOV-AUTO-1` ([§6](#gov-auto-1--governance-pre-review-framework)) is not an AISEC stage: by owner decision (§7) it is
sequenced after `AISEC-3` and before `AISEC-4`, and `AISEC-4`'s own scope is
unchanged.

**Research lane (early-start exception, historical pre-Gate conditions).** The
Gate has since closed; these conditions record the earlier exception and grant
no new start authorization for `AISEC-4` or any current `AISEC-7` early-start
authority. Per the [subsequent owner
decision — Early AISEC/MEM Research
Parallelism](#7-owner-phase-order-decision) recorded in §7, `AISEC-1`,
`AISEC-2`, and `AISEC-6` only may begin as `DRAFT`/`PROVISIONAL`/`OFF-MAIN`
research while the parallel conformance tracks (§6/§8) are still being
implemented. They may not merge into `main` before the Architecture
Conformance Gate closes, and any conclusions reached remain provisional and
subject to mandatory post-Gate revalidation — see §7 for the full
assumptions/freeze-boundary/merge-barrier rules. `AISEC-3`, `AISEC-4`,
`AISEC-5`, and `AISEC-7` receive **no** early-start permission; they remain
blocked until the Gate closes, same as `AISEC` execution generally. This
research lane is separate from, and must not be confused with, the mainline
critical path in [§8](#8-current-critical-path).

## 10. MEM — Agentic Memory Foundation

```text
MEM:   NOT_STARTED / NOT ACTIVATED
RAG:   NOT_STARTED / NOT ACTIVATED
LEARN: NOT_STARTED / NOT ACTIVATED
```

**Position in the product sequence.** Per the [Controlled v1
decision](#subsequent-owner-decision--controlled-v1-two-stage-release-model)
(§7), `MEM`, `RAG` and `LEARN` belong to the **Full Autonomy Program**. None of
them is a prerequisite for the QA AI Agent v1.0 Controlled Agent Release; all of
them come after that release checkpoint ([§8](#8-current-critical-path)), and
none is activated by the Issue #221 ROADMAP sync, by `AISEC-7` or its
canonical closure sync, or by the Type & Schema Boundary Audit or its canonical
closure sync. They are deferred, not
cancelled, and their internal order remains `MEM-1..MEM-6 → RAG-1..RAG-12 →
MEM-7..MEM-9 → LEARN-1..LEARN-9`. The architecture and security rationale below
is unchanged.

This section covers three related, but **not synonymous**, future
architecture layers: persistent agentic memory (`MEM`), trusted
project-scoped retrieval (`RAG`, [§10.1](#101-rag--trusted-retrieval--knowledge-grounding)),
and feedback-driven continuous learning (`LEARN`, [§10.2](#102-learn--feedback--continuous-learning)).
None of the three exists in this codebase today. Nothing in this
section — including every stage list below — is implemented, proven,
or scheduled to begin ahead of `CRW1-D` (see [§8](#8-current-critical-path)).

### Concept separation

These five terms are related but distinct. Conflating them is itself a
governance risk this section exists to prevent:

- **RAG** — what external or project knowledge is *retrieved into
  runtime context* for a given task. Read-time, request-scoped.
- **Memory** — what information *may persist across runs*, and under
  what trust/provenance rules. Write-time and persistence-scoped;
  governs what RAG is even allowed to index or retrieve from.
- **Feedback** — evidence about whether a specific agent decision or
  output was correct or useful. An observation about one outcome, not
  itself a promotion into memory or training data.
- **Training Dataset** — a separately governed collection of verified,
  eligible examples that *may* become eligible for model adaptation.
  Distinct from both memory and raw feedback.
- **Fine-Tuning** — optional modification of model behavior using an
  approved training dataset. Never a substitute for RAG freshness or
  for memory's provenance model; never required for RAG or Memory to
  be considered complete.

**Required invariant:** `RAG data != Memory authority != Training
data`. The following pipeline is explicitly **prohibited** and must
never be implemented implicitly:

```text
AI output  →  automatically trusted memory  →  automatically training data
```

The required conceptual flow is instead:

```text
AI / runtime output
  → candidate record
  → provenance
  → deterministic/policy validation
  → verification / outcome
  → trust classification
  → eligible memory and/or dataset path
```

No content is autonomously promoted from "AI produced it" to "trusted"
at any point in this flow.

### Security / trust invariants

These govern `MEM`, `RAG`, and `LEARN` alike:

1. Untrusted external content never becomes trusted memory
   automatically.
2. Untrusted external content never becomes training data
   automatically.
3. RAG retrieval never bypasses project scope.
4. Similarity score never overrides authorization/trust hard filters.
5. Memory poisoning is a security concern, not merely a
   relevance-quality concern.
6. Training-data poisoning is controlled independently from memory
   poisoning.
7. Human or deterministic verification is required for any record
   entering a high-trust learning path.
8. Fine-tuning never becomes a substitute for RAG freshness.
9. RAG never becomes a substitute for authorization.
10. Cross-project retrieval is prohibited by default.
11. Evaluation data and training data must remain distinguishable at
    all times.
12. Model-adaptation rollout must be reversible.

### MEM-1 .. MEM-9 — memory stage list

```text
MEM-1  Agentic Memory Use-Case Research
MEM-2  Memory Taxonomy & Trust Model
MEM-3  Memory Persistence Architecture
MEM-4  Memory Poisoning Threat Analysis
MEM-5  Provenance / Integrity / Expiration
MEM-6  Cross-Project Memory Isolation
MEM-7  Retrieval / Relevance / Contamination Tests
MEM-8  Minimal Memory Proof
MEM-9  Independent Memory Security Review
```

All: `NOT_STARTED`.

**Sequencing** (per the [subsequent owner decision](#7-owner-phase-order-decision)):
`MEM-1..MEM-6` (the foundation stage — use-case research through
cross-project isolation) establish memory's trust model *before* any
retrieval system is allowed to read from it. `RAG-1..RAG-12`
([§10.1](#101-rag--trusted-retrieval--knowledge-grounding)) then
implements the controlled retrieval layer over that trustworthy,
project-scoped knowledge. `MEM-7..MEM-9` (the integrated verification
stage) run *after* `RAG` exists, because retrieval/relevance/
contamination tests, the minimal memory proof, and the independent
memory security review all validate integrated retrieval/memory
behavior that cannot be meaningfully exercised before a retrieval
layer exists to exercise it. This ordering is an intentional
architectural decision, not accidental renumbering — the `MEM-1..MEM-9`
numbering itself is unchanged from its original definition.

Persistent autonomous agentic memory does not exist in this codebase today,
and must not be implemented before AISEC's own security architecture exists —
`AISEC → MEM`, never the reverse.

**Research lane (early-start exception, historical pre-Gate conditions).**
These conditions are historical provenance only; they grant no current `MEM-1`/
`MEM-2` start authority and no WIP. Per the [subsequent owner
decision — Early AISEC/MEM Research
Parallelism](#7-owner-phase-order-decision) recorded in §7, `MEM-1` and
`MEM-2` only may begin as `DRAFT`/`PROVISIONAL`/`OFF-MAIN` research while
the parallel conformance tracks (§6/§8) are still being implemented. They
may not merge into `main` before the Architecture Conformance Gate closes,
and any provisional taxonomy/trust-model conclusions remain subject to
mandatory post-Gate revalidation. `MEM-3` through `MEM-9` receive **no**
early-start permission and remain blocked until the Gate closes, same as
`MEM` generally — the research exception does not move persistence,
poisoning-analysis, or verification work earlier.

### 10.1 RAG — Trusted Retrieval & Knowledge Grounding

```text
RAG: NOT_STARTED
```

**Purpose:** provide project-scoped, provenance-aware, trust-filtered
retrieval of relevant QA/project knowledge without modifying
base-model weights.

```text
RAG-1   Knowledge Source Inventory
RAG-2   Canonical Document / Chunk Contract
RAG-3   Metadata & Provenance Model
RAG-4   Embedding Provider Abstraction
RAG-5   Vector Store Abstraction
RAG-6   Project-Scoped Retrieval
RAG-7   Hybrid Search
RAG-8   Reranking
RAG-9   Trust / Freshness / Conflict Filters
RAG-10  Retrieval Evaluation
RAG-11  Poisoning / Cross-Project Isolation Tests
RAG-12  Minimal Production Proof
```

All: `NOT_STARTED`. Do not claim implemented, proof-complete, or
production-ready; do not claim a vector database or embedding provider
has been selected — this roadmap update is planning only.

Key outcomes each stage is expected to establish, once actually
undertaken:

- **RAG-1** identifies supported knowledge-source classes (repository
  documents, requirements, test artifacts, CI/test execution history,
  verified historical QA knowledge, approved governance/security
  knowledge) and explicitly classifies each as trusted, conditionally
  trusted, untrusted, or forbidden-to-index.
- **RAG-2**/**RAG-3** define a normalized retrievable unit (id,
  content, source type, `projectId`, source reference, version, chunk
  identity, parent-document identity, timestamps) with enough
  provenance metadata (provenance, trust, verification, version,
  `createdAt`/`updatedAt`/`expiresAt`, supersession, framework, tags,
  integrity metadata) for deterministic filtering — no
  embedding-provider-specific domain semantics.
- **RAG-4**/**RAG-5** put the embedding implementation and the vector
  store behind generic provider/adapter contracts (no provider-name
  branching in generic core, no credentials in config files,
  caller/env-owned credentials) so a specific vendor is never committed
  to at roadmap level.
- **RAG-6** requires the current `ProjectProfile.id` to scope every
  retrieval — no implicit cross-project retrieval.
- **RAG-7**/**RAG-8** combine lexical and vector retrieval (hard
  filters → lexical → vector → merge → rerank), preferring
  deterministic/inspectable reranking first; any later LLM reranking
  must not silently override trust boundaries. Fixed scoring
  coefficients are not mandated at roadmap level — implementation must
  be evidence-driven.
- **RAG-9** filters candidates by project scope, trust tier,
  verification status, version, expiry, supersession, framework
  compatibility, and source quality, and must detect (not silently
  resolve by picking stale content) conflicting knowledge.
- **RAG-10** defines measurable retrieval-quality evaluation (e.g.
  Recall@K, Precision@K, MRR/ranking quality, relevance, irrelevant-
  retrieval rate, stale-retrieval rate, cross-project contamination
  rate — exact metrics may be refined during implementation).
- **RAG-11** requires adversarial tests (malicious repository text,
  malicious requirement content, poisoned historical memory,
  prompt-injection-bearing chunks, cross-project retrieval,
  credential/context leakage, stale superseded knowledge) that must
  fail closed.
- **RAG-12** is a small controlled proof — verified project knowledge
  indexed, scoped retrieval, trust filtering, grounded runtime context
  — with no autonomous trust escalation, no cross-project
  contamination, and no automatic training-data promotion.

**Trusted knowledge flow:**

```text
source
  → normalization
  → provenance
  → trust classification
  → chunk/document contract
  → index
  → hard project/trust filters
  → retrieval
  → reranking
  → conflict/staleness checks
  → grounded runtime context
```

The model must receive retrieved knowledge as context/evidence, not as
hidden authority.

**Retrieval evaluation principle:** retrieval quality must be measured
separately from generation quality. A successful generation cannot
hide irrelevant retrieval, stale retrieval, cross-project retrieval, or
poisoned retrieval — this separation is load-bearing, not optional.

### 10.2 LEARN — Feedback & Continuous Learning

```text
LEARN:       NOT_STARTED
Fine-tuning: OPTIONAL
```

**Objective:** allow QA Agent performance to improve over time using
verified outcomes, without treating raw AI output as truth.

```text
LEARN-1  Feedback Event Contract
LEARN-2  Outcome / Reward Model
LEARN-3  Training Dataset Builder
LEARN-4  Quality / Deduplication / Contamination Filters
LEARN-5  Baseline Evaluation Set
LEARN-6  Fine-Tuning Experiment (OPTIONAL EXPERIMENT)
LEARN-7  Champion vs Challenger Evaluation
LEARN-8  Regression / Safety Gate
LEARN-9  Controlled Rollout
```

All: `NOT_STARTED`. Do not claim any model is currently trained,
adapted, or "continuously learning" today unless independent
repository evidence proves it — no such evidence currently exists.

Key outcomes each stage is expected to establish, once actually
undertaken:

- **LEARN-1** defines structured feedback events (accepted, rejected,
  corrected, partially accepted, confirmed root cause, successful fix,
  false positive, false negative, human override).
- **LEARN-2** defines how actual task outcome is represented (e.g.
  test case accepted, automation generated successfully, root cause
  confirmed, fix resolved failure, recommendation rejected, regression
  introduced, human correction required) — not necessarily reduced to
  one opaque scalar unless later justified.
- **LEARN-3** builds a training dataset only from eligible, verified
  records, kept auditable and reproducible, and explicitly separate
  from runtime memory and evaluation data.
- **LEARN-4** requires deduplication, near-duplicate detection, label
  quality, provenance, PII/secrets exclusion, customer-data-boundary
  enforcement, cross-project isolation, AI-self-output-contamination
  detection, and stale/version filtering.
- **LEARN-5** creates frozen evaluation sets (quality, safety,
  regression, project isolation, hallucination resistance, QA-domain
  behavior) *before* any model adaptation; training examples must not
  silently leak into evaluation sets.
- **LEARN-6** — `OPTIONAL EXPERIMENT`. Fine-tuning is not required for
  RAG or Memory completion, and only begins once a verified dataset, an
  evaluation baseline, a training-eligibility policy, and passing
  security/privacy gates all exist. Its purpose is behavioral
  adaptation, not project memory.
- **LEARN-7** compares the current production/baseline model against
  an adapted challenger, preferring blinded/frozen evaluation, with no
  automatic promotion.
- **LEARN-8** requires the challenger to demonstrate no critical
  safety regression, no project-isolation regression, no grounding
  regression, and no QA-quality regression beyond an accepted
  threshold — failure means do not deploy.
- **LEARN-9** is a bounded deployment of an adapted model only after
  passing evaluation, with rollback, version identity, observability,
  evaluation provenance, and controlled scope. No autonomous continuous
  weight updates in production.

**Feedback flow:**

```text
runtime task
  → model/agent output
  → deterministic or human outcome
  → feedback event
  → validation
  → trusted feedback record
  → optional memory candidate
  → optional training-dataset eligibility
```

Memory eligibility and training eligibility are separate decisions —
one record reaching a "trusted feedback record" does not automatically
grant either.

**Evaluation principle:** no adapted model is deployable solely
because training completed. The required chain is: dataset eligibility
→ frozen baseline evaluation → adaptation experiment → challenger
evaluation → regression/safety gate → controlled rollout. No automatic
production promotion at any point in that chain.

**Terminology:** prefer "model adaptation", "optional fine-tuning
experiment", and "controlled model rollout" over vague terms like
"self-learning" or "AI learns by itself" unless such a term is
explicitly defined elsewhere first.

**Data governance:** any future training eligibility must exclude or
explicitly govern secrets, credentials, PII, private customer data,
restricted project data, and unverified external content. This file
does not invent specific retention periods; detailed policies belong
to the future `AISEC`/`MEM`/`LEARN` design stages themselves.

## 11. Full Project Strict Audit

```text
NOT_STARTED / FULL-AUTONOMY GATE
```

**Scope relative to Controlled v1.0.** The Full Project Strict Audit is an
autonomy-wide audit within the Full Autonomy Program and remains after
`MEM`/`RAG`/`LEARN`. It is **not** the release-specific prerequisite for the QA
AI Agent v1.0 Controlled Agent Release: Controlled v1.0 has its own earlier
release-specific path (`AISEC-7` and the distinct Type & Schema Boundary Audit,
both now `COMPLETE_ON_MAIN`; applicable release blockers / remediation, with
`TSB-F01` + `TSB-F03`, `TSB-F05`, `TSB-F06` + `ADV-01` and `TSB-F04` +
`TSB-F07` + `XI-01` + `XI-02` `COMPLETE_ON_MAIN / CLOSED` and `TSB-F02`
conditional (trigger not currently met); Controlled-v1 productization
(stages 1–3 `COMPLETE_ON_MAIN`, Stage 4 design approved/merged/certified,
Stage 4A implementation `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`,
Stage 4B `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`,
then the remaining designed stages) and `qa-agent-demo` validation
(`NOT_STARTED`) — see the [Controlled v1
decision](#subsequent-owner-decision--controlled-v1-two-stage-release-model) and
[§8](#8-current-critical-path)).

Comes after AISEC, MEM, RAG, and LEARN foundations are all established —
not to be confused with the RTI Integrated Audit (a narrower,
RTI-subsystem-scoped audit, already `PASS WITH DEFERRED DEBT`). The
Full Project Strict Audit is a distinct, broader, later gate. Its
scope, once active, explicitly includes (in addition to whatever else
is in scope at that time):

- RAG trust boundaries
- retrieval isolation (project scoping, cross-project contamination)
- memory provenance
- feedback integrity
- training dataset governance
- evaluation contamination (training/evaluation separation)
- optional fine-tuning safety
- rollout/rollback controls for any adapted model

Recording this scope now does not start the audit; it remains
`NOT_STARTED`.

## 12. Productization

**TPR and the R1 productization order:** Since 2026-11-24 TPR is
SUSPENDED / NOT RELEASED, and R1 is the primary delivery priority. Compatible
TPR/R1 qualification is consolidated on the exact R1 candidate; see the
[current §3 priority](#current-po-approved-delivery-priority--controlled-agent-r1-tpr-suspended).
All Stage 5 and full Controlled-v1 release requirements remain prerequisites
of **R1**. Stage 5 implementation is NOT AUTHORIZED, and `qa-agent execute`
remains disabled. Historically, the PO-approved Technical Preview preceded R1
and did not activate or require Stage 5; see the
[historical §3 priority](#historical-delivery-priority--technical-preview-before-controlled-r1-superseded-2026-11-24)
and [TPR Issue #199](https://github.com/TarasovArtem/qa-ai-agent/issues/199).

```text
Controlled-v1 productization:   STAGES 1–3 COMPLETE_ON_MAIN / REQUIRED BEFORE CONTROLLED V1.0
Stage 4 design:                APPROVED / MERGED / POST-MERGE CERTIFIED
Stage 4A implementation:       COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
Stage 4B activation:           COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
OD-06 execution design:        COMPLETE_ON_MAIN / POST-MERGE CERTIFIED (PR #254)
Stage 5 — execute:             READY / NOT AUTHORIZED (execute disabled)
Full-Autonomy productization:   NOT_STARTED / DEFERRED UNTIL AFTER FULL PROJECT STRICT AUDIT
```

Per the [Controlled v1
decision](#subsequent-owner-decision--controlled-v1-two-stage-release-model)
(§7), the previous single terminal `Productization` stage is split into two
lifecycle scopes:

- **Controlled-v1 productization** — required before the QA AI Agent v1.0
  Controlled Agent Release and after the applicable Controlled-v1 release
  blockers/remediations ([§8](#8-current-critical-path)) (`TSB-F01` +
  `TSB-F03`, `TSB-F05`, `TSB-F06` + `ADV-01` and `TSB-F04` + `TSB-F07` +
  `XI-01` + `XI-02` are `COMPLETE_ON_MAIN / CLOSED`; `TSB-F02` is conditional
  and its trigger is not currently met, and becomes a release blocker if
  productization introduces a dependent supported consumer of its approval
  gates; the preceding Type & Schema Boundary Audit is `COMPLETE_ON_MAIN`). It
  has governing design approved/merged/certified and stages 1–3
  `COMPLETE_ON_MAIN`. Stage 4 design is `APPROVED / MERGED / POST-MERGE
  CERTIFIED`; Stage 4A implementation is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`.
  Stage 4B is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`. OD-06 (execution design)
  is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`; Stage 5 is `READY / NOT AUTHORIZED`.
  Later stages remain separately governed in the
  [designed phase order](docs/controlled-v1-productization-contract-v1.md#211-implementation-phasing-advisory-architecture-recommendation--not-authorized).
  At minimum productization
  includes: version/install/upgrade policy; a supported high-level package/API
  or CLI surface (separately designed, versioned, reviewed and
  compatibility-tested); external consumer guidance; rollback/version lifecycle;
  and the minimal reusable integration required by the approved Release
  Contract. It establishes the supported product surface that the later
  Controlled-v1 gates consume. Private/deep-import workarounds into
  repository-private internals (including the `PRIVATE_GENERATIVE_SURFACE`
  #22/#23 implementation; see [§14](#14-conformance-architecture-findings)) do
  not satisfy it.
- **Separate Controlled-v1 release prerequisites (not productization).** The
  explicitly supported, independently assessed execution environment remains a
  separate Controlled-v1 release prerequisite and is not satisfied merely by
  defining the productization boundary. `qa-agent-demo` external
  installed-consumer E2E validation remains the distinct serial gate after
  Controlled-v1 productization, as defined in [§8](#8-current-critical-path)
  and the [Controlled v1
  decision](#subsequent-owner-decision--controlled-v1-two-stage-release-model).
  Productization must provide the supported surface that this later validation
  uses; it does not itself constitute that validation.
- **Full-Autonomy productization / release** — deferred until after the Full
  Project Strict Audit ([§11](#11-full-project-strict-audit)) at the end of the
  Full Autonomy Program.

This ROADMAP sync does **not** authorize implementation of any package, API,
CLI or other product surface, and does not change `package.json`
exports/files; each such change remains a separately authorized lifecycle.

`ID-3` planning is complete; implementation (formal version policy,
production release tags, npm-registry-publication decision, consumer install
guidance, rollback/version lifecycle, reusable CI integration) remains
separately governed; the Controlled-v1 CLI/config, triage and generative /
read-only review surfaces are implemented in stages 1–3. Stage 4A implementation
is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`; Stage 4B is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`. Proven **architectural independence** and proven
**installability** (`ID-2`, `ACQ-UPG`) are explicitly not the same claim as
**formal release maturity** — see README's own "Package Maturity vs.
Architectural Independence" section for the full distinction.

## 13. Future domain expansion

```text
API:                    planned future capability, deferred
Performance / Load:      planned future capability, deferred
Database / Integration:  planned future capability, deferred
```

Not prerequisites for AISEC execution under the [owner decision](#7-owner-phase-order-decision)
recorded above. Relevant future prerequisites when these domains are
activated:

- **`D-1`** — evaluation architecture scalability, required before
  evaluation expansion would otherwise multiply version-specific code.
- **`D-3`** — controlled SUT, required before serious API/PERF negative/load
  testing against controlled targets.

## 14. Conformance architecture findings

`CRW1-A` **recorded** the Architecture Conformance Gate; it did not resolve
any of the following. Current state: `A-1` `CLOSED_ON_MAIN`, `A-2`
`CLOSED_ON_MAIN`, `A-3` `CLOSED_ON_MAIN`, `D-2` `CLOSED_ON_MAIN`. `A-2` (a
Conformance Remediation Wave 2 finding), `A-3` (the first Gate-owned
finding to close, via `ACG-A3`) and `A-1` (the second, via `ACG-A1`) are
retained here for historical continuity — see below:

- **`A-1` — `CLOSED_ON_MAIN`** — the exact public/installable product
  surface for #22/#23 is now explicitly decided as
  `PRIVATE_GENERATIVE_SURFACE`: the #22/#23 generative implementation is
  repository-private, is not a supported package API, and is physically
  excluded from the npm package (`scripts/ai/generation/`,
  `scripts/ai/test-design/`, `scripts/ai/test-automation/`, plus three
  unreachable repository-only CI helpers). The supported public surface
  remains exactly the existing 19 root exports and the explicit
  `package.json` `exports` subpaths. Normative contract:
  [`docs/package-surface-v2.md`](docs/package-surface-v2.md); `ACG-A1`
  (PR #173) is merged and post-merge certified — see
  [§8](#8-current-critical-path)'s [closure
  evidence](#acg-a1-closure-evidence) for the authoritative record.
- **`A-2` — `CLOSED_ON_MAIN`** — evaluation/regression merge-blocking policy
  is formally specified by
  [`docs/evaluation-execution-policy-v1.md`](docs/evaluation-execution-policy-v1.md)
  and enforced by a single runtime authority
  (`scripts/ai/evaluation/execution-policy.js`): `v1`-`v5` are `INFORMATIONAL`
  (report `REGRESSED` truthfully, never block — a deliberate, evidenced
  decision, not an unaddressed default), `v6` is `STRICT` (only an exact
  match to its reviewed baseline exits 0). `CRW2-A2` (PR #162) is merged and
  post-merge certified — see [§8](#8-current-critical-path)'s
  [closure evidence](#crw2-a2-closure-evidence) for the authoritative
  record. This bullet is retained here only because this section
  historically enumerated `A-2` alongside the then-still-open
  architecture-level decisions (`A-1`, `A-3`, `D-2`) below — it is not
  itself an open architecture gate.
- **`A-3` — `CLOSED_ON_MAIN`** — the relationship between the #22/#23
  generative pipeline's own `RequirementModel`/`TestCaseModel` and RTI's
  deterministic `RequirementArtifact`/`TestDesignArtifact` is now
  explicitly decided as `SEPARATE_BOUNDED_CONTEXTS`, with one explicit,
  opt-in, one-directional seam: `RequirementArtifact[]` → `#22` evidence.
  `RequirementArtifact`/`RequirementModel` and `TestDesignArtifact`/
  `TestCaseModel` are not implicitly interchangeable. Normative contract:
  [`docs/architecture-model-boundary-v2.md`](docs/architecture-model-boundary-v2.md);
  `ACG-A3` (PR #171) is merged and post-merge certified — see [§8](#8-current-critical-path)'s
  [closure evidence](#acg-a3-closure-evidence) for the authoritative
  record. Any earlier "one generic core" language elsewhere describes
  RTI's own internal core only, not a claim that the two model families
  are unified.
- **`D-2` — `CLOSED_ON_MAIN`** — the `scripts/ai/test-design.js` vs.
  `scripts/ai/test-design/` naming collision between the RTI and #22/#23
  pipelines is resolved by renaming the private generative directory to
  `scripts/ai/generative-test-design/`, which no longer shares a base name
  with the deterministic `scripts/ai/test-design.js`. Normative contract:
  [`docs/package-surface-v2.md`](docs/package-surface-v2.md); `ACG-D2`
  (PR #175) is merged and post-merge certified — see
  [§8](#8-current-critical-path)'s [closure
  evidence](#acg-d2-closure-evidence) for the authoritative record.

## 15. Final target state

`CRW1` → `CRW2` → the Architecture Conformance Gate have all now closed
(see [Gate closure evidence](#architecture-conformance-gate-closure-evidence)
in §8); `AISEC-1` has since closed too (see [AISEC-1 closure
evidence](#aisec-1-closure-evidence) in §8), and so have `AISEC-2` (see
[AISEC-2 closure evidence](#aisec-2-closure-evidence) in §8) and `AISEC-3`
(see [AISEC-3 closure evidence](#aisec-3-closure-evidence) in §8); `GOV-AUTO-1`
is now `COMPLETE_ON_MAIN` (inserted before `AISEC-4`; see [§7](#7-owner-phase-order-decision)): its
design/reconciliation is merged and post-merge certified -- see [GOV-AUTO-1 design/reconciliation evidence](#gov-auto-1-designreconciliation-evidence) --
the ROADMAP synchronization recording that design has been reviewed under the required review lifecycle gate (review independence LIMITED -- same-session role separation), merged and post-merge certified (see [GOV-AUTO-1 ROADMAP synchronization closure evidence](#gov-auto-1-roadmap-synchronization-closure-evidence)),
and Wave 0, Wave 1, Wave 2, Wave 3 and Wave 4 have been merged and post-merge certified (see [GOV-AUTO-1 Wave 0 evidence](#gov-auto-1-wave-0-evidence), [GOV-AUTO-1 Wave 1 evidence](#gov-auto-1-wave-1-evidence), [GOV-AUTO-1 Wave 2 evidence](#gov-auto-1-wave-2-evidence), [GOV-AUTO-1 Wave 3 evidence](#gov-auto-1-wave-3-evidence) and [GOV-AUTO-1 Wave 4 evidence](#gov-auto-1-wave-4-evidence)).
Wave 5 / Stage `1G` is also merged and post-merge certified (PR #208; see
[Wave 5 closure evidence](#gov-auto-1-wave-5--stage-1g-closure-evidence)).
The earlier proposed `COMPLETE_ON_MAIN` transition is historical: its canonical
closure PR [#210](https://github.com/TarasovArtem/qa-ai-agent/pull/210)
merged as a `STANDARD_TWO_PARENT` commit
`35c8d72a06aa86c94bd0550e6d66715c5e27edb3`, and the fresh automatic
[push CI 37212895232](https://github.com/TarasovArtem/qa-ai-agent/actions/runs/37212895232)
passed on this exact merge SHA. `AISEC-4`
has since completed its research/design lifecycle (`COMPLETE_ON_MAIN`; see
[AISEC-4 closure evidence](#aisec-4-closure-evidence)). `AISEC-5` is also
`COMPLETE_ON_MAIN` for research/design (see [AISEC-5 closure evidence](#aisec-5-closure-evidence)),
and so is `AISEC-6` (see [AISEC-6 closure evidence](#aisec-6-closure-evidence)).
`AISEC-7` is also `COMPLETE_ON_MAIN` (PR #224; see [AISEC-7 closure
evidence](#aisec-7-closure-evidence)). The distinct Type & Schema Boundary Audit
is also `COMPLETE_ON_MAIN` (PR #227; see [closure
evidence](#type--schema-boundary-audit-closure-evidence)). Within applicable
Controlled-v1 release blockers / required remediations, `TSB-F01` + `TSB-F03`
are `COMPLETE_ON_MAIN / CLOSED` (PR #230; see [TSB-F01 + TSB-F03 remediation
closure evidence](#tsb-f01--tsb-f03-remediation-closure-evidence)), `TSB-F05`
is `COMPLETE_ON_MAIN / CLOSED` (PR #233; see [TSB-F05 remediation closure
evidence](#tsb-f05-remediation-closure-evidence)), `TSB-F06` + `ADV-01` is
`COMPLETE_ON_MAIN / CLOSED` (PR #235; see [TSB-F06 + ADV-01 remediation closure
evidence](#tsb-f06--adv-01-remediation-closure-evidence)), `TSB-F04` +
`TSB-F07` + `XI-01` + `XI-02` is `COMPLETE_ON_MAIN / CLOSED` (PR #238; see
[TSB-F04 + TSB-F07 + XI-01 + XI-02 remediation closure
evidence](#tsb-f04--tsb-f07--xi-01--xi-02-remediation-closure-evidence)),
`TSB-F02` remains conditional (trigger not currently met). Controlled-v1
stages 1–3 are `COMPLETE_ON_MAIN`, Stage 4 design is
`APPROVED / MERGED / POST-MERGE CERTIFIED`, Stage 4A implementation is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`, and Stage 4B is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`;
no sync grants any remaining step activation or implementation
authority. See
[§6](#gov-auto-1--governance-pre-review-framework) and
[§9](#9-aisec--agentic-trust--ai-security-foundation)).
This file will be updated at each transition;
`README.md`'s own roadmap section will continue to carry the detailed
technical evidence for whatever completes.

**Current delivery order:** TPR (bounded external preview, separately
authorized operations, NOT RELEASED) → Controlled Agent R1 (full Stage 5 and
other existing R1 gates remain required) → Full Autonomy. The following
Controlled-v1 sequence is retained for R1 only; it is not a prerequisite chain
that moves Stage 5 ahead of TPR. No lifecycle status or authority is changed.

**Controlled v1 two-stage release model (current).**

```text
OD-CONTROLLED-V1-RELEASE-MODEL:  APPROVED / FINAL PRODUCT STRATEGY DECISION
PR #220:                         MERGED / POST-MERGE CERTIFIED
merge SHA:                       ee8e090ab46e88972f2f364d561e955c4b3cfc73
TREE:                            429af1e56427e64872e8137e8fbfe1c0e6628274
Issue #221:                      CLOSED / COMPLETED (Controlled-v1 canonical ROADMAP sync)
AISEC-7:                         COMPLETE_ON_MAIN (PR #224; merge
                                 94c4057b6c9f07bf2cb49d92e92a523fa60c5e8d)
Issue #222:                      CLOSED / COMPLETED (AISEC-7 canonical closure sync; PR #225)
Type & Schema Boundary Audit:    COMPLETE_ON_MAIN (PR #227; merge
                                 7a4e4b9a7d9bab82d4258eee488075b70ba8aa75)
Issue #226:                      CLOSED / COMPLETED (Type & Schema Boundary Audit
                                 canonical closure sync; PR #228)
TSB-F01 + TSB-F03 remediation:   COMPLETE_ON_MAIN / CLOSED (PR #230; merge
                                 7d9b7f1ee0c263d1c0397b77723d173eb759c665;
                                 canonical closure sync PR #231)
TSB-F05 remediation:             COMPLETE_ON_MAIN / CLOSED (design PR #232;
                                 implementation PR #233; merge
                                 78356eee700df81517f36ba454a9794cf7170a83;
                                 canonical closure sync PR #234)
TSB-F06 + ADV-01 remediation:    COMPLETE_ON_MAIN / CLOSED (PR #235; merge
                                 30bca0183f1ffe75f87db9694f5e91a914ed4d73;
                                 ADV-01 SATISFIED WITH TSB-F06;
                                 canonical closure sync PR #236)
TSB-F04 + TSB-F07 + XI-01 + XI-02 remediation:
                                 COMPLETE_ON_MAIN / CLOSED / REMEDIATED /
                                 POST-MERGE CERTIFIED (design PR #237;
                                 implementation PR #238; merge
                                 8aa7c5191e662942f1d73539c740904d385c646d)
FT0 governance lifecycle:        PR #260 MERGED / POST-MERGE CERTIFIED
active engineering stream:        TPR ONLY (WIP = 1; see §3)
next R1 engineering lifecycle:    NOT AUTHORIZED (Stage 5; WIP = 1)
Audit findings:                  TSB-F01, TSB-F03, TSB-F04, TSB-F05, TSB-F06,
                                 TSB-F07 CLOSED_ON_MAIN / REMEDIATED;
                                 TSB-F02 OPEN / LOW / CONDITIONAL
                                 (closed 6 / open 1; ADV-01 not counted)
XI-01 / XI-02:                   CLOSED_ON_MAIN / REMEDIATED (separate from
                                 the seven TSB findings)
TSB-F05 review INFO findings:    ARCH-I1..ARCH-I4, SEC-I1..SEC-I4
                                 OPEN / PRESERVED
TSB-F06 review INFO findings:    ARCH-F06-I1..ARCH-F06-I4 OPEN / PRESERVED
SEC-F06-I1:                      OPEN / PRESERVED / OUTSIDE SCOPE
Triage-boundary review debt:     ARCH-IMPL-m01; 6 Architecture implementation
                                 INFO; SEC-IMPL-I01..SEC-IMPL-I04;
                                 SEC-C2-I01..SEC-C2-I07 OPEN / PRESERVED
TSB-F02 trigger:                 FALSE (no dependent supported consumer;
                                 remains OPEN / LOW / CONDITIONAL)
subsequent R1 lifecycle:         Stage 5 READY / NOT AUTHORIZED; separate PO
                                 authorization required; no R1 engineering
                                 stage authorized
Controlled-v1 productization:    Stages 1–3 COMPLETE_ON_MAIN
Stage 4 design:                  APPROVED / MERGED / POST-MERGE CERTIFIED
Stage 4A implementation:         COMPLETE_ON_MAIN / POST-MERGE CERTIFIED (PR #247)
Stage 4B activation:             COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
RELEASE_CAPABILITIES.reviewRecord / apply: enabled / enabled
                                 (validated target-owned config opt-in required)
RELEASE_CAPABILITIES.execute:    disabled
OD-06 execution design:          COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
                                 (PR #254; merge
                                 22ceb0682f9b56c2fbefdbad35273b7c21225d89;
                                 process-lifecycle containment only)
OD-06 Security review debt:      7 LOW + 5 INFO OPEN / PRESERVED (Stage 5 inputs)
OD-06 canonical closure sync:    PR #255 MERGED / POST-MERGE CERTIFIED
                                 (merge 52e23acf0f7e5d2f7fce2b406a27de51ae1af68c;
                                 fresh push CI 38691690831, SUCCESS)
OD-RATE-1 FT0 SEC-C1:             COMPLETE_ON_MAIN / POST-MERGE CERTIFIED
                                 (PR #259; merge 742ba32baa64a7fccf5f0af642c89cfdf10295e1;
                                 fresh push CI 39930474587, 7/7 PASS)
OD-RATE-1 FT0 closure sync:       PR #260 MERGED / POST-MERGE CERTIFIED
                                  (merge fd11db77df0c2fa3e71ffd6c5225a8e345d053c9; push CI 39957638452, 7/7 PASS)
OD-RATE-1 C2-R2 design Issue:    #258 OPEN / PARTIALLY_REMEDIATED
                                  (distinct; no FT1 authorization)
FT0 residual observations:      Windows EPERM UNVERIFIED; two synthetic IPC
                                 observations UNVERIFIED; no waiver
Stage 5 (execute):               READY / NOT AUTHORIZED
qa-agent-demo E2E validation:    NOT_STARTED
MEM / RAG / LEARN:               NOT_STARTED / NOT ACTIVATED
Controlled Release:              NOT APPROVED
Full autonomy:                   NOT APPROVED

Controlled-v1/R1 release sequence (historical scope; the separate TPR precedes Stage 5):
  AISEC-7 COMPLETE_ON_MAIN
  → Type & Schema Boundary Audit COMPLETE_ON_MAIN
  → applicable Controlled-v1 release blockers / required remediations
      (TSB-F01 + TSB-F03 COMPLETE_ON_MAIN; TSB-F05 COMPLETE_ON_MAIN;
       TSB-F06 + ADV-01 COMPLETE_ON_MAIN; TSB-F02 conditional, not
       triggered; TSB-F04 + TSB-F07 + XI-01 + XI-02 COMPLETE_ON_MAIN)
  → Controlled-v1 Stage 4A implementation (COMPLETE_ON_MAIN / POST-MERGE CERTIFIED)
  → Controlled-v1 Stage 4B activation
      (COMPLETE_ON_MAIN / POST-MERGE CERTIFIED)
  → OD-06 execution design (COMPLETE_ON_MAIN / POST-MERGE CERTIFIED; PR #254)
  → Controlled-v1 Stage 5 — execute (READY / NOT AUTHORIZED)
  → remaining Controlled-v1 productization stages as already designed
  → qa-agent-demo external E2E validation (NOT_STARTED)
  → QA AI Agent v1.0 Controlled Agent Release   (Stage 1; NOT APPROVED)
  → MEM-1 .. MEM-6
  → RAG-1 .. RAG-12
  → MEM-7 .. MEM-9
  → LEARN-1 .. LEARN-9
  → Full Project Strict Audit
  → Full-Autonomy productization / release      (Stage 2)
```

Conceptually, Controlled v1.0 is built on the current completed layers (core
pipelines #1-#23, RTI and the proven installation boundary — see
[§4](#4-completed-major-tracks)), guided by the completed `AISEC-1`..`AISEC-6`
research/design (target architecture, not implemented controls) and the
completed `AISEC-7` adversarial harness (evidence, not remediation) and the
completed Type & Schema Boundary Audit (finding classification, not
remediation), plus the approved productization design and completed stages
1–3 of the **Controlled-v1 supported product surface** between external consumers such as
`qa-agent-demo` and the private internal implementation. The Memory, Retrieval /
RAG and Feedback / Learning layers below are future Full-Autonomy layers; none
exists today. Stage 4 design is approved/merged/certified; Stage 4A runtime
implementation is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`. Stage 4B is
`COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`: reviewRecord/apply are enabled with
validated target-owned config opt-in; execute remains disabled. OD-06
(execution design) is `COMPLETE_ON_MAIN / POST-MERGE CERTIFIED`; Stage 5 is
`READY / NOT AUTHORIZED` and requires a separate owner authorization.

**Target architecture, including the layers recorded by this update**
(conceptual — not a claim that any of these layers are implemented;
see [§9](#9-aisec--agentic-trust--ai-security-foundation) and
[§10](#10-mem--agentic-memory-foundation) for current status of each):

```text
QA AI Agent Core
 |
 |- RTI Layer
 |   -> Requirements Sources
 |   -> Quality
 |   -> Test Design
 |   -> Traceability
 |   -> Destinations
 |
 |- Agentic Trust & Security
 |   -> threat model
 |   -> identity / authorization
 |   -> policy
 |   -> adversarial evaluation
 |
 |- Memory Layer
 |   -> scoped, provenance-aware persistent memory
 |
 |- Retrieval / RAG Layer
 |   -> source normalization
 |   -> indexing
 |   -> project-scoped retrieval
 |   -> trust/freshness filters
 |   -> reranking
 |
 |- Feedback / Learning Layer
 |   -> verified outcomes
 |   -> feedback records
 |   -> dataset eligibility
 |   -> evaluation
 |   -> optional model adaptation
 |
 |- Functional UI Domain
 |- API / Performance / Data / Security Testing domains
 |- Governance Profiles
 `- UI Control Plane + CLI/API/Library
```

This target state adds **trusted, project-grounded retrieval**,
**provenance-aware memory**, a **verified feedback loop**, and
**optional, controlled model adaptation** to the previously recorded
target — with runtime knowledge (RAG) architecturally separated from
weight adaptation (fine-tuning) throughout, per [§10](#10-mem--agentic-memory-foundation)'s
concept separation. It does not change any historical completion claim
recorded elsewhere in this file.

## 16. Historical roadmap provenance

This is the first version of this file. Prior to its creation, roadmap and
status information lived entirely in `README.md`'s own "Roadmap RTI" section
and roadmap-closure-state block, which remain the authoritative historical
record for every RTI-1 through RTI-8 stage, corrective, review, and merge —
see README.md directly for that full history. This file does not replace or
duplicate that history; it establishes the current-and-forward canonical
sequence going forward.
