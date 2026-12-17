import test from "node:test";
import assert from "node:assert/strict";
import { ORIANCY_APIFY_ACTORS, buildActorRunUrl, redactToken, runOriancyApifyActor } from "./src/index.mjs";
import { MCP_TOOLS, handleMcpRequest } from "./src/mcp.mjs";

test("Catalog exposes all 6 live Oriancy Apify Actors with valid Store URLs", () => {
  const keys = Object.keys(ORIANCY_APIFY_ACTORS);
  assert.equal(keys.length, 6);
  for (const spec of Object.values(ORIANCY_APIFY_ACTORS)) {
    assert.ok(spec.slug.startsWith("oriancy/"));
    assert.ok(spec.storeUrl.startsWith("https://apify.com/oriancy/"));
  }
});

test("runOriancyApifyActor fails gracefully without APIFY_TOKEN and never hits network", async () => {
  const failFetch = async () => {
    throw new Error("must not call fetch when token is missing or invalid");
  };

  for (const badToken of ["", "   ", "\t\n"]) {
    const missing = await runOriancyApifyActor("sec_form_d_funding_signals", {}, { token: badToken, fetchImpl: failFetch });
    assert.equal(missing.ok, false);
    assert.equal(missing.error, "APIFY_TOKEN_REQUIRED");
  }

  const newlineToken = "apify_secret_line1\nX-Injected: evil";
  const invalid = await runOriancyApifyActor("sec_form_d_funding_signals", {}, { token: newlineToken, fetchImpl: failFetch });
  assert.equal(invalid.ok, false);
  assert.equal(invalid.error, "INVALID_APIFY_TOKEN");
  assert.ok(!JSON.stringify(invalid).includes("apify_secret_line1"));
});

test("runOriancyApifyActor sends Authorization Bearer header and never puts token in URL", async () => {
  const secretToken = "test_apify_secret+Token/123";
  let capturedUrl = "";
  let capturedInit = null;
  const mockFetch = async (url, init) => {
    capturedUrl = String(url);
    capturedInit = init;
    return { ok: true, status: 200, text: async () => JSON.stringify([{ issuer: "Acme AI Inc", amountUsd: 5000000 }]) };
  };

  const okRes = await runOriancyApifyActor(
    "sec_form_d_funding_signals",
    { daysBack: 3 },
    { token: `  ${secretToken}  `, fetchImpl: mockFetch }
  );
  assert.equal(okRes.ok, true);
  assert.equal(okRes.count, 1);
  assert.equal(
    capturedUrl,
    buildActorRunUrl("oriancy/sec-form-d-funding-signals-mcp")
  );
  assert.equal(
    capturedUrl,
    "https://api.apify.com/v2/acts/oriancy~sec-form-d-funding-signals-mcp/run-sync-get-dataset-items"
  );
  assert.ok(!capturedUrl.includes("?"));
  assert.ok(!capturedUrl.includes("token"));
  assert.ok(!capturedUrl.includes(secretToken));
  assert.ok(!capturedUrl.includes(encodeURIComponent(secretToken)));
  assert.equal(capturedInit.method, "POST");
  assert.equal(capturedInit.headers["Content-Type"], "application/json");
  assert.equal(capturedInit.headers.Authorization, `Bearer ${secretToken}`);
});

test("runOriancyApifyActor redacts token from upstream HTTP errors and transport errors", async () => {
  const secretToken = "test_apify_leak+42/xyz";
  const encodedToken = encodeURIComponent(secretToken);

  const errorFetch = async () => ({
    ok: false,
    status: 401,
    text: async () => `Upstream auth rejected Bearer ${secretToken} encoded ${encodedToken}`,
  });
  const errRes = await runOriancyApifyActor(
    "sec_form_d_funding_signals",
    {},
    { token: secretToken, fetchImpl: errorFetch }
  );
  assert.equal(errRes.ok, false);
  assert.equal(errRes.status, 401);
  assert.ok(errRes.error.includes("[REDACTED]"));
  assert.ok(!errRes.error.includes(secretToken));
  assert.ok(!errRes.error.includes(encodedToken));

  // Boundary case: token straddles the 400-char preview truncation offset
  const boundaryFetch = async () => ({
    ok: false,
    status: 500,
    text: async () => `${"x".repeat(395)}${secretToken}trailing`,
  });
  const boundaryRes = await runOriancyApifyActor(
    "sec_form_d_funding_signals",
    {},
    { token: secretToken, fetchImpl: boundaryFetch }
  );
  assert.equal(boundaryRes.ok, false);
  assert.equal(boundaryRes.error.length, 400);
  assert.ok(!boundaryRes.error.includes("test_apify_"));

  // Transport-level exception echoing token
  const throwingFetch = async () => {
    throw new Error(`Proxy failed for Bearer ${secretToken} (${encodedToken})`);
  };
  await assert.rejects(
    () => runOriancyApifyActor("sec_form_d_funding_signals", {}, { token: secretToken, fetchImpl: throwingFetch }),
    (err) => {
      assert.ok(err.message.includes("[REDACTED]"));
      assert.ok(!err.message.includes(secretToken));
      assert.ok(!err.message.includes(encodedToken));
      return true;
    }
  );

  assert.equal(redactToken("clean message", ""), "clean message");
});

test("MCP stdio handler exposes all 6 tools, passes Bearer auth, and redacts upstream error bodies", async () => {
  const init = await handleMcpRequest({ jsonrpc: "2.0", id: 1, method: "initialize" });
  assert.equal(init.result.serverInfo.name, "apify-eu-b2b-mcp");

  const list = await handleMcpRequest({ jsonrpc: "2.0", id: 2, method: "tools/list" });
  assert.equal(list.result.tools.length, 6);
  assert.equal(MCP_TOOLS.length, 6);

  const secretToken = "test_apify_mcp_999";
  let seenUrl = "";
  let seenAuth = "";
  const mockFetch = async (url, init) => {
    seenUrl = String(url);
    seenAuth = init?.headers?.Authorization || "";
    return { ok: true, status: 200, text: async () => JSON.stringify([{ match: false, score: 0 }]) };
  };
  const call = await handleMcpRequest(
    { jsonrpc: "2.0", id: 3, method: "tools/call", params: { name: "global_eu_sanctions_screening", arguments: { names: ["Acme SAS"] } } },
    { token: secretToken, fetchImpl: mockFetch }
  );
  const parsed = JSON.parse(call.result.content[0].text);
  assert.equal(parsed.ok, true);
  assert.equal(parsed.actor, "oriancy/global-eu-sanctions-screening-mcp");
  assert.ok(!seenUrl.includes("token"));
  assert.equal(seenAuth, `Bearer ${secretToken}`);

  const errFetch = async () => ({
    ok: false,
    status: 403,
    text: async () => `Forbidden for ${secretToken}`,
  });
  const errCall = await handleMcpRequest(
    { jsonrpc: "2.0", id: 4, method: "tools/call", params: { name: "global_eu_sanctions_screening", arguments: { names: ["Acme SAS"] } } },
    { token: secretToken, fetchImpl: errFetch }
  );
  const errText = errCall.result.content[0].text;
  assert.ok(errText.includes("[REDACTED]"));
  assert.ok(!errText.includes(secretToken));
});
