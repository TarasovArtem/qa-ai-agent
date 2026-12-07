/**
 * Closed command table and argument parser of the Controlled-v1 CLI
 * (docs/controlled-v1-productization-contract-v1.md §10.2).
 *
 * There is deliberately no commit / push / pr / merge / publish / release /
 * regenerate / review verify / review status / init command, and no
 * --provider flag. Reserved commands exist only so the surface shape is
 * stable; their arguments are never interpreted (only --help and --json are
 * recognized) because their sole implementation is a fixed refusal.
 *
 * Stage 3 (OD-02): `design`, `plan`, `generate` and `review show` are
 * supported. `--run <id>` names an existing run directory; its grammar is
 * closed (RUN_ID_PATTERN) because the value becomes a path segment.
 * Stage 4B: review record/apply require --run and --package, accept --offline
 * and refuse --json. Execute remains reserved behind OD-06.
 * R1-B6: the five `triage *` commands keep their table entries (stable shape,
 * help) but carry capability "triage", which this release does not enable
 * (policy.RELEASE_CAPABILITIES). Like reserved commands, a release-disabled
 * command's remaining argv is never interpreted; its only behavior is the
 * fixed step-1 refusal in cli.js.
 */

"use strict";

const { usageError } = require("./errors");
const { RELEASE_CAPABILITIES } = require("./policy");

const COMMON_FLAGS = Object.freeze(["json", "offline", "root", "config", "help"]);
const RUN_FLAGS = Object.freeze([...COMMON_FLAGS, "run"]);
const STAGE4_FLAGS = Object.freeze([...RUN_FLAGS.filter(f => f !== "json"), "package"]);
const VALUE_FLAGS = Object.freeze(["root", "config", "run", "package"]);
const KNOWN_FLAGS = Object.freeze(["json", "offline", "root", "config", "help", "version", "history", "run", "package"]);

// <UTC yyyymmddThhmmssZ>-<64 random bits as 16 lower-case hex digits>
// (contract §10.5). Created by `design`; required by every later command.
const RUN_ID_PATTERN = /^[0-9]{8}T[0-9]{6}Z-[0-9a-f]{16}$/;

const COMMANDS = Object.freeze({
  info: Object.freeze({ kind: "baseline", flags: COMMON_FLAGS, summary: "Show version, contracts, capability and provider status (no network)." }),
  "config validate": Object.freeze({ kind: "baseline", flags: COMMON_FLAGS, summary: "Validate qa-agent.config.json." }),
  "requirements check": Object.freeze({
    kind: "baseline",
    flags: COMMON_FLAGS,
    summary: "Deterministic requirements quality, test-design and coverage check (no provider).",
  }),
  "triage collect": Object.freeze({ kind: "triage", stage: "collect", capability: "triage", flags: COMMON_FLAGS, summary: "Collect failure context into reports/ai/context.json." }),
  "triage history": Object.freeze({ kind: "triage", stage: "history", capability: "triage", flags: COMMON_FLAGS, summary: "Collect GitHub Actions history (network; refused with --offline)." }),
  "triage aggregate": Object.freeze({ kind: "triage", stage: "aggregate", capability: "triage", flags: COMMON_FLAGS, summary: "Aggregate per-browser triage inputs." }),
  "triage analyze": Object.freeze({ kind: "triage", stage: "analyze", capability: "triage", flags: COMMON_FLAGS, summary: "Analyze reports/ai/context.json with the effective provider." }),
  "triage run": Object.freeze({
    kind: "triage",
    stage: "run",
    capability: "triage",
    flags: Object.freeze([...COMMON_FLAGS, "history"]),
    summary: "Local one-invocation triage: collect -> [history] -> analyze.",
  }),
  design: Object.freeze({
    kind: "generative",
    stage: "design",
    capability: "design",
    flags: COMMON_FLAGS,
    summary: "AI test design into a new run: RequirementModel -> TestCaseModel -> AutomationCandidates (generative provider).",
  }),
  plan: Object.freeze({
    kind: "generative",
    stage: "plan",
    capability: "plan",
    requiresRun: true,
    flags: RUN_FLAGS,
    summary: "AutomationPlan per AUTOMATE candidate of --run <id> (generative provider; no repository write).",
  }),
  generate: Object.freeze({
    kind: "generative",
    stage: "generate",
    capability: "generate",
    requiresRun: true,
    flags: RUN_FLAGS,
    summary: "GeneratedChangeSet proposal + review package for --run <id> (generative provider; never applied).",
  }),
  "review show": Object.freeze({
    kind: "review",
    capability: "generate",
    requiresRun: true,
    flags: RUN_FLAGS,
    summary: "Read-only, non-authoritative view of the review packages of --run <id> (records no approval).",
  }),
  "review record": Object.freeze({ kind: "stage4", capability: "reviewRecord", requiresRun: true, requiresPackage: true, flags: STAGE4_FLAGS, summary: "Record a whole-package decision through the interactive TAP-2 review session." }),
  apply: Object.freeze({ kind: "stage4", capability: "apply", requiresRun: true, requiresPackage: true, flags: STAGE4_FLAGS, summary: "Apply an approved package once, under the same OS principal (interactive confirmation)." }),
  execute: Object.freeze({ kind: "reserved", ownerDecision: "OD-06", summary: "Reserved (controlled execution)." }),
});

const GROUPS = Object.freeze(["config", "requirements", "triage", "review"]);

// A command whose capability this installed release does not enable (R1-B6:
// triage). Reserved commands (execute) have no capability and are handled
// by kind. Product-owned: never influenced by qa-agent.config.json.
function isReleaseDisabled(spec) {
  return Boolean(spec && spec.capability && RELEASE_CAPABILITIES[spec.capability] && !RELEASE_CAPABILITIES[spec.capability].enabled);
}

// Commands that stop at step 1 with a fixed refusal and never interpret
// their remaining arguments.
function isRefusedAtStepOne(spec) {
  return Boolean(spec && (spec.kind === "reserved" || isReleaseDisabled(spec)));
}

function parseFlagToken(token) {
  const eq = token.indexOf("=");
  if (token.startsWith("--") && eq > 2) return { name: token.slice(2, eq), inlineValue: token.slice(eq + 1) };
  if (token.startsWith("--")) return { name: token.slice(2), inlineValue: undefined };
  return { name: null, inlineValue: undefined };
}

function resolveCommand(words) {
  if (words.length === 0) return { name: null, rest: [] };
  if (GROUPS.includes(words[0])) {
    if (words.length < 2) throw usageError("USAGE_SUBCOMMAND_REQUIRED", `"${words[0]}" requires a subcommand. Run "qa-agent --help".`);
    const name = `${words[0]} ${words[1]}`;
    if (!COMMANDS[name]) throw usageError("USAGE_UNKNOWN_COMMAND", 'unknown command. Run "qa-agent --help" for the supported commands.');
    return { name, rest: words.slice(2) };
  }
  if (!COMMANDS[words[0]] || words[0].includes(" ")) {
    throw usageError("USAGE_UNKNOWN_COMMAND", 'unknown command. Run "qa-agent --help" for the supported commands.');
  }
  return { name: words[0], rest: words.slice(1) };
}

/**
 * @returns {{ command: string|null, spec: object|null, flags: object }}
 *   flags: { json, offline, root, config, help, version, history, run, package }
 */
function parseArgs(argv) {
  if (!Array.isArray(argv)) throw usageError("USAGE_INVALID", "arguments must be an array.");
  const flags = { json: false, offline: false, root: undefined, config: undefined, help: false, version: false, history: false, run: undefined, package: undefined };
  const seen = new Set();
  const words = [];
  let reserved = null;

  for (let i = 0; i < argv.length; i++) {
    const token = argv[i];
    if (typeof token !== "string") throw usageError("USAGE_INVALID", "arguments must be strings.");

    if (reserved) {
      // Reserved and release-disabled commands never interpret their arguments.
      if (token === "--help") flags.help = true;
      if (token === "--json") flags.json = true;
      continue;
    }

    if (token.startsWith("-")) {
      const { name, inlineValue } = parseFlagToken(token);
      if (!name || !KNOWN_FLAGS.includes(name)) {
        throw usageError("USAGE_UNKNOWN_OPTION", 'unknown option. Run "qa-agent --help" for the supported options.');
      }
      if (seen.has(name)) throw usageError("USAGE_DUPLICATE_OPTION", `option --${name} was given more than once.`);
      seen.add(name);
      if (VALUE_FLAGS.includes(name)) {
        let value = inlineValue;
        if (value === undefined) {
          value = argv[i + 1];
          i += 1;
        }
        if (typeof value !== "string" || value.length === 0 || value.startsWith("--")) {
          throw usageError("USAGE_MISSING_VALUE", `option --${name} requires a value.`);
        }
        flags[name] = value;
      } else {
        if (inlineValue !== undefined) throw usageError("USAGE_UNEXPECTED_VALUE", `option --${name} does not take a value.`);
        flags[name] = true;
      }
      continue;
    }

    words.push(token);
    // Identify a reserved or release-disabled command as soon as its words
    // are complete, so the rest of its argv is never interpreted.
    const candidate = words.length === 1 ? words[0] : `${words[0]} ${words[1]}`;
    if ((words.length === 1 && !GROUPS.includes(words[0])) || words.length === 2) {
      const spec = COMMANDS[candidate];
      if (isRefusedAtStepOne(spec)) reserved = candidate;
    }
  }

  if (reserved) return Object.freeze({ command: reserved, spec: COMMANDS[reserved], flags: Object.freeze(flags) });

  const { name, rest } = resolveCommand(words);
  if (rest.length > 0) throw usageError("USAGE_UNEXPECTED_ARGUMENT", "unexpected positional argument.");

  if (flags.version) {
    if (name || [...seen].some((f) => f !== "version")) throw usageError("USAGE_CONFLICT", "--version takes no command or other option.");
    return Object.freeze({ command: null, spec: null, flags: Object.freeze(flags) });
  }
  if (!name) {
    if (flags.help && [...seen].every((f) => f === "help")) return Object.freeze({ command: null, spec: null, flags: Object.freeze(flags) });
    throw usageError("USAGE_COMMAND_REQUIRED", 'a command is required. Run "qa-agent --help".');
  }

  const spec = COMMANDS[name];
  for (const flag of seen) {
    if (!spec.flags.includes(flag)) throw usageError("USAGE_OPTION_NOT_APPLICABLE", `option --${flag} is not valid for "${name}".`);
  }
  if (spec.requiresRun && !flags.help) {
    if (flags.run === undefined) throw usageError("USAGE_MISSING_RUN", `"${name}" requires --run <id> (the run id printed by "qa-agent design").`);
    if (!RUN_ID_PATTERN.test(flags.run)) throw usageError("USAGE_INVALID_RUN_ID", "--run must be a run id of the form yyyymmddThhmmssZ-<16 hex digits>.");
  }
  if (spec.requiresPackage && !flags.help) {
    if (flags.package === undefined) throw usageError("USAGE_MISSING_PACKAGE", `"${name}" requires --package <NNNN>.`);
    if (!/^[0-9]{4}$/.test(flags.package) || flags.package === "0000") throw usageError("USAGE_INVALID_PACKAGE", "--package must be a four-digit ordinal starting at 0001.");
  }
  return Object.freeze({ command: name, spec, flags: Object.freeze(flags) });
}

module.exports = { COMMANDS, GROUPS, COMMON_FLAGS, RUN_ID_PATTERN, parseArgs, isReleaseDisabled, isRefusedAtStepOne };
