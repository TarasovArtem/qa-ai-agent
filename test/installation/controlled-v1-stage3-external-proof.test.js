"use strict";

/**
 * Controlled-v1 Stage 3 external tarball proof (OD-02; docs/package-surface-v4.md):
 *
 *   real `npm pack` -> temp external repository OUTSIDE the checkout ->
 *   real `npm install <tarball>` -> the INSTALLED `qa-agent` runs
 *   design -> plan -> generate -> review show against that repository.
 *
 * The installed package is used unmodified. The only test addition is a
 * harness preloaded into the CLI parent (`node --require <harness>`) that,
 * for the generative child only, adds `--require <provider double>` - both
 * files live in a scratch directory outside the package and outside the
 * target repository. Every product module (CLI, runner, generators,
 * validators) is loaded from node_modules/qa-ai-agent, which the child's
 * own module list proves.
 *
 * Also proves: exact installed inventory; Stage 3 private files present and
 * excluded files absent; closure over the installed files; deep imports
 * denied; zero runtime dependencies; refusals through the real npx bin
 * shim; no checkout reference; installed package not mutated; and a
 * deliberately broken copy (one required private runtime file removed)
 * fails both the static closure proof and at runtime.
 */

const { test, before, after } = require("node:test");
const assert = require("node:assert/strict");
const crypto = require("node:crypto");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { execSync, spawnSync } = require("node:child_process");

const inv = require("../helpers/package-inventory");
const fx = require("../helpers/stage3-fixtures");

const REPO_ROOT = path.resolve(__dirname, "..", "..");
const DOUBLE_SOURCE = path.join(REPO_ROOT, "test", "helpers", "generative-provider-double.js");

const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "qa-agent-stage3-external-"));
const external = path.join(scratch, "target-repo");
const harnessDir = path.join(scratch, "harness");
let installed;
let installedPkg;
let installedHashBefore;
let targetSourceBefore;
let runId;

function minimalEnv(extra = {}) {
  const env = {};
  for (const key of ["PATH", "Path", "SYSTEMROOT", "SystemRoot", "ComSpec", "TEMP", "TMP", "HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"]) {
    if (typeof process.env[key] === "string") env[key] = process.env[key];
  }
  env.npm_config_offline = "true";
  env.npm_config_engine_strict = "false";
  env.npm_config_update_notifier = "false";
  env.npm_config_fund = "false";
  env.npm_config_audit = "false";
  return { ...env, ...extra };
}

function parseJson(stdout) {
  const lines = stdout.split(/\r?\n/).filter(Boolean);
  return lines.length === 1 ? JSON.parse(lines[0]) : null;
}

// Through the real npm bin shim (npx is npx.cmd on Windows -> shell; every
// interpolated value is a test constant).
function npx(args, env = minimalEnv()) {
  const r = spawnSync(`npx --no -- qa-agent ${args}`, { cwd: external, env, encoding: "utf8", shell: true, timeout: 120000 });
  return { code: r.status, stdout: r.stdout, stderr: r.stderr, json: args.includes("--json") ? parseJson(r.stdout) : null };
}

// The installed bin target, optionally with the test harness preloaded.
function installedCli(args, { env = minimalEnv(), responses } = {}) {
  const pre = [];
  let extra = {};
  if (responses) {
    const scriptFile = path.join(harnessDir, `script-${crypto.randomBytes(4).toString("hex")}.json`);
    const loadedLog = `${scriptFile}.loaded.json`;
    const spawnLog = `${scriptFile}.spawn.json`;
    fs.writeFileSync(scriptFile, JSON.stringify({ responses, loadedLog }));
    pre.push("--require", path.join(harnessDir, "spawn-harness.js"));
    extra = { QA_AGENT_TEST_PROVIDER_SCRIPT: scriptFile, QA_AGENT_TEST_SPAWN_LOG: spawnLog };
    const r = spawnSync(process.execPath, [...pre, path.join(installed, installedPkg.bin["qa-agent"]), ...args], { cwd: external, env: { ...env, ...extra }, encoding: "utf8", shell: false, timeout: 120000 });
    const read = (f) => (fs.existsSync(f) ? JSON.parse(fs.readFileSync(f, "utf8")) : null);
    return { code: r.status, stdout: r.stdout, stderr: r.stderr, json: parseJson(r.stdout), loaded: read(loadedLog), spawned: read(spawnLog) };
  }
  const r = spawnSync(process.execPath, [path.join(installed, installedPkg.bin["qa-agent"]), ...args], { cwd: external, env, encoding: "utf8", shell: false, timeout: 120000 });
  return { code: r.status, stdout: r.stdout, stderr: r.stderr, json: parseJson(r.stdout) };
}

function hashTree(dir, { exclude = [] } = {}) {
  const out = {};
  (function walk(current) {
    for (const entry of fs.readdirSync(current, { withFileTypes: true })) {
      const full = path.join(current, entry.name);
      const rel = path.relative(dir, full).split(path.sep).join("/");
      if (exclude.some((p) => rel === p || rel.startsWith(`${p}/`))) continue;
      if (entry.isDirectory()) walk(full);
      else out[rel] = crypto.createHash("sha256").update(fs.readFileSync(full)).digest("hex");
    }
  })(dir);
  return out;
}

const HARNESS = (doublePath) => `"use strict";
// TEST-ONLY: adds the provider double to the generative child; records the
// production-built child argv/env keys before doing so.
const cp = require("child_process");
const fs = require("fs");
const original = cp.spawn;
cp.spawn = function spawn(command, args, options) {
  if (Array.isArray(args) && typeof args[0] === "string" && args[0].endsWith("generative-runner.js")) {
    fs.writeFileSync(process.env.QA_AGENT_TEST_SPAWN_LOG, JSON.stringify({ command, args, envKeys: Object.keys(options.env).sort(), shell: options.shell }));
    return original.call(this, command, ["--require", ${JSON.stringify(doublePath)}, ...args], { ...options, env: { ...options.env, QA_AGENT_TEST_PROVIDER_SCRIPT: process.env.QA_AGENT_TEST_PROVIDER_SCRIPT } });
  }
  return original.apply(this, arguments);
};
`;

before(() => {
  const packDir = path.join(scratch, "pack");
  fs.mkdirSync(packDir);
  const packed = JSON.parse(execSync(`npm pack --json --pack-destination "${packDir}"`, { cwd: REPO_ROOT, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }))[0];
  fs.mkdirSync(external);
  fs.writeFileSync(path.join(external, "package.json"), JSON.stringify({ name: "stage3-external-target", version: "1.0.0", private: true, scripts: { "test:e2e": "cypress run" } }, null, 2));
  execSync(`npm install --no-audit --no-fund --save-dev "${path.join(packDir, packed.filename)}"`, { cwd: external, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"], env: { ...process.env, npm_config_engine_strict: "false" } });
  installed = path.join(external, "node_modules", "qa-ai-agent");
  installedPkg = JSON.parse(fs.readFileSync(path.join(installed, "package.json"), "utf8"));

  fs.writeFileSync(path.join(external, "qa-agent.config.json"), JSON.stringify(fx.stage3Config(), null, 2));
  fs.mkdirSync(path.join(external, "qa"));
  fs.writeFileSync(path.join(external, "qa", "requirements.json"), JSON.stringify(fx.REQUIREMENTS, null, 2));
  fs.writeFileSync(path.join(external, "cypress.config.js"), "module.exports = { e2e: {} };\n");
  fs.mkdirSync(path.join(external, "cypress", "e2e"), { recursive: true });
  // #23F CREATE requires an existing parent; the proposal never creates it.
  fs.mkdirSync(path.dirname(path.join(external, fx.GENERATED_SPEC)), { recursive: true });
  fs.writeFileSync(path.join(external, fx.EXISTING_SPEC), "describe('existing', () => {});\n");

  fs.mkdirSync(harnessDir);
  const doublePath = path.join(harnessDir, "generative-provider-double.js");
  fs.copyFileSync(DOUBLE_SOURCE, doublePath);
  fs.writeFileSync(path.join(harnessDir, "spawn-harness.js"), HARNESS(doublePath));

  installedHashBefore = hashTree(installed);
  targetSourceBefore = hashTree(external, { exclude: ["node_modules", "reports"] });
});

after(() => {
  fs.rmSync(scratch, { recursive: true, force: true });
});

test("Stage 3 external: the installed package is a real copy outside the checkout with exactly the 89-file inventory", () => {
  const rel = path.relative(REPO_ROOT, fs.realpathSync(external));
  assert.ok(rel.startsWith("..") || path.isAbsolute(rel), "external repository must be outside the checkout");
  assert.equal(fs.lstatSync(installed).isSymbolicLink(), false);
  assert.deepEqual(inv.listFiles(installed), [...inv.EXPECTED_INVENTORY]);
  for (const f of inv.STAGE3_PRIVATE_RUNTIME) assert.ok(fs.existsSync(path.join(installed, f)), `${f} installed`);
  for (const f of inv.EXCLUDED_PRIVATE) assert.equal(fs.existsSync(path.join(installed, f)), false, `${f} must not be installed`);
  assert.deepEqual(installedPkg.exports, inv.EXPECTED_EXPORTS);
  assert.deepEqual(installedPkg.bin, inv.EXPECTED_BIN);
});

test("Stage 3/4A external: installed exports/bin reach every shipped implementation without exceptions", () => {
  const available = new Set(inv.listFiles(installed));
  const c = inv.staticClosure({ baseDir: installed, available, entries: inv.supportedEntrypoints(installedPkg) });
  assert.deepEqual(c.missing, []);
  assert.deepEqual(c.problems, []);
  assert.deepEqual([...c.reached].filter((f) => inv.PRIVATE_TREES.some((t) => f.startsWith(t))).sort(), [...inv.STAGE3_PRIVATE_RUNTIME, ...inv.STAGE4_PRIVATE_RUNTIME.filter(f => inv.PRIVATE_TREES.some(t => f.startsWith(t)))].sort());
  assert.deepEqual([...available].filter(f => f.endsWith(".js") && !c.reached.has(f)), []);
});

test("Stage 4B external: activated private runtime files ship but remain unexported", () => {
  for (const f of inv.STAGE4_PRIVATE_RUNTIME) assert.ok(fs.existsSync(path.join(installed, f)), `${f} installed`);
  const available = new Set(inv.listFiles(installed));
  for (const entry of ["scripts/ai/cli/review-record.js", "scripts/ai/cli/apply.js"]) {
    const c = inv.staticClosure({ baseDir: installed, available, entries: [entry] });
    assert.deepEqual(c.missing, [], entry); assert.deepEqual(c.problems, [], entry);
    assert.equal(c.reached.has("scripts/ai/test-automation/change-set-application.js"), entry.endsWith("apply.js"), entry);
  }
  const probe = path.join(external, "probe-stage4a-private.js");
  fs.writeFileSync(probe, `const out={}; for(const f of ${JSON.stringify(inv.STAGE4_PRIVATE_RUNTIME)}) { try { require("qa-ai-agent/"+f); out[f]="loaded"; } catch(e) { out[f]=e.code; } } process.stdout.write(JSON.stringify(out));`);
  const r = spawnSync(process.execPath, [probe], { cwd: external, env: minimalEnv(), encoding: "utf8", shell: false });
  assert.equal(r.status, 0, r.stderr);
  for (const code of Object.values(JSON.parse(r.stdout))) assert.equal(code, "ERR_PACKAGE_PATH_NOT_EXPORTED");
  fs.rmSync(probe, { force: true });
});

test("Stage 3 external: no runtime dependency is installed with the package", () => {
  assert.equal(installedPkg.dependencies, undefined);
  const entries = fs.readdirSync(path.join(external, "node_modules")).filter((e) => !e.startsWith("."));
  assert.deepEqual(entries, ["qa-ai-agent"]);
  const lock = JSON.parse(fs.readFileSync(path.join(external, "package-lock.json"), "utf8"));
  assert.deepEqual(Object.keys(lock.packages).filter((k) => k !== "").sort(), ["node_modules/qa-ai-agent"]);
});

test("Stage 3/4B external: the real bin shim requires config opt-in and leaves execute release-disabled", () => {
  const help = npx("--help");
  assert.equal(help.code, 0, help.stderr);
  for (const cmd of ["design", "plan", "generate", "review show"]) assert.ok(help.stdout.includes(cmd), cmd);
  const mock = npx("design --json");
  assert.equal(mock.code, 5, mock.stderr);
  assert.equal(mock.json.errors[0].code, "CAPABILITY_REQUIRES_GENERATIVE_PROVIDER");
  const offline = npx("design --offline --json");
  assert.equal(offline.code, 5);
  assert.equal(offline.json.errors[0].code, "CAPABILITY_REQUIRES_GENERATIVE_PROVIDER");
  const execute = npx("execute --json");
  assert.equal(execute.code, 5);
  assert.equal(execute.json.errors[0].code, "CAPABILITY_NOT_ENABLED_IN_RELEASE");
  for (const [cmd, extra] of [["review record", "--offline"], ["apply", "--offline"], ["review record", "--root ."], ["apply", "--root ."]]) {
    const r = npx(`${cmd} --run 20261012T120000Z-0123456789abcdef --package 0001 ${extra}`, minimalEnv({ QA_AGENT_ENABLE_STAGE4: "true" }));
    assert.equal(r.code, 5, `${cmd} ${extra}`);
    assert.match(r.stderr, /CAPABILITY_NOT_REQUESTED/);
  }
  const info = npx("info --json");
  assert.equal(info.code, 0);
  assert.equal(info.json.capabilities.reviewRecord.reason, "CAPABILITY_NOT_REQUESTED");
  assert.equal(info.json.capabilities.apply.reason, "CAPABILITY_NOT_REQUESTED");
  assert.equal(fs.existsSync(path.join(external, "reports")), false, "no refusal wrote anything");
});

test("Stage 4B external: real installed commands reach Stage 4A gates with explicit opt-in, including CI/offline", () => {
  const configPath = path.join(external, "qa-agent.config.json");
  const original = fs.readFileSync(configPath);
  try {
    for (const [cmd, key, ciCode] of [["review record", "reviewRecord", "APPROVAL_CI_FORBIDDEN"], ["apply", "apply", "APPLY_CI_FORBIDDEN"]]) {
      for (const requested of [false, true]) {
        const config = JSON.parse(original);
        config.capabilities[key] = requested;
        fs.writeFileSync(configPath, JSON.stringify(config));
        for (const flag of ["", "--offline"]) {
          const r = npx(`${cmd} --run 20261012T120000Z-0123456789abcdef --package 0001 ${flag}`);
          assert.equal(r.code, 5, r.stderr);
          assert.ok(r.stderr.includes(requested ? "INTERACTIVE_TERMINAL_REQUIRED" : "CAPABILITY_NOT_REQUESTED"), r.stderr);
        }
        if (requested) for (const extra of [{ CI: "true" }, { GITHUB_ACTIONS: "true" }]) {
          const r = npx(`${cmd} --run 20261012T120000Z-0123456789abcdef --package 0001 --offline`, minimalEnv(extra));
          assert.equal(r.code, 5, r.stderr);
          assert.ok(r.stderr.includes(ciCode), r.stderr);
        }
      }
    }
    assert.equal(fs.existsSync(path.join(external, "reports")), false, "refused before run access/write");
    assert.deepEqual(hashTree(installed), installedHashBefore, "installed product stays unmodified");
  } finally { fs.writeFileSync(configPath, original); }
});

test("Stage 3 external: design -> plan -> generate -> review show succeed from the installed package and load only packaged private files", () => {
  const env = minimalEnv({ AI_PROVIDER: "groq", AI_MODEL: "stage3-model", AI_API_KEY: fx.SECRET });
  const design = installedCli(["design", "--json"], { env, responses: fx.RESPONSES.design() });
  assert.equal(design.code, 0, design.stderr);
  runId = design.json.runId;
  const plan = installedCli(["plan", "--run", runId, "--json"], { env, responses: fx.RESPONSES.plan() });
  assert.equal(plan.code, 0, plan.stderr);
  const generate = installedCli(["generate", "--run", runId, "--json"], { env, responses: fx.RESPONSES.generate() });
  assert.equal(generate.code, 0, generate.stderr);
  const show = installedCli(["review", "show", "--run", runId, "--json"]);
  assert.equal(show.code, 0, show.stderr);
  assert.equal(show.json.authority, "NON_AUTHORITATIVE_PRESENTATION");
  assert.equal(show.json.reviewPackages.length, 1);

  for (const r of [design, plan, generate]) {
    assert.equal(r.json.runId, runId);
    // The production-built child: process.execPath + installed runner, closed env.
    assert.equal(r.spawned.command, process.execPath);
    assert.equal(r.spawned.shell, false);
    assert.ok(fs.realpathSync(r.spawned.args[0]).startsWith(fs.realpathSync(installed)), "the runner is the installed one");
    for (const key of r.spawned.envKeys) assert.match(key, /^(AI_API_KEY|AI_MODEL|AI_PROVIDER|PATH|Path|SYSTEMROOT|SystemRoot|TEMP|TMP|HOME|USERPROFILE|APPDATA|LOCALAPPDATA|WINDIR|CI)$/, key);
    // Every product module the child loaded came from the installed package.
    const product = r.loaded.filter((p) => /qa-ai-agent|scripts[\\/]ai[\\/]/.test(p));
    assert.ok(product.length > 0);
    for (const p of product) assert.ok(fs.realpathSync(p).startsWith(fs.realpathSync(installed)), `${p} must load from the installed package`);
  }
  const rel = (p) => path.relative(installed, p).split(path.sep).join("/");
  const designLoaded = design.loaded.map(rel);
  for (const f of ["scripts/ai/generative-test-design/requirement-model-generator.js", "scripts/ai/generative-test-design/automation-candidate-generator.js", "scripts/ai/generation/cross-model-validation.js"]) {
    assert.ok(designLoaded.includes(f), `design child loaded ${f}`);
  }
  assert.ok(plan.loaded.map(rel).includes("scripts/ai/test-automation/automation-plan-generator.js"));
  assert.ok(generate.loaded.map(rel).includes("scripts/ai/test-automation/generate-change-set.js"));
  for (const r of [design, plan, generate]) for (const f of inv.EXCLUDED_PRIVATE) assert.equal(r.loaded.map(rel).includes(f), false, f);
});

test("Stage 3 external: target source is byte-identical, the proposal is never written, and nothing references the checkout", () => {
  assert.ok(runId, "the success-path test ran first");
  assert.deepEqual(hashTree(external, { exclude: ["node_modules", "reports"] }), targetSourceBefore);
  assert.equal(fs.existsSync(path.join(external, fx.GENERATED_SPEC)), false);
  const checkout = [REPO_ROOT, REPO_ROOT.split(path.sep).join("/"), JSON.stringify(REPO_ROOT).slice(1, -1)];
  const runRoot = path.join(external, "reports", "qa-agent", "runs", runId);
  for (const file of inv.listFiles(runRoot)) {
    const text = fs.readFileSync(path.join(runRoot, file), "utf8");
    for (const needle of checkout) assert.equal(text.includes(needle), false, `${file} references the checkout`);
    assert.equal(text.includes(fx.SECRET), false, `${file} contains the API key`);
  }
  const show = installedCli(["review", "show", "--run", runId]);
  for (const needle of checkout) assert.equal((show.stdout + show.stderr).includes(needle), false);
  assert.deepEqual(hashTree(installed), installedHashBefore, "installed package content unchanged");
});

test("Stage 3 external: Stage 3 and CLI modules are denied through the package specifier; the public API is intact", () => {
  const probe = path.join(external, "probe-stage3.js");
  const specs = [...inv.STAGE3_PRIVATE_RUNTIME, ...inv.STAGE3_CLI_FILES, ...inv.EXCLUDED_PRIVATE].map((f) => `qa-ai-agent/${f}`);
  fs.writeFileSync(
    probe,
    `const out = { root: Object.keys(require("qa-ai-agent")).sort(), subpaths: {}, deep: {} };
     for (const s of ["qa-ai-agent/providers/jira", "qa-ai-agent/providers/azure-devops", "qa-ai-agent/destinations/azure-devops", "qa-ai-agent/package.json"]) {
       try { out.subpaths[s] = Object.keys(require(s)).length > 0; } catch (e) { out.subpaths[s] = e.code; }
     }
     for (const s of ${JSON.stringify(specs)}) { try { require(s); out.deep[s] = "loaded"; } catch (e) { out.deep[s] = e.code; } }
     process.stdout.write(JSON.stringify(out));`
  );
  const r = spawnSync(process.execPath, [probe], { cwd: external, env: minimalEnv(), encoding: "utf8", shell: false });
  assert.equal(r.status, 0, r.stderr);
  const out = JSON.parse(r.stdout);
  assert.equal(out.root.length, 15, "R1-B6: 15 root names, no triage namespace");
  for (const name of ["aggregateBrowserContext", "analyzeFailure", "collectContext", "collectHistory"]) assert.equal(out.root.includes(name), false, name);
  for (const [s, ok] of Object.entries(out.subpaths)) assert.equal(ok, true, s);
  for (const [s, code] of Object.entries(out.deep)) assert.equal(code, "ERR_PACKAGE_PATH_NOT_EXPORTED", s);
});

test("Stage 3 external negative: removing a required private runtime file fails the closure proof and the installed CLI", () => {
  for (const removed of ["scripts/ai/generation/limits.js", "scripts/ai/test-automation/generate-change-set-prompt.js"]) {
    const broken = path.join(scratch, `broken-${path.basename(removed, ".js")}`);
    fs.cpSync(installed, broken, { recursive: true });
    fs.rmSync(path.join(broken, ...removed.split("/")));
    const available = new Set(inv.listFiles(broken));
    const c = inv.staticClosure({ baseDir: broken, available, entries: inv.supportedEntrypoints(installedPkg) });
    assert.ok(c.missing.some((m) => m.includes(path.posix.basename(removed, ".js"))), `${removed}: ${JSON.stringify(c.missing)}`);
  }
  const brokenBin = path.join(scratch, "broken-limits", installedPkg.bin["qa-agent"]);
  const r = spawnSync(process.execPath, [brokenBin, "--version"], { cwd: external, env: minimalEnv(), encoding: "utf8", shell: false });
  assert.notEqual(r.status, 0, "a package missing a required Stage 3 runtime file cannot run");
});

test("Stage 4B installed CLI: offline review/apply use real principal, storage, #23F and single-use outcome", () => {
  // Synthetic target and scripted terminal only. No product module, identity,
  // storage, approval validator or application routine is replaced. Linux CI
  // exercises the complete supported path; Windows must keep refusing it.
  const configPath = path.join(external, "qa-agent.config.json"), original = fs.readFileSync(configPath);
  const terminal = path.join(harnessDir, "stage4-terminal.js");
  fs.writeFileSync(terminal, `"use strict";
    const {PassThrough}=require('node:stream'); const input=new PassThrough(); input.isTTY=true;
    Object.defineProperty(process,'stdin',{value:input});
    process.stdout.isTTY=true; process.stdout.columns=100; process.stdout.rows=24; process.stderr.isTTY=true;
    const write=process.stdout.write.bind(process.stdout); let output='';
    process.stdout.write=function(chunk,...rest) {
      const text=String(chunk); output+=text; const result=write(chunk,...rest); let answer;
      if(text.startsWith('@Q2:P ')||text.startsWith('@Q2:E ')||text.startsWith('@Q2:M ')) answer='';
      else if(text.startsWith('@Q2:I ')) answer='APPROVE '+/type:  APPROVE ([0-9A-Z]{8})/.exec(output)[1];
      else if(text.startsWith('@Q2:S To apply')) answer='APPLY '+/APPLY ([0-9A-Z]{8})/.exec(text)[1];
      if(answer!==undefined) setImmediate(()=>input.write(answer+'\\n')); return result;
    };`);
  const invoke = command => spawnSync(process.execPath, ["--require", terminal, path.join(installed, installedPkg.bin["qa-agent"]), ...command,
    "--run", runId, "--package", "0001", "--offline"], { cwd: external, env: minimalEnv(), encoding: "utf8", timeout: 30000 });
  try {
    const config = JSON.parse(original); config.capabilities.reviewRecord = true; config.capabilities.apply = true;
    fs.writeFileSync(configPath, JSON.stringify(config));
    const review = invoke(["review", "record"]);
    if (process.platform !== "linux") {
      assert.equal(review.status, 5, review.stderr);
      assert.match(review.stderr, /REVIEWER_IDENTITY_UNAVAILABLE/);
      assert.equal(fs.existsSync(path.join(external, fx.GENERATED_SPEC)), false);
      return;
    }
    assert.equal(review.status, 0, review.stderr);
    assert.match(review.stdout, /decision recorded: APPROVE/);
    const apply = invoke(["apply"]);
    assert.equal(apply.status, 0, apply.stderr);
    assert.match(apply.stdout, /apply completed: APPLIED/);
    assert.equal(fs.readFileSync(path.join(external, fx.GENERATED_SPEC), "utf8"), fx.GENERATED_CONTENT);
    const replay = invoke(["apply"]);
    assert.equal(replay.status, 5, replay.stderr);
    assert.match(replay.stderr, /PACKAGE_ALREADY_APPLIED/);
    const runRoot = path.join(external, "reports", "qa-agent", "runs", runId);
    const manifest = JSON.parse(fs.readFileSync(path.join(runRoot, "manifest.json")));
    assert.equal(manifest.schemaVersion, 2);
    assert.equal(manifest.reviews.length, 1);
    const record = JSON.parse(fs.readFileSync(path.join(runRoot, manifest.reviews[0].recordPath)));
    assert.equal(record.reviewer.method, "os-local-account-v1");
    assert.equal(record.reviewer.uid, os.userInfo().uid);
    const applyFiles = fs.readdirSync(path.join(runRoot, "apply"));
    for (const prefix of ["attempt-", "applied-", "outcome-"]) assert.equal(applyFiles.filter(f => f.startsWith(prefix)).length, 1);
    const outcome = JSON.parse(fs.readFileSync(path.join(runRoot, "apply", applyFiles.find(f => f.startsWith("outcome-")))));
    assert.equal(outcome.result, "APPLIED");
    assert.deepEqual(hashTree(installed), installedHashBefore);
  } finally { fs.writeFileSync(configPath, original); }
});
