"use strict";

/**
 * Roadmap ID-2 (External-Repository Installation Proof): the terminal
 * installation proof - a genuinely external repository (physically
 * outside the qa-ai-agent checkout, created via mkdtempSync) installs the
 * REAL `npm pack` artifact via a REAL `npm install <tarball>`, then
 * exercises the public API through nothing but `require("qa-ai-agent")`
 * (Roadmap ID-1). R1-B6: the four CI-triage pipeline stages are no longer
 * part of that API - this proof now shows they are unreachable from the
 * installed package (no root export, deep imports refused); their
 * fail-closed behavior stays covered by the in-repository module tests
 * (analyze-failure, project-knowledge wiring, runtime-config, adapter,
 * context-utils and project-b portability tests).
 *
 * Deliberately placed outside scripts/ai/** (never shipped with the
 * distributed package - see package.json's own `files` boundary) and
 * outside scripts/targets/** (this is an installation proof, not a
 * target-owned fixture like Targomo/Project B).
 *
 * CRITICAL DESIGN NOTE - why a real child process, not an in-process
 * absolute-path require(): `require("<abs path>/node_modules/qa-ai-agent")`
 * from THIS test file's own process would still correctly load the
 * installed files (Node treats an absolute directory argument via its
 * "main" field, never through the source checkout), but it would NOT
 * exercise package.json's `exports` field at all - Node's exports-map
 * encapsulation only activates for BARE SPECIFIER resolution
 * (`require("qa-ai-agent")`), which requires module resolution to
 * actually start from a file physically located inside the external
 * repository. This file therefore writes one small, ephemeral runner
 * script INTO the external repository itself and executes it as a real
 * child process (`node <externalRepo>/id2-runner.js`) - the only way to
 * prove the real end-consumer resolution path, including `exports`
 * encapsulation, end to end.
 *
 * Offline and deterministic throughout: no npm registry access (the
 * tarball is a local file), no GitHub, no AI provider.
 */

const { test: nodeTest, after } = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const crypto = require("node:crypto");
const { execFileSync, execSync } = require("node:child_process");

// Windows: `npm` resolves to `npm.cmd`, which execFileSync (unlike
// execSync) does not locate without shell involvement - matching the
// exact fix already established in scripts/ai/package-boundary.test.js.
// A double-quoted string command handles paths containing spaces (this
// checkout's own directory name is "Claude Code").
function npm(args, cwd) {
  return execSync(`npm ${args}`, { cwd, encoding: "utf8" });
}

const REPO_ROOT = path.resolve(__dirname, "..", "..");

// --- Minimal, safe child-process environment (Roadmap ID-2 §40: environment
// isolation) - built fresh per spawn, never inherits the outer test
// process's own AI_API_KEY/NODE_PATH/QA_FRAMEWORK/etc. Only PATH and the
// handful of Windows-required system variables are carried through so
// `node` itself can actually launch; every QA-agent-relevant variable is
// then set explicitly and intentionally per scenario.
function minimalEnv(overrides) {
  const base = {
    PATH: process.env.PATH,
    Path: process.env.Path, // Windows is case-insensitive but Node's env object is not
    SystemRoot: process.env.SystemRoot,
    ComSpec: process.env.ComSpec,
    TEMP: process.env.TEMP,
    TMP: process.env.TMP,
  };
  for (const key of Object.keys(base)) {
    if (base[key] === undefined) delete base[key];
  }
  return { ...base, ...overrides };
}

function sha256(buf) {
  return crypto.createHash("sha256").update(buf).digest("hex");
}

// Recursive content-hash manifest of a directory - Roadmap ID-2 §23
// (package immutability): a stronger proof than a shallow file-count
// check, since it also catches in-place content modification of an
// existing file, not only added/removed files.
function hashManifest(dir) {
  const manifest = {};
  function walk(current) {
    for (const entry of fs.readdirSync(current, { withFileTypes: true })) {
      const full = path.join(current, entry.name);
      if (entry.isDirectory()) {
        walk(full);
      } else if (entry.isFile()) {
        const rel = path.relative(dir, full).split(path.sep).join("/");
        manifest[rel] = sha256(fs.readFileSync(full));
      }
    }
  }
  walk(dir);
  return manifest;
}

const RUNNER_SCRIPT = `
"use strict";
const fs = require("fs");
const path = require("path");

const planPath = process.argv[2];
const plan = JSON.parse(fs.readFileSync(planPath, "utf8"));
const result = { steps: {}, errors: {} };

function tryStep(name, fn) {
  return Promise.resolve()
    .then(fn)
    .then((value) => { result.steps[name] = { ok: true }; })
    .catch((err) => { result.steps[name] = { ok: false }; result.errors[name] = (err && err.message) ? err.message : String(err); });
}

async function main() {
  // Bare specifier resolution - this is the whole point of this runner
  // running as its own child process rooted inside the external repo:
  // this is EXACTLY what a real external consumer's own code would write.
  const api = require("qa-ai-agent");
  result.resolvedPath = require.resolve("qa-ai-agent");
  result.apiKeys = Object.keys(api).sort();
  // R1-B6: the four CI-triage namespaces must be absent, and their modules
  // (still shipped for the release-disabled CLI route) must not be
  // importable through the package specifier.
  result.triageNamespacesPresent = ["aggregateBrowserContext", "analyzeFailure", "collectContext", "collectHistory"].filter((n) => n in api);
  result.triageDeepImports = {};
  for (const m of ["collect-context", "collect-history", "analyze-failure", "aggregate-browser-context", "cli/stage-runner.js"]) {
    try {
      require("qa-ai-agent/scripts/ai/" + m);
      result.triageDeepImports[m] = "loaded";
    } catch (err) {
      result.triageDeepImports[m] = err.code;
    }
  }

  try {
    require("qa-ai-agent/scripts/ai/context-utils");
    result.deepImportBlocked = false;
  } catch (err) {
    result.deepImportBlocked = err.code === "ERR_PACKAGE_PATH_NOT_EXPORTED";
  }

  if (plan.mode === "requirements") {
    await tryStep("loadRequirementsFromFile", () => {
      result.requirementArtifacts = api.loadRequirementsFromFile({ repositoryRoot: plan.repositoryRoot, filePath: plan.requirementsFilePath });
    });
  } else if (plan.mode === "requirementsQualityComposition") {
    await tryStep("loadRequirementsFromFile", () => {
      result.requirementArtifacts = api.loadRequirementsFromFile({ repositoryRoot: plan.repositoryRoot, filePath: plan.requirementsFilePath });
    });
    if (result.requirementArtifacts) {
      await tryStep("analyzeRequirementsQuality", () => {
        result.qualityResults = api.analyzeRequirementsQuality(result.requirementArtifacts);
      });
    }
  } else if (plan.mode === "testDesignComposition") {
    await tryStep("loadRequirementsFromFile", () => {
      result.requirementArtifacts = api.loadRequirementsFromFile({ repositoryRoot: plan.repositoryRoot, filePath: plan.requirementsFilePath });
    });
    if (result.requirementArtifacts) {
      await tryStep("analyzeRequirementsQuality", () => {
        result.qualityResults = api.analyzeRequirementsQuality(result.requirementArtifacts);
      });
    }
    if (result.requirementArtifacts) {
      await tryStep("generateTestDesigns", () => {
        result.testDesigns = api.generateTestDesigns(result.requirementArtifacts);
      });
    }
  } else if (plan.mode === "traceabilityCoverageComposition") {
    await tryStep("loadRequirementsFromFile", () => {
      result.requirementArtifacts = api.loadRequirementsFromFile({ repositoryRoot: plan.repositoryRoot, filePath: plan.requirementsFilePath });
    });
    if (result.requirementArtifacts) {
      await tryStep("analyzeRequirementsQuality", () => {
        result.qualityResults = api.analyzeRequirementsQuality(result.requirementArtifacts);
      });
    }
    if (result.requirementArtifacts) {
      await tryStep("generateTestDesigns", () => {
        result.testDesigns = api.generateTestDesigns(result.requirementArtifacts);
      });
    }
    if (result.requirementArtifacts && result.testDesigns) {
      const suppliedTestDesigns = plan.coverageTestDesignIndexes
        ? plan.coverageTestDesignIndexes.map((i) => result.testDesigns[i])
        : result.testDesigns;
      await tryStep("buildRequirementTraceability", () => {
        result.traceabilityLinks = api.buildRequirementTraceability(result.requirementArtifacts, suppliedTestDesigns);
      });
      await tryStep("analyzeRequirementsCoverage", () => {
        result.coverageResults = api.analyzeRequirementsCoverage(result.requirementArtifacts, suppliedTestDesigns);
      });
    }
  } else if (plan.mode === "providerComposition") {
    // Consumer-authored fake provider - no vendor SDK, no deep import,
    // defined entirely inline using only the installed package's own
    // public API (Roadmap RTI-6).
    const provider = {
      id: "external-consumer-provider",
      async read() {
        return plan.providerArtifacts;
      },
    };
    await tryStep("loadRequirementsFromProvider", async () => {
      result.requirementArtifacts = await api.loadRequirementsFromProvider(provider);
    });
    if (result.requirementArtifacts && result.requirementArtifacts.length > 0) {
      await tryStep("analyzeRequirementsQuality", () => {
        result.qualityResults = api.analyzeRequirementsQuality(result.requirementArtifacts);
      });
      await tryStep("generateTestDesigns", () => {
        result.testDesigns = api.generateTestDesigns(result.requirementArtifacts);
      });
      await tryStep("buildRequirementTraceability", () => {
        result.traceabilityLinks = api.buildRequirementTraceability(result.requirementArtifacts, result.testDesigns);
      });
      await tryStep("analyzeRequirementsCoverage", () => {
        result.coverageResults = api.analyzeRequirementsCoverage(result.requirementArtifacts, result.testDesigns);
      });
    }
    try {
      require("qa-ai-agent/scripts/ai/requirements-source-provider");
      result.rti6DeepImportBlocked = false;
    } catch (err) {
      result.rti6DeepImportBlocked = err.code === "ERR_PACKAGE_PATH_NOT_EXPORTED";
    }
  }

  // TSB-F05-D1-C1: hostile ProjectProfile inputs cannot travel through a
  // JSON plan, so this consumer process builds them itself and exercises
  // ONLY the supported root export (bare require above).
  if (plan.projectProfileProof) {
    const proof = {};
    const base = plan.projectProfileProof.valid;
    const valid = { id: base.id, displayName: base.displayName, knownProjectConstraints: base.knownProjectConstraints.slice() };
    const snapshot = api.assertValidProjectProfile(valid, "external-consumer");
    proof.detached = snapshot !== valid && snapshot.knownProjectConstraints !== valid.knownProjectConstraints;
    proof.frozen = Object.isFrozen(snapshot) && Object.isFrozen(snapshot.knownProjectConstraints);
    proof.equalContent = JSON.stringify(snapshot) === JSON.stringify(base);
    valid.displayName = "MUTATED_AFTER_ASSERT";
    valid.knownProjectConstraints.push("MUTATED_AFTER_ASSERT");
    proof.mutationIsolated = JSON.stringify(snapshot) === JSON.stringify(base);

    const counters = { getter: 0, trap: 0 };
    const accessor = { id: base.id, knownProjectConstraints: base.knownProjectConstraints.slice() };
    Object.defineProperty(accessor, "displayName", { enumerable: true, get() { counters.getter += 1; return base.displayName; } });
    const trapHandler = {};
    for (const trap of ["get", "has", "ownKeys", "getOwnPropertyDescriptor", "getPrototypeOf"]) {
      trapHandler[trap] = function () { counters.trap += 1; throw new Error("TRAP_SECRET"); };
    }
    const cases = {
      extraKey: Object.assign({}, base, { extra: "x" }),
      accessor: accessor,
      proxy: new Proxy(Object.assign({}, base), trapHandler),
      proxiedConstraints: Object.assign({}, base, { knownProjectConstraints: new Proxy(base.knownProjectConstraints.slice(), trapHandler) }),
      oversized: Object.assign({}, base, { displayName: "d".repeat(257) }),
    };
    proof.rejections = {};
    for (const name of Object.keys(cases)) {
      try {
        api.assertValidProjectProfile(cases[name], "external-consumer");
        proof.rejections[name] = "ACCEPTED";
      } catch (err) {
        proof.rejections[name] = String(err.message).split(":")[0];
        if (String(err.message).includes("TRAP_SECRET")) proof.rejections[name] += "+LEAKED";
      }
    }
    proof.getterCalls = counters.getter;
    proof.trapCalls = counters.trap;
    proof.internalsNotRootExported = !("inspectProjectProfile" in api) && !("validateProjectProfile" in api);
    try {
      require("qa-ai-agent/scripts/ai/project-profile");
      proof.deepImportBlocked = false;
    } catch (err) {
      proof.deepImportBlocked = err.code === "ERR_PACKAGE_PATH_NOT_EXPORTED";
    }
    result.projectProfileProof = proof;
  }

  fs.writeFileSync(plan.resultPath, JSON.stringify(result, null, 2));
}

main().catch((err) => {
  fs.writeFileSync(plan.resultPath, JSON.stringify({ fatalError: (err && err.message) ? err.message : String(err) }, null, 2));
  process.exitCode = 1;
});
`;

function writeJson(dir, relPath, obj) {
  const full = path.join(dir, relPath);
  fs.mkdirSync(path.dirname(full), { recursive: true });
  fs.writeFileSync(full, JSON.stringify(obj, null, 2));
}

function readJson(full) {
  return JSON.parse(fs.readFileSync(full, "utf8"));
}

// Roadmap ID-2: `exitCode`/`stderr` are captured alongside the runner's own
// result.json because analyze-failure.js's main() has its own established,
// pre-existing fail-closed convention (see scripts/ai/analyze-failure.js's
// own fail() function): a configuration error there is logged via
// console.error and converted to `process.exitCode = 1` WITHOUT ever
// rejecting the returned promise (unlike collect-context.js's main(),
// which lets an adapter's FrameworkRuntimeConfig validation error
// propagate as a real thrown/rejected error). A test asserting on
// analyzeFailure specifically must therefore check the child process's own
// exit code and stderr, never assume `steps.analyzeFailure.ok === false`.
function runPlan(externalRepoDir, plan, env) {
  const planPath = path.join(externalRepoDir, `id2-plan-${crypto.randomBytes(4).toString("hex")}.json`);
  const resultPath = path.join(externalRepoDir, `id2-result-${crypto.randomBytes(4).toString("hex")}.json`);
  writeJson(externalRepoDir, path.basename(planPath), { ...plan, resultPath });
  let exitCode = 0;
  let stderr = "";
  try {
    execFileSync(process.execPath, [path.join(externalRepoDir, "id2-runner.js"), planPath], {
      cwd: externalRepoDir,
      env: env,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "pipe"],
    });
  } catch (err) {
    // Expected for the negative-control scenarios - never a hard test
    // failure by itself; the captured exit code / stderr / result.json
    // content are the actual sources of truth, asserted on by each test.
    exitCode = typeof err.status === "number" ? err.status : 1;
    stderr = err.stderr ? err.stderr.toString() : "";
  }
  const result = readJson(resultPath);
  fs.rmSync(planPath, { force: true });
  fs.rmSync(resultPath, { force: true });
  return { ...result, __exitCode: exitCode, __stderr: stderr };
}

// --- Module-level fixtures (built once in the bootstrap test below, reused
// across the 14 dependent tests that follow it) ---
//
// CRW2-B4: a shared fixture built in a `before()` hook that throws makes
// every dependent test in this file independently report FAILED with the
// exact same raw npm/fs stack trace (reproduced: 14/14 tests fail,
// identical trace, when the fixture build fails) - still fail-closed
// (exit code stays non-zero, nothing silently passes or skips), but the
// report reads as "14 independent product/test defects" rather than the
// true "1 infrastructure/fixture-build failure blocked 14 unrelated-
// looking checks", which is misleading test evidence. Fix: the fixture is
// now built inside one explicit, first-run "ID-2 bootstrap" test instead
// of a hook - a setup failure there surfaces the real root cause exactly
// once, in one clearly-labeled failure - and every dependent test below
// (via the local `test()` wrapper, shadowing node:test's own) still fails
// closed on a bootstrap failure, but with a short, clearly-labeled
// TEST_INFRA_SETUP_FAILED message pointing back at the bootstrap test's
// own failure, instead of re-deriving/re-printing the same raw error 14
// times. No dependent test can misreport PASS or silently SKIP when the
// bootstrap fixture is missing - see this file's own test coverage for
// both the bootstrap-failure and bootstrap-success paths.

let tarballPath;
let scratchDir;
let externalRepoDir;
let preInstallManifest;
let bootstrapError = null;

nodeTest("ID-2 bootstrap: builds the shared external-repository fixture (npm pack + npm install into a temp external repo)", () => {
  try {
    scratchDir = fs.mkdtempSync(path.join(os.tmpdir(), "id2-scratch-"));
    const packOutput = npm(`pack --json --pack-destination "${scratchDir}"`, REPO_ROOT);
    const packed = JSON.parse(packOutput)[0];
    tarballPath = path.join(scratchDir, packed.filename);
    assert.ok(fs.existsSync(tarballPath), "npm pack must produce a real tarball file");

    externalRepoDir = fs.mkdtempSync(path.join(os.tmpdir(), "id2-external-repo-"));
    npm("init -y", externalRepoDir);
    npm(`install --no-audit --no-fund "${tarballPath}"`, externalRepoDir);

    fs.writeFileSync(path.join(externalRepoDir, "id2-runner.js"), RUNNER_SCRIPT);

    preInstallManifest = hashManifest(path.join(externalRepoDir, "node_modules", "qa-ai-agent"));
  } catch (err) {
    bootstrapError = err;
    throw err; // this test's own failure is the single, authoritative root-cause report
  }
});

after(() => {
  if (scratchDir) fs.rmSync(scratchDir, { recursive: true, force: true });
  if (externalRepoDir) fs.rmSync(externalRepoDir, { recursive: true, force: true });
});

// Shadows node:test's own `test` for every registration below this point.
// A REQUIRED dependency (the bootstrap fixture) that failed to build must
// never let a dependent test proceed as though it succeeded - each
// dependent test still fails closed (never a false PASS, never a silent
// SKIP), but with a short, clearly-labeled message instead of repeating
// the bootstrap's own raw error 14 times over.
function test(name, fn) {
  return nodeTest(name, () => {
    if (bootstrapError) {
      throw new Error(
        `TEST_INFRA_SETUP_FAILED: the shared "ID-2 bootstrap" fixture failed to build - see that test's own failure for the real root cause (${bootstrapError.message})`,
      );
    }
    return fn();
  });
}

// --- 1. Physical externality --------------------------------------------

test("ID-2: the external repository is physically outside the qa-ai-agent checkout", () => {
  const qaRoot = fs.realpathSync(REPO_ROOT);
  const extRoot = fs.realpathSync(externalRepoDir);
  assert.notEqual(extRoot, qaRoot);
  assert.equal(extRoot.startsWith(qaRoot + path.sep), false);
  assert.ok(fs.existsSync(path.join(externalRepoDir, "node_modules", "qa-ai-agent")));
});

// --- 2. R1-B6: the CI-triage stages are unreachable from the installed package

test("ID-2 / R1-B6: the four CI-triage stages are not reachable from the installed package (no root export, deep imports refused); the package resolves from the external repository and is not mutated", () => {
  const result = runPlan(externalRepoDir, { mode: "none", repositoryRoot: externalRepoDir }, minimalEnv());

  // --- Source-checkout independence -----------------------------------
  assert.equal(result.fatalError, undefined, JSON.stringify(result));
  assert.ok(result.resolvedPath.includes(externalRepoDir) || fs.realpathSync(result.resolvedPath).startsWith(fs.realpathSync(externalRepoDir)));
  assert.equal(result.resolvedPath.toLowerCase().includes("desktop\\claude code") || result.resolvedPath.toLowerCase().includes("desktop/claude code"), false);
  assert.deepEqual(result.apiKeys, [
    "analyzeRequirementQuality",
    "analyzeRequirementsCoverage",
    "analyzeRequirementsQuality",
    "assertValidFrameworkRuntimeConfig",
    "assertValidProjectKnowledgeConfig",
    "assertValidProjectProfile",
    "assertValidRepositoryRoot",
    "assertValidRequirementArtifact",
    "assertValidTestDesignArtifact",
    "buildRequirementTraceability",
    "generateTestDesign",
    "generateTestDesigns",
    "loadRequirementsFromFile",
    "loadRequirementsFromProvider",
    "publishTestDesigns",
  ]);
  assert.equal(result.deepImportBlocked, true, "a deep import into an unsupported internal path must be blocked by the exports field");

  // --- R1-B6: no route to the triage stages ----------------------------
  assert.deepEqual(result.triageNamespacesPresent, [], "no CI-triage namespace on the installed root");
  for (const [m, code] of Object.entries(result.triageDeepImports)) assert.equal(code, "ERR_PACKAGE_PATH_NOT_EXPORTED", m);
  // Non-vacuity: the modules ARE physically shipped (release-disabled CLI
  // route), so the refusal above is the exports boundary, not absence.
  for (const f of ["collect-context.js", "collect-history.js", "analyze-failure.js", "aggregate-browser-context.js", "cli/stage-runner.js"]) {
    assert.ok(fs.existsSync(path.join(externalRepoDir, "node_modules", "qa-ai-agent", "scripts", "ai", ...f.split("/"))), `${f} ships`);
  }
  assert.equal(fs.existsSync(path.join(externalRepoDir, "reports", "ai")), false, "nothing triage-shaped was written");

  // --- Package immutability ---------------------------------------------
  const postManifest = hashManifest(path.join(externalRepoDir, "node_modules", "qa-ai-agent"));
  assert.deepEqual(postManifest, preInstallManifest, "the installed package tree must be byte-identical");
});

// --- 6. Roadmap RTI-2: loadRequirementsFromFile works from the installed package ---

test("RTI-2: loadRequirementsFromFile ingests a genuine external requirements file through the installed package", () => {
  const targetRoot = fs.mkdtempSync(path.join(os.tmpdir(), "rti2-target-requirements-"));
  try {
    writeJson(targetRoot, "requirements/requirements.json", {
      schemaVersion: 1,
      requirements: [
        {
          id: "EXTERNAL-REQ-1",
          type: "user-story",
          title: "External install proof requirement",
          content: "RTI2_EXTERNAL_INSTALL_SENTINEL",
          acceptanceCriteria: [{ id: "AC-1", text: "The installed package normalizes this requirement." }],
        },
      ],
    });

    const plan = { mode: "requirements", repositoryRoot: targetRoot, requirementsFilePath: "requirements/requirements.json" };
    const result = runPlan(externalRepoDir, plan, minimalEnv({}));

    assert.equal(result.fatalError, undefined, JSON.stringify(result));
    assert.equal(result.steps.loadRequirementsFromFile.ok, true, JSON.stringify(result.errors));
    assert.equal(result.requirementArtifacts.length, 1);
    const [artifact] = result.requirementArtifacts;
    assert.equal(artifact.id, "EXTERNAL-REQ-1");
    assert.equal(artifact.content, "RTI2_EXTERNAL_INSTALL_SENTINEL");
    assert.deepEqual(artifact.source, { type: "file", sourceId: "EXTERNAL-REQ-1", location: "requirements/requirements.json" });
  } finally {
    fs.rmSync(targetRoot, { recursive: true, force: true });
  }
});

test("RTI-2 SECURITY: loadRequirementsFromFile rejects an outside-root requirements path from the installed package, sentinel never leaks", () => {
  const targetRoot = fs.mkdtempSync(path.join(os.tmpdir(), "rti2-target-outside-"));
  const outsideDir = fs.mkdtempSync(path.join(os.tmpdir(), "rti2-outside-secret-"));
  try {
    writeJson(outsideDir, "secret.json", {
      schemaVersion: 1,
      requirements: [{ id: "OUTSIDE-1", type: "requirement", title: "t", content: "RTI2_OUTSIDE_SECRET_MUST_NOT_LEAK" }],
    });

    const plan = { mode: "requirements", repositoryRoot: targetRoot, requirementsFilePath: path.join(outsideDir, "secret.json") };
    const result = runPlan(externalRepoDir, plan, minimalEnv({}));

    assert.equal(result.steps.loadRequirementsFromFile.ok, false);
    assert.match(result.errors.loadRequirementsFromFile, /REQUIREMENTS_FILE_OUTSIDE_ROOT/);
    assert.equal(result.errors.loadRequirementsFromFile.includes("RTI2_OUTSIDE_SECRET_MUST_NOT_LEAK"), false);
  } finally {
    fs.rmSync(targetRoot, { recursive: true, force: true });
    fs.rmSync(outsideDir, { recursive: true, force: true });
  }
});

// --- 7. Roadmap RTI-3: RTI-1 + RTI-2 + RTI-3 composition through the installed package ---

test("RTI-3: loadRequirementsFromFile + analyzeRequirementsQuality compose end to end through the installed package", () => {
  const targetRoot = fs.mkdtempSync(path.join(os.tmpdir(), "rti3-target-compose-"));
  try {
    writeJson(targetRoot, "requirements/requirements.json", {
      schemaVersion: 1,
      requirements: [
        {
          id: "REQ-READY",
          type: "user-story",
          title: "Login returns HTTP 200",
          content: "The API must return HTTP 200 when valid credentials are supplied.",
          acceptanceCriteria: [{ text: "Given valid credentials, the API returns HTTP 200." }],
        },
        {
          id: "REQ-AMBIGUOUS",
          type: "non-functional-requirement",
          title: "Search performance",
          content: "The search results should load quickly.",
        },
        {
          id: "REQ-UNRELATED-SIGNAL",
          type: "non-functional-requirement",
          title: "Response performance",
          content: "The API should respond quickly.",
          acceptanceCriteria: [{ text: "Return HTTP 200 on success." }],
        },
        {
          id: "REQ-SCALABLE-UNRESOLVED",
          type: "non-functional-requirement",
          title: "Scalability",
          content: "The system should be scalable.",
          acceptanceCriteria: [{ text: "99.9% uptime." }],
        },
      ],
    });

    const plan = { mode: "requirementsQualityComposition", repositoryRoot: targetRoot, requirementsFilePath: "requirements/requirements.json" };
    const result = runPlan(externalRepoDir, plan, minimalEnv({}));

    assert.equal(result.fatalError, undefined, JSON.stringify(result));
    assert.equal(result.steps.loadRequirementsFromFile.ok, true, JSON.stringify(result.errors));
    assert.equal(result.steps.analyzeRequirementsQuality.ok, true, JSON.stringify(result.errors));
    assert.equal(result.requirementArtifacts.length, 4);
    assert.equal(result.qualityResults.length, 4);

    const [ready, ambiguous, unrelatedSignal, scalableUnresolved] = result.qualityResults;
    assert.equal(ready.artifactId, "REQ-READY");
    assert.equal(ready.status, "READY");
    assert.deepEqual(ready.issues, []);

    assert.equal(ambiguous.artifactId, "REQ-AMBIGUOUS");
    assert.equal(ambiguous.status, "AMBIGUOUS");
    assert.deepEqual(ambiguous.issues.map((i) => i.code), ["MISSING_MEASURABLE_CRITERION"]);
    assert.equal(/\d/.test(JSON.stringify(ambiguous)), false, "must never invent a numeric threshold");

    // RTI-3 corrective proof, exercised through the genuinely installed
    // package (not just the internal unit test suite): an unrelated HTTP
    // status code in an acceptance criterion must never suppress a vague
    // performance claim about a different dimension - this must NOT be
    // READY.
    assert.equal(unrelatedSignal.artifactId, "REQ-UNRELATED-SIGNAL");
    assert.equal(unrelatedSignal.status, "AMBIGUOUS");
    assert.deepEqual(unrelatedSignal.issues.map((i) => i.code), ["MISSING_MEASURABLE_CRITERION"]);

    // RTI-3 second corrective proof, exercised through the genuinely
    // installed package: an uptime percentage must never resolve a
    // scalability claim - uptime says nothing about capacity/throughput
    // under increasing load. This must NOT be READY.
    assert.equal(scalableUnresolved.artifactId, "REQ-SCALABLE-UNRESOLVED");
    assert.equal(scalableUnresolved.status, "AMBIGUOUS");
    assert.deepEqual(scalableUnresolved.issues.map((i) => i.code), ["MISSING_MEASURABLE_CRITERION"]);
  } finally {
    fs.rmSync(targetRoot, { recursive: true, force: true });
  }
});

// --- 8. Roadmap RTI-4: RTI-2 + RTI-3 + RTI-4 composition through the installed package ---

test("RTI-4: loadRequirementsFromFile + analyzeRequirementsQuality + generateTestDesigns compose end to end through the installed package (external READY case)", () => {
  const targetRoot = fs.mkdtempSync(path.join(os.tmpdir(), "rti4-target-compose-"));
  try {
    writeJson(targetRoot, "requirements/requirements.json", {
      schemaVersion: 1,
      requirements: [
        {
          id: "REQ-EXT-1",
          type: "requirement",
          title: "API response",
          content: "When a valid request is submitted, the API returns HTTP 200.",
        },
      ],
    });

    const plan = { mode: "testDesignComposition", repositoryRoot: targetRoot, requirementsFilePath: "requirements/requirements.json" };
    const result = runPlan(externalRepoDir, plan, minimalEnv({}));

    assert.equal(result.fatalError, undefined, JSON.stringify(result));
    assert.equal(result.steps.loadRequirementsFromFile.ok, true, JSON.stringify(result.errors));
    assert.equal(result.steps.analyzeRequirementsQuality.ok, true, JSON.stringify(result.errors));
    assert.equal(result.steps.generateTestDesigns.ok, true, JSON.stringify(result.errors));
    assert.equal(result.qualityResults[0].status, "READY");
    assert.equal(result.testDesigns.length, 1);
    assert.equal(result.testDesigns[0].requirementId, "REQ-EXT-1");
    assert.equal(result.testDesigns[0].id, "REQ-EXT-1::test::1");
    assert.match(result.testDesigns[0].objective, /When a valid request is submitted, the API returns HTTP 200\./);
    const otherThreeDigitNumbers = (JSON.stringify(result.testDesigns).match(/\d{3}/g) || []).filter((n) => n !== "200");
    assert.deepEqual(otherThreeDigitNumbers, [], "must never invent an additional HTTP status beyond the one explicitly in source");
  } finally {
    fs.rmSync(targetRoot, { recursive: true, force: true });
  }
});

test("RTI-4: an external non-READY requirement refuses test design generation through the installed package (fail closed, no partial result)", () => {
  const targetRoot = fs.mkdtempSync(path.join(os.tmpdir(), "rti4-target-nonready-"));
  try {
    writeJson(targetRoot, "requirements/requirements.json", {
      schemaVersion: 1,
      requirements: [
        {
          id: "REQ-EXT-VAGUE",
          type: "non-functional-requirement",
          title: "Response performance",
          content: "The API should respond quickly.",
        },
      ],
    });

    const plan = { mode: "testDesignComposition", repositoryRoot: targetRoot, requirementsFilePath: "requirements/requirements.json" };
    const result = runPlan(externalRepoDir, plan, minimalEnv({}));

    assert.equal(result.steps.loadRequirementsFromFile.ok, true, JSON.stringify(result.errors));
    assert.equal(result.steps.analyzeRequirementsQuality.ok, true, JSON.stringify(result.errors));
    assert.equal(result.qualityResults[0].status, "AMBIGUOUS");
    assert.equal(result.steps.generateTestDesigns.ok, false);
    assert.match(result.errors.generateTestDesigns, /TEST_DESIGN_REQUIREMENT_NOT_READY/);
    assert.equal(result.testDesigns, undefined, "no partial test design output may be produced");
  } finally {
    fs.rmSync(targetRoot, { recursive: true, force: true });
  }
});

// --- 9. Roadmap RTI-5: RTI-2 + RTI-3 + RTI-4 + RTI-5 composition through the installed package ---

test("RTI-5: loadRequirementsFromFile + analyzeRequirementsQuality + generateTestDesigns + buildRequirementTraceability/analyzeRequirementsCoverage compose end to end through the installed package (external full-coverage case)", () => {
  const targetRoot = fs.mkdtempSync(path.join(os.tmpdir(), "rti5-target-full-"));
  try {
    writeJson(targetRoot, "requirements/requirements.json", {
      schemaVersion: 1,
      requirements: [
        {
          id: "REQ-EXT-COV",
          type: "requirement",
          title: "Login",
          content: "The system enforces access control.",
          acceptanceCriteria: [
            { id: "AC-1", text: "When valid credentials are supplied, the API returns HTTP 200." },
            { id: "AC-2", text: "When invalid credentials are supplied, the API returns HTTP 401." },
          ],
        },
      ],
    });

    const plan = { mode: "traceabilityCoverageComposition", repositoryRoot: targetRoot, requirementsFilePath: "requirements/requirements.json" };
    const result = runPlan(externalRepoDir, plan, minimalEnv({}));

    assert.equal(result.fatalError, undefined, JSON.stringify(result));
    assert.equal(result.steps.generateTestDesigns.ok, true, JSON.stringify(result.errors));
    assert.equal(result.steps.buildRequirementTraceability.ok, true, JSON.stringify(result.errors));
    assert.equal(result.steps.analyzeRequirementsCoverage.ok, true, JSON.stringify(result.errors));
    assert.equal(result.testDesigns.length, 2);
    assert.equal(result.traceabilityLinks.length, 2);

    const [coverage] = result.coverageResults;
    assert.equal(coverage.requirementId, "REQ-EXT-COV");
    assert.equal(coverage.status, "FULLY_COVERED");
    assert.equal(coverage.totalCriteria, 2);
    assert.equal(coverage.coveredCriteria, 2);
    assert.equal(coverage.uncoveredCriteria, 0);
    assert.deepEqual(coverage.unmappedTestDesignIds, []);
  } finally {
    fs.rmSync(targetRoot, { recursive: true, force: true });
  }
});

test("RTI-5: passing only a subset of the installed package's own generated test designs into analyzeRequirementsCoverage produces PARTIALLY_COVERED (coverage analyzes exactly what was supplied)", () => {
  const targetRoot = fs.mkdtempSync(path.join(os.tmpdir(), "rti5-target-partial-"));
  try {
    writeJson(targetRoot, "requirements/requirements.json", {
      schemaVersion: 1,
      requirements: [
        {
          id: "REQ-EXT-PARTIAL",
          type: "requirement",
          title: "Login",
          content: "The system enforces access control.",
          acceptanceCriteria: [
            { id: "AC-1", text: "When valid credentials are supplied, the API returns HTTP 200." },
            { id: "AC-2", text: "When invalid credentials are supplied, the API returns HTTP 401." },
          ],
        },
      ],
    });

    // Deliberately supply only the FIRST generated design to coverage
    // analysis - proves RTI-5 analyzes exactly the testDesigns[] it was
    // given, never assuming RTI-4 always generated a complete set.
    const plan = {
      mode: "traceabilityCoverageComposition",
      repositoryRoot: targetRoot,
      requirementsFilePath: "requirements/requirements.json",
      coverageTestDesignIndexes: [0],
    };
    const result = runPlan(externalRepoDir, plan, minimalEnv({}));

    assert.equal(result.fatalError, undefined, JSON.stringify(result));
    assert.equal(result.steps.analyzeRequirementsCoverage.ok, true, JSON.stringify(result.errors));
    assert.equal(result.testDesigns.length, 2, "RTI-4 still generated both designs");
    assert.equal(result.traceabilityLinks.length, 1, "but only one was supplied to RTI-5");

    const [coverage] = result.coverageResults;
    assert.equal(coverage.status, "PARTIALLY_COVERED");
    assert.equal(coverage.coveredCriteria, 1);
    assert.equal(coverage.uncoveredCriteria, 1);
    assert.equal(coverage.criteria.find((c) => c.criterionId === "AC-1").covered, true);
    assert.equal(coverage.criteria.find((c) => c.criterionId === "AC-2").covered, false);
  } finally {
    fs.rmSync(targetRoot, { recursive: true, force: true });
  }
});

// --- 10. Roadmap RTI-6: consumer-authored fake provider composes end to end through the installed package ---

test("RTI-6: a consumer-authored fake provider (no vendor SDK, no deep import) composes loadRequirementsFromProvider -> analyzeRequirementsQuality -> generateTestDesigns -> buildRequirementTraceability -> analyzeRequirementsCoverage through the installed package", () => {
  const plan = {
    mode: "providerComposition",
    providerArtifacts: [
      {
        id: "EXT-PROVIDER-REQ",
        type: "requirement",
        title: "Access control",
        content: "The system enforces access control.",
        acceptanceCriteria: [
          { id: "AC-1", text: "Valid credentials return HTTP 200." },
          { id: "AC-2", text: "Invalid credentials return HTTP 401." },
        ],
        source: { type: "external-consumer-system", sourceId: "NATIVE-9182", location: "external://consumer-provider/9182" },
      },
    ],
  };
  const result = runPlan(externalRepoDir, plan, minimalEnv({}));

  assert.equal(result.fatalError, undefined, JSON.stringify(result));
  assert.equal(result.steps.loadRequirementsFromProvider.ok, true, JSON.stringify(result.errors));
  assert.equal(result.requirementArtifacts.length, 1);
  assert.deepEqual(result.requirementArtifacts[0].source, {
    type: "external-consumer-system",
    sourceId: "NATIVE-9182",
    location: "external://consumer-provider/9182",
  });

  assert.equal(result.steps.analyzeRequirementsQuality.ok, true, JSON.stringify(result.errors));
  assert.equal(result.steps.generateTestDesigns.ok, true, JSON.stringify(result.errors));
  assert.equal(result.steps.buildRequirementTraceability.ok, true, JSON.stringify(result.errors));
  assert.equal(result.steps.analyzeRequirementsCoverage.ok, true, JSON.stringify(result.errors));

  assert.equal(result.testDesigns.length, 2);
  assert.equal(result.traceabilityLinks.length, 2);
  const [coverage] = result.coverageResults;
  assert.equal(coverage.status, "FULLY_COVERED");
  assert.equal(coverage.coveredCriteria, 2);

  assert.equal(result.rti6DeepImportBlocked, true, "a deep import into requirements-source-provider.js must be blocked by the exports field");
});

test("RTI-6: a fake provider returning an empty result is valid through the installed package (zero external requirements is not an error)", () => {
  const plan = { mode: "providerComposition", providerArtifacts: [] };
  const result = runPlan(externalRepoDir, plan, minimalEnv({}));

  assert.equal(result.fatalError, undefined, JSON.stringify(result));
  assert.equal(result.steps.loadRequirementsFromProvider.ok, true, JSON.stringify(result.errors));
  assert.deepEqual(result.requirementArtifacts, []);
});

// --- TSB-F05-D1-C1: strict snapshotting ProjectProfile through the installed package ---

test("TSB-F05-D1-C1: the installed package's assertValidProjectProfile returns a detached frozen snapshot and rejects extra-key/accessor/Proxy/oversized profiles (zero getter/trap calls)", () => {
  const targetRoot = fs.mkdtempSync(path.join(os.tmpdir(), "id2-target-f05-"));
  try {
    const valid = { id: "external-f05-project", displayName: "External F05 Project", knownProjectConstraints: ["External constraint one.", "External constraint two."] };
    const result = runPlan(externalRepoDir, { projectProfileProof: { valid }, repositoryRoot: targetRoot }, minimalEnv());
    assert.equal(result.fatalError, undefined, JSON.stringify(result));
    assert.equal(result.__exitCode, 0, result.__stderr);
    const proof = result.projectProfileProof;
    assert.ok(proof, JSON.stringify(result));
    assert.equal(proof.detached, true);
    assert.equal(proof.frozen, true);
    assert.equal(proof.equalContent, true);
    assert.equal(proof.mutationIsolated, true);
    assert.deepEqual(proof.rejections, {
      extraKey: "PROJECT_PROFILE_INVALID",
      accessor: "PROJECT_PROFILE_INVALID",
      proxy: "PROJECT_PROFILE_INVALID",
      proxiedConstraints: "PROJECT_PROFILE_INVALID",
      oversized: "PROJECT_PROFILE_INVALID",
    });
    assert.equal(proof.getterCalls, 0);
    assert.equal(proof.trapCalls, 0);
    assert.equal(fs.existsSync(path.join(targetRoot, "reports")), false, "an invalid profile must fail closed before any pipeline output is written");
    assert.equal(proof.internalsNotRootExported, true);
    assert.equal(proof.deepImportBlocked, true);
    assert.equal(result.apiKeys.length, 15);
    assert.ok(result.apiKeys.includes("assertValidProjectProfile"));
  } finally {
    fs.rmSync(targetRoot, { recursive: true, force: true });
  }
});
