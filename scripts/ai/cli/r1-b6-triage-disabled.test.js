"use strict";

/**
 * R1-B6: triage is excluded from the first Controlled Agent R1.
 *
 * The five product CLI entries `triage collect|history|aggregate|analyze|run`
 * are release-disabled by the product-owned release policy
 * (policy.RELEASE_CAPABILITIES.triage). A request to run one exits 5 with
 * CAPABILITY_NOT_ENABLED_IN_RELEASE at step 1 - before the project root or
 * configuration is read, before any stage child is spawned, before any
 * network access and before any artifact is written - also when the target
 * configuration opts in (capabilities.triage: true). Help stays available.
 * The capability inventory (info, config validate) reports the capability
 * unavailable for exactly that reason. Execute keeps its OD-06 refusal.
 */

const { test, after, mock } = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");

const policy = require("./policy");
const { COMMANDS, isReleaseDisabled, isRefusedAtStepOne } = require("./args");
const { cleanupScratch, baseConfig, makeRoot, hermeticEnv, runCli, spawnRecorder, scratch } = require("../../../test/helpers/qa-agent-cli");

after(cleanupScratch);

const TRIAGE_COMMANDS = Object.freeze([
  ["triage", "collect"],
  ["triage", "history"],
  ["triage", "aggregate"],
  ["triage", "analyze"],
  ["triage", "run"],
]);
const REFUSAL = "CAPABILITY_NOT_ENABLED_IN_RELEASE";
const OPT_IN = baseConfig({ capabilities: { triage: true }, providers: { allow: ["mock", "groq", "gemini"] } });
const LOCAL = { QA_AI_INVOCATION_MODE: "local-v1", QA_AI_INVOCATION_ID: "a".repeat(32) };

function treeSnapshot(dir) {
  const out = {};
  (function walk(current) {
    for (const entry of fs.readdirSync(current, { withFileTypes: true })) {
      const full = path.join(current, entry.name);
      if (entry.isDirectory()) {
        out[`${path.relative(dir, full)}/`] = "dir";
        walk(full);
      } else out[path.relative(dir, full)] = fs.readFileSync(full).toString("base64");
    }
  })(dir);
  return out;
}

function assertRefused(r, command, label) {
  assert.equal(r.code, 5, `${label}: ${r.stderr}`);
  assert.equal(r.stdout.split("\n").filter(Boolean).length, 1, `${label}: exactly one JSON object on stdout`);
  assert.equal(r.json.command, command, label);
  assert.equal(r.json.ok, false, label);
  assert.equal(r.json.exitCode, 5, label);
  assert.deepEqual(r.json.artifacts, [], label);
  assert.deepEqual(r.json.errors, [{ code: REFUSAL, message: `"${command}" is not enabled in this release (R1-B6).` }], label);
  assert.equal(r.stderr, `qa-agent: error [${REFUSAL}]: "${command}" is not enabled in this release (R1-B6).\n`, `${label}: one bounded diagnostic line, no stage log`);
}

// Records every fs call whose path argument lies under one of `roots`.
function fsSpy(roots) {
  const hits = [];
  const names = ["realpathSync", "statSync", "lstatSync", "openSync", "readFileSync", "readdirSync", "existsSync", "accessSync", "writeFileSync", "mkdirSync", "rmSync", "renameSync"];
  for (const name of names) {
    const original = fs[name];
    const native = original.native;
    mock.method(fs, name, function spied(target, ...rest) {
      const p = typeof target === "string" ? target : Buffer.isBuffer(target) ? target.toString() : target instanceof URL ? target.pathname : null;
      if (p !== null && roots.some((root) => p === root || p.startsWith(root + path.sep))) hits.push(`${name}(${p})`);
      return original.call(this, target, ...rest);
    });
    if (native) fs[name].native = native;
  }
  return { hits, restore: () => mock.restoreAll() };
}

// --- product-owned release policy ---------------------------------------------------

test("R1-B6 policy: triage is release-disabled with CAPABILITY_NOT_ENABLED_IN_RELEASE, frozen; only the five triage commands carry that capability", () => {
  assert.deepEqual({ ...policy.RELEASE_CAPABILITIES.triage }, { enabled: false, reason: REFUSAL, ownerDecision: "R1-B6" });
  assert.ok(Object.isFrozen(policy.RELEASE_CAPABILITIES.triage));
  assert.ok(Object.isFrozen(policy.RELEASE_CAPABILITIES));
  const disabled = Object.entries(COMMANDS).filter(([, spec]) => isReleaseDisabled(spec)).map(([name]) => name).sort();
  assert.deepEqual(disabled, TRIAGE_COMMANDS.map((c) => c.join(" ")).sort());
  for (const name of disabled) assert.equal(COMMANDS[name].capability, "triage", name);
  // Step-1 refusal set = the five triage commands + reserved execute; every
  // other command (including Stage 4B review record/apply) is not refused here.
  const refusedAtStepOne = Object.entries(COMMANDS).filter(([, spec]) => isRefusedAtStepOne(spec)).map(([name]) => name).sort();
  assert.deepEqual(refusedAtStepOne, [...disabled, "execute"].sort());
});

test("R1-B6 policy: the step-11 capability check refuses triage too, even when requested (defense in depth behind the step-1 gate)", () => {
  assert.deepEqual({ ...policy.capabilityStatus({ capabilities: { triage: true } }, "triage") }, { requested: true, available: false, reason: REFUSAL });
  assert.deepEqual({ ...policy.capabilityStatus({ capabilities: {} }, "triage") }, { requested: false, available: false, reason: REFUSAL });
  assert.throws(() => policy.enforceCapability({ capabilities: { triage: true } }, "triage"), (err) => err.code === REFUSAL && err.exitCode === 5);
});

// --- refusal: no root, no config, no spawn, no network, no write ----------------------

test("R1-B6: every triage command exits 5 with CAPABILITY_NOT_ENABLED_IN_RELEASE when the config opts in and every former precondition holds; nothing is spawned, fetched or written", async () => {
  const root = makeRoot(OPT_IN, { playwrightReport: true });
  const before = treeSnapshot(root);
  const spy = spawnRecorder({ fake: true });
  const fetchCalls = [];
  const originalFetch = globalThis.fetch;
  globalThis.fetch = async (...args) => {
    fetchCalls.push(args);
    throw new Error("network must not be reached");
  };
  try {
    for (const argv of [...TRIAGE_COMMANDS, ["triage", "run", "--history"], ["triage", "run", "--offline"], ["triage", "history", "--offline"]]) {
      const command = argv.slice(0, 2).join(" ");
      for (const env of [hermeticEnv(LOCAL), hermeticEnv({ ...LOCAL, AI_PROVIDER: "groq", AI_API_KEY: "k", AI_MODEL: "m", GITHUB_TOKEN: "t", GITHUB_REPOSITORY: "o/r" })]) {
        const r = await runCli([...argv, "--root", root, "--json"], { env, spawnImpl: spy.impl });
        assertRefused(r, command, `${argv.join(" ")} (${env.AI_PROVIDER || "mock"})`);
      }
    }
  } finally {
    globalThis.fetch = originalFetch;
  }
  assert.equal(spy.calls.length, 0, "no stage child");
  assert.equal(fetchCalls.length, 0, "no network");
  assert.deepEqual(treeSnapshot(root), before, "the target root is byte-identical: no artifact, no report directory");
  assert.equal(fs.existsSync(path.join(root, "reports", "ai")), false);
});

test("R1-B6: the refusal happens before the root and the configuration are touched (fs spy), with a non-vacuous control", async () => {
  const root = makeRoot(OPT_IN, { playwrightReport: true });
  const roots = [root, fs.realpathSync(root)];

  const control = fsSpy(roots);
  try {
    const ok = await runCli(["config", "validate", "--root", root, "--json"]);
    assert.equal(ok.code, 0, ok.stderr);
  } finally {
    control.restore();
  }
  assert.ok(control.hits.length > 0, "control: config validate resolves the root and reads the config through the spied fs calls");

  for (const argv of TRIAGE_COMMANDS) {
    const spy = fsSpy(roots);
    let r;
    try {
      r = await runCli([...argv, "--root", root, "--json"], { env: hermeticEnv(LOCAL) });
    } finally {
      spy.restore();
    }
    assertRefused(r, argv.join(" "), argv.join(" "));
    assert.deepEqual(spy.hits, [], `${argv.join(" ")}: no fs access under the root`);
  }
});

test("R1-B6: step 1 precedes every later step - invalid root, invalid config, provider, offline, framework and invocation-identity faults all still yield exit 5 CAPABILITY_NOT_ENABLED_IN_RELEASE", async () => {
  const valid = makeRoot(OPT_IN, { playwrightReport: true });
  const missingRoot = path.join(scratch(), "does-not-exist");
  const cases = [
    ["root does not exist (was step 2, exit 3)", ["--root", missingRoot], {}],
    ["config missing (was step 3, exit 3)", ["--root", makeRoot(null)], {}],
    ["config malformed (was step 4, exit 3)", ["--root", makeRoot('{"schemaVersion":1,')], {}],
    ["config holds a secret-like key (was step 4, exit 3)", ["--root", makeRoot({ ...OPT_IN, apiKey: "SENTINEL_R1B6" })], {}],
    ["config path escapes the root (was step 3, exit 3)", ["--root", valid, "--config", "../outside.json"], {}],
    ["capability not requested (was step 11, exit 5 CAPABILITY_NOT_REQUESTED)", ["--root", makeRoot(baseConfig())], {}],
    ["offline/provider contradiction (was step 6)", ["--root", valid, "--offline"], { AI_PROVIDER: "groq" }],
    ["unknown provider (was step 7, exit 3)", ["--root", valid], { AI_PROVIDER: "openai" }],
    ["provider not allowed (was step 8)", ["--root", makeRoot(baseConfig({ capabilities: { triage: true } }))], { AI_PROVIDER: "groq" }],
    ["network provider without credentials (was step 10, exit 3)", ["--root", valid], { AI_PROVIDER: "gemini" }],
    ["QA_FRAMEWORK contradiction (was step 4, exit 3)", ["--root", valid], { QA_FRAMEWORK: "cypress" }],
    ["contradictory invocation identity (was step 12)", ["--root", valid], { GITHUB_ACTIONS: "true", QA_AI_INVOCATION_MODE: "local-v1" }],
  ];
  const spy = spawnRecorder({ fake: true });
  for (const argv of TRIAGE_COMMANDS) {
    for (const [label, extra, env] of cases) {
      const r = await runCli([...argv, ...extra, "--json"], { env: hermeticEnv({ ...LOCAL, ...env }), spawnImpl: spy.impl });
      assertRefused(r, argv.join(" "), `${argv.join(" ")}: ${label}`);
      assert.doesNotMatch(r.stdout + r.stderr, /SENTINEL_R1B6/);
    }
  }
  assert.equal(spy.calls.length, 0);
});

test("R1-B6: like a reserved command, a disabled command's remaining argv is never interpreted (unknown, duplicate or invalid options still yield exit 5)", async () => {
  const spy = spawnRecorder({ fake: true });
  for (const argv of TRIAGE_COMMANDS) {
    for (const extra of [["--bogus"], ["--root"], ["--offline", "--offline"], ["--run", "not-a-run-id"], ["--package", "0000"], ["positional", "args"], ["--version"]]) {
      const r = await runCli([...argv, ...extra, "--json"], { spawnImpl: spy.impl });
      assertRefused(r, argv.join(" "), `${argv.join(" ")} ${extra.join(" ")}`);
    }
  }
  assert.equal(spy.calls.length, 0);
  // Options BEFORE the command word are still syntax (step 1, exit 2), exactly as for execute.
  for (const argv of [["--bogus", "triage", "run"], ["--bogus", "execute"]]) {
    assert.equal((await runCli([...argv, "--json"])).code, 2, argv.join(" "));
  }
  // An incomplete or unknown triage subcommand is a usage error, not a disabled command.
  assert.equal((await runCli(["triage", "--json"])).json.errors[0].code, "USAGE_SUBCOMMAND_REQUIRED");
  assert.equal((await runCli(["triage", "bogus", "--json"])).json.errors[0].code, "USAGE_UNKNOWN_COMMAND");
});

test("R1-B6: without --json the refusal is one bounded stderr line and stdout stays empty", async () => {
  for (const argv of TRIAGE_COMMANDS) {
    const r = await runCli(argv);
    assert.equal(r.code, 5);
    assert.equal(r.stdout, "");
    assert.equal(r.stderr, `qa-agent: error [${REFUSAL}]: "${argv.join(" ")}" is not enabled in this release (R1-B6).\n`);
  }
});

// --- help stays available -----------------------------------------------------------

test("R1-B6: --help of every triage command exits 0 and states the fixed refusal; nothing else runs", async () => {
  const spy = spawnRecorder({ fake: true });
  for (const argv of TRIAGE_COMMANDS) {
    const r = await runCli([...argv, "--help"], { spawnImpl: spy.impl });
    assert.equal(r.code, 0, r.stderr);
    assert.equal(r.stderr, "");
    assert.match(r.stdout, new RegExp(`^qa-agent ${argv.join(" ")}\\n\\n  ${COMMANDS[argv.join(" ")].summary.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}\\n`));
    assert.match(r.stdout, /Not enabled in this release \(R1-B6\); always exits 5 with CAPABILITY_NOT_ENABLED_IN_RELEASE\.\n$/);
  }
  assert.equal(spy.calls.length, 0);
});

// --- capability inventory -------------------------------------------------------------

test("R1-B6 inventory: info and config validate report triage unavailable (CAPABILITY_NOT_ENABLED_IN_RELEASE) with and without the opt-in; the opt-in is warned about, never rejected", async () => {
  const optIn = makeRoot(OPT_IN);
  const noOptIn = makeRoot(baseConfig());
  for (const [root, requested] of [[optIn, true], [noOptIn, false]]) {
    const info = await runCli(["info", "--root", root, "--json"]);
    assert.equal(info.code, 0, info.stderr);
    assert.deepEqual(info.json.capabilities.triage, { requested, available: false, reason: REFUSAL });
    assert.match(info.stdout, /"triage":\{"requested":(true|false),"available":false,"reason":"CAPABILITY_NOT_ENABLED_IN_RELEASE"\}/);
    const validate = await runCli(["config", "validate", "--root", root, "--json"]);
    assert.equal(validate.code, 0, validate.stderr);
    assert.equal(validate.json.ok, true);
    assert.deepEqual(validate.json.capabilities.triage, { requested, available: false, reason: REFUSAL });
    assert.equal(validate.json.warnings.some((w) => w.code === REFUSAL && /"triage"/.test(w.message)), requested, "only a requested-but-disabled capability is warned about");
  }
  const human = await runCli(["info", "--root", optIn]);
  assert.match(human.stdout, /capability triage: unavailable \(CAPABILITY_NOT_ENABLED_IN_RELEASE\)/);
});

// --- unchanged neighbours ---------------------------------------------------------------

test("R1-B6: execute keeps its exact OD-06 refusal; supported commands are not affected", async () => {
  const r = await runCli(["execute", "--json"]);
  assert.equal(r.code, 5);
  assert.deepEqual(r.json.errors, [{ code: REFUSAL, message: '"execute" is reserved and not enabled in this release (pending OD-06).' }]);
  const help = await runCli(["execute", "--help"]);
  assert.equal(help.stdout, "qa-agent execute\n\n  Reserved (controlled execution).\n  Not enabled in this release (pending OD-06); always exits 5 with CAPABILITY_NOT_ENABLED_IN_RELEASE.\n");
  const root = makeRoot(OPT_IN);
  for (const argv of [["requirements", "check", "--offline"], ["design", "--offline"], ["info"], ["config", "validate"]]) {
    const r = await runCli([...argv, "--root", root, "--json"]);
    assert.ok(r.json, `${argv.join(" ")}: one JSON object`);
    assert.equal(r.json.errors.some((e) => e.code === REFUSAL), false, `${argv.join(" ")} is not refused by R1-B6: ${JSON.stringify(r.json.errors)}`);
  }
});
