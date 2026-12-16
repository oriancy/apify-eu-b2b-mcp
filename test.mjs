import test from "node:test";
import assert from "node:assert/strict";
import { ORIANCY_APIFY_ACTORS, runOriancyApifyActor } from "./src/index.mjs";
import { MCP_TOOLS, handleMcpRequest } from "./src/mcp.mjs";

test("Catalog exposes all 6 live Oriancy Apify Actors with valid Store URLs", () => {
  const keys = Object.keys(ORIANCY_APIFY_ACTORS);
  assert.equal(keys.length, 6);
  for (const spec of Object.values(ORIANCY_APIFY_ACTORS)) {
    assert.ok(spec.slug.startsWith("oriancy/"));
    assert.ok(spec.storeUrl.startsWith("https://apify.com/oriancy/"));
  }
});

test("runOriancyApifyActor fails gracefully without APIFY_TOKEN and posts to run-sync-get-dataset-items with token", async () => {
  const missing = await runOriancyApifyActor("sec_form_d_funding_signals", {}, { token: "" });
  assert.equal(missing.ok, false);
  assert.equal(missing.error, "APIFY_TOKEN_REQUIRED");

  let capturedUrl = "";
  const mockFetch = async (url) => {
    capturedUrl = String(url);
    return { ok: true, status: 200, text: async () => JSON.stringify([{ issuer: "Acme AI Inc", amountUsd: 5000000 }]) };
  };
  const okRes = await runOriancyApifyActor("sec_form_d_funding_signals", { daysBack: 3 }, { token: "apify_test_tok", fetchImpl: mockFetch });
  assert.equal(okRes.ok, true);
  assert.equal(okRes.count, 1);
  assert.ok(capturedUrl.includes("oriancy~sec-form-d-funding-signals-mcp/run-sync-get-dataset-items"));
});

test("MCP stdio handler exposes all 6 tools and executes tools/call cleanly", async () => {
  const init = await handleMcpRequest({ jsonrpc: "2.0", id: 1, method: "initialize" });
  assert.equal(init.result.serverInfo.name, "apify-eu-b2b-mcp");

  const list = await handleMcpRequest({ jsonrpc: "2.0", id: 2, method: "tools/list" });
  assert.equal(list.result.tools.length, 6);
  assert.equal(MCP_TOOLS.length, 6);

  const mockFetch = async () => ({ ok: true, status: 200, text: async () => JSON.stringify([{ match: false, score: 0 }]) });
  const call = await handleMcpRequest(
    { jsonrpc: "2.0", id: 3, method: "tools/call", params: { name: "global_eu_sanctions_screening", arguments: { names: ["Acme SAS"] } } },
    { token: "tok", fetchImpl: mockFetch }
  );
  const parsed = JSON.parse(call.result.content[0].text);
  assert.equal(parsed.ok, true);
  assert.equal(parsed.actor, "oriancy/global-eu-sanctions-screening-mcp");
});
