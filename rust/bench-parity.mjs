#!/usr/bin/env node
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { performance } from "node:perf_hooks";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "..");
const NODE_BIN = process.execPath;
const NODE_CLI = path.join(REPO_ROOT, "bin", "cli.mjs");
const RUST_BIN = path.join(__dirname, "target", "release", "apify-eu-b2b-mcp");
const OUT_JSON = path.join(__dirname, "benchmark-before-after.json");

if (!fs.existsSync(RUST_BIN)) {
  throw new Error(`Rust release binary missing at ${RUST_BIN}. Run: cargo build --release`);
}

// Clean env without APIFY_TOKEN so all parity & benchmark checks stay 100% offline
const OFFLINE_ENV = { ...process.env };
delete OFFLINE_ENV.APIFY_TOKEN;

function runCmd(cmd, args, { input = undefined, env = OFFLINE_ENV } = {}) {
  const start = performance.now();
  const res = spawnSync(cmd, args, {
    input,
    env,
    encoding: "utf8",
    maxBuffer: 4 * 1024 * 1024,
  });
  const elapsedMs = performance.now() - start;
  if (res.error) throw res.error;
  return {
    status: res.status,
    stdout: res.stdout || "",
    stderr: res.stderr || "",
    elapsedMs,
  };
}

function runNode(args, opts) {
  return runCmd(NODE_BIN, [NODE_CLI, ...args], opts);
}

function runRust(args, opts) {
  return runCmd(RUST_BIN, args, opts);
}

function measurePeakRssBytes(cmd, args, input) {
  const samples = [];
  for (let i = 0; i < 3; i += 1) {
    const res = spawnSync("/usr/bin/time", ["-l", cmd, ...args], {
      input,
      env: OFFLINE_ENV,
      encoding: "utf8",
      maxBuffer: 4 * 1024 * 1024,
    });
    if (res.error) throw res.error;
    const match = String(res.stderr || "").match(/^\s*(\d+)\s+maximum resident set size/m);
    if (!match) {
      throw new Error(`Unable to parse /usr/bin/time -l RSS from stderr:\n${res.stderr}`);
    }
    samples.push(Number(match[1]));
  }
  samples.sort((a, b) => a - b);
  return samples[Math.floor(samples.length / 2)];
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 0 ? (sorted[mid - 1] + sorted[mid]) / 2 : sorted[mid];
}

function round2(n) {
  return Math.round(n * 100) / 100;
}

function bench(cmd, args, { runs = 10, input = undefined } = {}) {
  runCmd(cmd, args, { input });
  const times = [];
  for (let i = 0; i < runs; i += 1) {
    const r = runCmd(cmd, args, { input });
    assert.equal(r.status, 0, `Benchmark command failed (${cmd} ${args.join(" ")}): ${r.stderr}`);
    times.push(r.elapsedMs);
  }
  const peakRssBytes = measurePeakRssBytes(cmd, args, input);
  const sum = times.reduce((a, b) => a + b, 0);
  return {
    runs,
    p50Ms: round2(median(times)),
    minMs: round2(Math.min(...times)),
    maxMs: round2(Math.max(...times)),
    meanMs: round2(sum / times.length),
    peakRssBytes,
    peakRssMb: round2(peakRssBytes / (1024 * 1024)),
  };
}

// ============================================================================
// 1. Differential Parity 1:1 (Node vs Rust) on ALL offline CLI + MCP commands
// ============================================================================
const parityResults = [];
function check(name, fn) {
  fn();
  parityResults.push({ name, status: "PASS" });
}

check("CLI --help exact stdout & exit code", () => {
  const n = runNode(["--help"]);
  const r = runRust(["--help"]);
  assert.equal(n.status, 0);
  assert.equal(r.status, 0);
  assert.equal(r.stdout, n.stdout);
});

check("CLI no-args help exact stdout", () => {
  const n = runNode([]);
  const r = runRust([]);
  assert.equal(r.status, n.status);
  assert.equal(r.stdout, n.stdout);
});

check("CLI list (all 6 Apify actors) exact JSON & string parity", () => {
  const n = runNode(["list"]);
  const r = runRust(["list"]);
  assert.equal(n.status, 0);
  assert.equal(r.status, 0);
  const nj = JSON.parse(n.stdout);
  const rj = JSON.parse(r.stdout);
  assert.equal(rj.length, 6);
  assert.deepStrictEqual(rj, nj);
  assert.equal(r.stdout, n.stdout);
});

const ACTOR_KEYS = [
  "eu_fr_kyb_compliance",
  "eu_fr_public_tenders",
  "global_eu_sanctions_screening",
  "sec_form_d_funding_signals",
  "fr_rge_btp_lead_enricher",
  "eu_taric_hs_duty_oracle",
];

for (const actorKey of ACTOR_KEYS) {
  check(`CLI run ${actorKey} offline (APIFY_TOKEN_REQUIRED) exact parity`, () => {
    const n = runNode(["run", actorKey, "{}"]);
    const r = runRust(["run", actorKey, "{}"]);
    assert.equal(n.status, 0);
    assert.equal(r.status, 0);
    assert.deepStrictEqual(JSON.parse(r.stdout), JSON.parse(n.stdout));
    assert.equal(r.stdout, n.stdout);
  });
}

check("CLI run unknown actor exits non-zero in both Node & Rust", () => {
  const n = runNode(["run", "nonexistent_actor"]);
  const r = runRust(["run", "nonexistent_actor"]);
  assert.notEqual(n.status, 0);
  assert.notEqual(r.status, 0);
  assert.ok(r.stderr.includes("Unknown Oriancy Apify actor key: nonexistent_actor"));
});

const MCP_VALID_LINES = [
  JSON.stringify({ jsonrpc: "2.0", id: 1, method: "initialize" }),
  JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }),
  JSON.stringify({ jsonrpc: "2.0", id: 2, method: "tools/list" }),
  JSON.stringify({
    jsonrpc: "2.0",
    id: 3,
    method: "tools/call",
    params: { name: "sec_form_d_funding_signals", arguments: { daysBack: 7 } },
  }),
  JSON.stringify({
    jsonrpc: "2.0",
    id: 4,
    method: "tools/call",
    params: { name: "global_eu_sanctions_screening", arguments: { names: ["Acme SAS"] } },
  }),
  JSON.stringify({
    jsonrpc: "2.0",
    id: 5,
    method: "tools/call",
    params: { name: "eu_taric_hs_duty_oracle", arguments: { hsCodes: ["851713"] } },
  }),
  JSON.stringify({
    jsonrpc: "2.0",
    id: 6,
    method: "tools/call",
    params: { name: "unknown_actor", arguments: {} },
  }),
  JSON.stringify({ jsonrpc: "2.0", id: 7, method: "unknown/method" }),
];
const MCP_STDIN = `${MCP_VALID_LINES.join("\n")}\n`;

for (const flag of ["--mcp", "mcp"]) {
  check(`MCP stdio (${flag}) full JSON-RPC 2.0 session parity`, () => {
    const n = runNode([flag], { input: MCP_STDIN });
    const r = runRust([flag], { input: MCP_STDIN });
    assert.equal(n.status, 0);
    assert.equal(r.status, 0);

    const nLines = n.stdout.trim().split("\n").map((l) => JSON.parse(l));
    const rLines = r.stdout.trim().split("\n").map((l) => JSON.parse(l));
    // notifications/initialized yields no response -> 7 responses for 8 lines
    assert.equal(nLines.length, 7);
    assert.equal(rLines.length, 7);

    const byId = (arr) => new Map(arr.map((item) => [item.id, item]));
    const nMap = byId(nLines);
    const rMap = byId(rLines);

    for (const id of [1, 2, 3, 4, 5, 6, 7]) {
      assert.deepStrictEqual(rMap.get(id), nMap.get(id), `Mismatch on MCP response id=${id}`);
    }
  });
}

check("MCP stdio malformed JSON parse error (-32700) parity", () => {
  const n = runNode(["--mcp"], { input: "{broken-json\n" });
  const r = runRust(["--mcp"], { input: "{broken-json\n" });
  assert.equal(n.status, 0);
  assert.equal(r.status, 0);
  const nj = JSON.parse(n.stdout.trim());
  const rj = JSON.parse(r.stdout.trim());
  assert.equal(rj.jsonrpc, "2.0");
  assert.equal(rj.id, null);
  assert.equal(rj.error.code, -32700);
  assert.equal(nj.error.code, -32700);
  assert.equal(typeof rj.error.message, "string");
  assert.ok(rj.error.message.length > 0);
});

// ============================================================================
// 2. Benchmarks Before (Node) -> After (Rust)
// ============================================================================
const cliNode = bench(NODE_BIN, [NODE_CLI, "list"], { runs: 10 });
const cliRust = bench(RUST_BIN, ["list"], { runs: 10 });

const mcpNode = bench(NODE_BIN, [NODE_CLI, "--mcp"], { runs: 10, input: MCP_STDIN });
const mcpRust = bench(RUST_BIN, ["--mcp"], { runs: 10, input: MCP_STDIN });

const rustBinaryBytes = fs.statSync(RUST_BIN).size;
const nodeRuntimeBytes = fs.statSync(NODE_BIN).size;
const nodeSourceBytes =
  fs.statSync(path.join(REPO_ROOT, "src", "index.mjs")).size +
  fs.statSync(path.join(REPO_ROOT, "src", "mcp.mjs")).size +
  fs.statSync(path.join(REPO_ROOT, "bin", "cli.mjs")).size +
  fs.statSync(path.join(REPO_ROOT, "package.json")).size;

const report = {
  repo: "apify-eu-b2b-mcp",
  generatedAt: new Date().toISOString(),
  environment: {
    platform: process.platform,
    arch: process.arch,
    nodeVersion: process.version,
  },
  parity: {
    totalChecks: parityResults.length,
    passed: parityResults.length,
    failed: 0,
    checks: parityResults,
  },
  footprint: {
    nodeSourceBytes,
    nodeRuntimeBinaryBytes: nodeRuntimeBytes,
    nodeRuntimeBinaryMb: round2(nodeRuntimeBytes / (1024 * 1024)),
    rustBinaryBytes,
    rustBinaryKb: round2(rustBinaryBytes / 1024),
  },
  benchmarks: {
    cliList: {
      command: "list",
      beforeNode: cliNode,
      afterRust: cliRust,
      speedupP50x: round2(cliNode.p50Ms / cliRust.p50Ms),
      rssReductionx: round2(cliNode.peakRssBytes / cliRust.peakRssBytes),
    },
    mcpStdioSession: {
      command: "--mcp (8 JSON-RPC lines)",
      beforeNode: mcpNode,
      afterRust: mcpRust,
      speedupP50x: round2(mcpNode.p50Ms / mcpRust.p50Ms),
      rssReductionx: round2(mcpNode.peakRssBytes / mcpRust.peakRssBytes),
    },
  },
};

fs.writeFileSync(OUT_JSON, `${JSON.stringify(report, null, 2)}\n`, "utf8");

console.log(`PARITY: ${report.parity.passed}/${report.parity.totalChecks} PASS`);
console.log(
  `CLI list  p50: Node ${cliNode.p50Ms} ms (${cliNode.peakRssMb} MB RSS) -> Rust ${cliRust.p50Ms} ms (${cliRust.peakRssMb} MB RSS) | ${report.benchmarks.cliList.speedupP50x}x faster, ${report.benchmarks.cliList.rssReductionx}x less RSS`
);
console.log(
  `MCP stdio p50: Node ${mcpNode.p50Ms} ms (${mcpNode.peakRssMb} MB RSS) -> Rust ${mcpRust.p50Ms} ms (${mcpRust.peakRssMb} MB RSS) | ${report.benchmarks.mcpStdioSession.speedupP50x}x faster, ${report.benchmarks.mcpStdioSession.rssReductionx}x less RSS`
);
console.log(
  `Binary size: Rust ${report.footprint.rustBinaryKb} KB (${rustBinaryBytes} B) vs Node runtime ${report.footprint.nodeRuntimeBinaryMb} MB + ${nodeSourceBytes} B JS`
);
console.log(`Wrote ${OUT_JSON}`);
