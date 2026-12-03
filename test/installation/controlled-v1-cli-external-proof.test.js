"use strict";

/**
 * Controlled-v1 Stage 1-2 external installation proof (mission §25),
 * extending the ID-2 external-repository proof to the `qa-agent` binary:
 *
 *   real `npm pack` -> temp external repository OUTSIDE the checkout ->
 *   real `npm install <tarball>` -> `npx qa-agent ...` from that repository
 *   (cwd = external root, so the default root is exercised; no --root).
 *
 * Proves: --version, --help, config validate, info, requirements check
 * (allowed Stage 1 command), the R1-B6 refusal of all five triage commands
 * (exit 5 even though the target config opts in; no triage artifact),
 * reserved refusal, root/subpath API intact (without the four removed triage
 * namespaces), deep package imports of CLI modules rejected, no dependence on
 * the source checkout or repository-relative developer paths, installed
 * package not mutated.
 *
 * Offline and deterministic: the tarball is local, the provider is mock,
 * the History stage is not used, no credentials exist. The npx process runs
 * with a minimal environment; npm's own npm_* variables reach the CLI but
 * (by design) never its stage children.
 */

const { test, before, after } = require("node:test");
const assert = require("node:assert/strict");
const crypto = require("node:crypto");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { execSync, spawnSync } = require("node:child_process");

const REPO_ROOT = path.resolve(__dirname, "..", "..");
const pkg = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "package.json"), "utf8"));
const FIXTURE = path.join(REPO_ROOT, "scripts", "ai", "__fixtures__", "playwright-real-report.json");

const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "qa-agent-external-"));
const external = path.join(scratch, "target-repo");
let installed;
let installedHashBefore;

function minimalEnv() {
  const env = {};
  for (const key of ["PATH", "Path", "SYSTEMROOT", "SystemRoot", "ComSpec", "TEMP", "TMP", "HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"]) {
    if (typeof process.env[key] === "string") env[key] = process.env[key];
  }
  env.npm_config_offline = "true";
  env.npm_config_update_notifier = "false";
  env.npm_config_fund = "false";
  env.npm_config_audit = "false";
  return env;
}

// npx is npx.cmd on Windows, so a shell is required; every interpolated value
// is a test-controlled constant or temp path, quoted.
function npx(args) {
  // `--` stops npx from treating --version/--help as its own options.
  const r = spawnSync(`npx --no -- qa-agent ${args}`, { cwd: external, env: minimalEnv(), encoding: "utf8", shell: true, timeout: 120000 });
  let json = null;
  if (args.includes("--json")) {
    const lines = r.stdout.split(/\r?\n/).filter(Boolean);
    if (lines.length === 1) json = JSON.parse(lines[0]);
  }
  return { code: r.status, stdout: r.stdout, stderr: r.stderr, json };
}

function hashTree(dir) {
  const out = {};
  (function walk(current) {
    for (const entry of fs.readdirSync(current, { withFileTypes: true })) {
      const full = path.join(current, entry.name);
      if (entry.isDirectory()) walk(full);
      else out[path.relative(dir, full).split(path.sep).join("/")] = crypto.createHash("sha256").update(fs.readFileSync(full)).digest("hex");
    }
  })(dir);
  return out;
}

before(() => {
  const packDir = path.join(scratch, "pack");
  fs.mkdirSync(packDir);
  const packed = JSON.parse(execSync(`npm pack --json --pack-destination "${packDir}"`, { cwd: REPO_ROOT, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }))[0];
  fs.mkdirSync(external);
  fs.writeFileSync(path.join(external, "package.json"), JSON.stringify({ name: "external-target", version: "1.0.0", private: true }));
  execSync(`npm install --no-audit --no-fund --save-dev "${path.join(packDir, packed.filename)}"`, { cwd: external, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
  installed = path.join(external, "node_modules", "qa-ai-agent");

  fs.writeFileSync(
    path.join(external, "qa-agent.config.json"),
    JSON.stringify(
      {
        schemaVersion: 1,
        projectProfile: { id: "external-web", displayName: "External web target", knownProjectConstraints: ["Installed from a packed tarball."] },
        framework: "playwright",
        requirements: { source: "file", path: "qa/requirements.json" },
        capabilities: { triage: true },
        providers: { allow: ["mock"] },
        output: { dir: "reports/qa-agent" },
      },
      null,
      2
    )
  );
  fs.mkdirSync(path.join(external, "qa"));
  fs.writeFileSync(
    path.join(external, "qa", "requirements.json"),
    JSON.stringify({
      schemaVersion: 1,
      requirements: [{ id: "EXT-1", type: "requirement", title: "Search", content: "When a query is submitted, matching results are listed.", acceptanceCriteria: [{ id: "AC-1", text: "Given a known query, at least one result is listed." }] }],
    })
  );
  fs.mkdirSync(path.join(external, "reports", "playwright"), { recursive: true });
  fs.copyFileSync(FIXTURE, path.join(external, "reports", "playwright", "report.json"));
  installedHashBefore = hashTree(installed);
});

after(() => {
  fs.rmSync(scratch, { recursive: true, force: true });
});

test("external CLI: the target repository is outside the checkout and the package is a real installed copy (no link to the source)", () => {
  const rel = path.relative(REPO_ROOT, fs.realpathSync(external));
  assert.ok(rel.startsWith("..") || path.isAbsolute(rel), "external repository must be outside the checkout");
  assert.equal(fs.lstatSync(installed).isSymbolicLink(), false);
  assert.ok(fs.existsSync(path.join(installed, "scripts", "ai", "cli", "qa-agent.js")));
  assert.ok(fs.readdirSync(path.join(external, "node_modules", ".bin")).some((f) => f.startsWith("qa-agent")), "npm created the bin shim");
});

test("external CLI: npx qa-agent --version prints the packed version", () => {
  const r = npx("--version");
  assert.equal(r.code, 0, r.stderr);
  assert.equal(r.stdout.trim(), pkg.version);
});

test("external CLI: npx qa-agent --help succeeds and lists triage only as disabled in this release", () => {
  const r = npx("--help");
  assert.equal(r.code, 0, r.stderr);
  const [commands, rest] = r.stdout.split("Disabled in this release (exit 5):");
  assert.ok(rest, "the help has a disabled-in-this-release section");
  assert.doesNotMatch(commands, /triage/, "no triage command is listed as supported");
  for (const stage of ["collect", "history", "aggregate", "analyze", "run"]) assert.match(rest, new RegExp(`triage ${stage} .*\\[R1-B6\\]`));
});

test("external CLI: config validate succeeds against the target-owned config (default root = cwd)", () => {
  const r = npx("config validate --json");
  assert.equal(r.code, 0, r.stderr);
  assert.equal(r.json.config.status, "VALID");
});

test("external CLI: info --json reports the installed product and capability status", () => {
  const r = npx("info --json");
  assert.equal(r.code, 0, r.stderr);
  assert.deepEqual(r.json.product, { name: pkg.name, version: pkg.version });
  assert.deepEqual(r.json.capabilities.triage, { requested: true, available: false, reason: "CAPABILITY_NOT_ENABLED_IN_RELEASE" });
  assert.equal(r.json.provider.effective, "mock");
});

test("external CLI: requirements check --offline writes the deterministic report inside the target repository", () => {
  const r = npx("requirements check --offline --json");
  assert.equal(r.code, 0, r.stderr);
  assert.deepEqual(r.json.artifacts, ["reports/qa-agent/requirements/requirements-check.json"]);
  const report = JSON.parse(fs.readFileSync(path.join(external, "reports", "qa-agent", "requirements", "requirements-check.json"), "utf8"));
  assert.equal(report.summary.ready, 1);
  assert.equal(report.testDesigns.length, 1);
});

// R1-B6: the target config requests capabilities.triage, the Playwright
// report triage would read is present, and the mock provider is allowed -
// every precondition of the former supported route holds. All five triage
// commands are still refused at step 1 and nothing is written.
test("external CLI (R1-B6): all five triage commands are refused with exit 5 from the installed package despite the config opt-in; no triage artifact is written", () => {
  for (const args of ["triage collect", "triage history", "triage aggregate", "triage analyze", "triage run --offline", "triage run --history"]) {
    const r = npx(`${args} --json`);
    assert.equal(r.code, 5, `${args}: ${r.stderr}`);
    assert.equal(r.json.ok, false, args);
    assert.deepEqual(r.json.artifacts, [], args);
    assert.deepEqual(r.json.errors.map((e) => e.code), ["CAPABILITY_NOT_ENABLED_IN_RELEASE"], args);
    assert.match(r.stderr, /\[CAPABILITY_NOT_ENABLED_IN_RELEASE\]/, args);
    assert.doesNotMatch(r.stderr, /\[ai:/, `${args}: no triage stage ran`);
  }
  assert.equal(fs.existsSync(path.join(external, "reports", "ai")), false, "no triage report directory");
  const help = npx("triage run --help");
  assert.equal(help.code, 0, help.stderr);
  assert.match(help.stdout, /Not enabled in this release \(R1-B6\); always exits 5 with CAPABILITY_NOT_ENABLED_IN_RELEASE/);
});

test("external CLI: a reserved command is refused with exit 5 from the installed package", () => {
  const r = npx("execute --json");
  assert.equal(r.code, 5);
  assert.equal(r.json.errors[0].code, "CAPABILITY_NOT_ENABLED_IN_RELEASE");
});

test("external CLI: the public API is intact and CLI modules are not importable through the package specifier", () => {
  const runner = path.join(external, "probe.js");
  fs.writeFileSync(
    runner,
    `const out = { root: Object.keys(require("qa-ai-agent")).sort(), deep: {} };
     for (const s of ["qa-ai-agent/scripts/ai/cli/cli.js", "qa-ai-agent/scripts/ai/cli/qa-agent.js", "qa-ai-agent/scripts/ai/cli/stage-runner.js", "qa-ai-agent/scripts/ai/cli/config-file"]) {
       try { require(s); out.deep[s] = "loaded"; } catch (e) { out.deep[s] = e.code; }
     }
     process.stdout.write(JSON.stringify(out));`
  );
  const r = spawnSync(process.execPath, [runner], { cwd: external, env: minimalEnv(), encoding: "utf8", shell: false });
  assert.equal(r.status, 0, r.stderr);
  const out = JSON.parse(r.stdout);
  assert.equal(out.root.length, 15, "exactly the 15 public root names");
  for (const name of ["aggregateBrowserContext", "analyzeFailure", "collectContext", "collectHistory"]) assert.equal(out.root.includes(name), false, `${name} is not exported (R1-B6)`);
  for (const [spec, code] of Object.entries(out.deep)) assert.equal(code, "ERR_PACKAGE_PATH_NOT_EXPORTED", spec);
});

test("external CLI: no output or artifact references the source checkout; the installed package was not mutated", () => {
  const checkout = [REPO_ROOT, REPO_ROOT.split(path.sep).join("/"), JSON.stringify(REPO_ROOT).slice(1, -1)];
  for (const args of ["info --json", "config validate --json", "triage run --offline --json"]) {
    // triage run is refused (R1-B6); its refusal output is checked too.
    const r = npx(args);
    for (const needle of checkout) assert.equal((r.stdout + r.stderr).includes(needle), false, `${args} references the checkout`);
  }
  for (const rel of ["reports/ai/context.json", "reports/ai/ai-report.json"]) assert.equal(fs.existsSync(path.join(external, ...rel.split("/"))), false, `${rel} must not exist (R1-B6)`);
  for (const rel of ["reports/qa-agent/requirements/requirements-check.json"]) {
    const text = fs.readFileSync(path.join(external, ...rel.split("/")), "utf8");
    for (const needle of checkout) assert.equal(text.includes(needle), false, `${rel} references the checkout`);
  }
  assert.deepEqual(hashTree(installed), installedHashBefore, "installed package content unchanged");
});
