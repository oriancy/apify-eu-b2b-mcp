#!/usr/bin/env node
import { ORIANCY_APIFY_ACTORS, runOriancyApifyActor } from "../src/index.mjs";
import { startMcpStdioServer } from "../src/mcp.mjs";

const argv = process.argv.slice(2);
if (argv.includes("--mcp") || argv[0] === "mcp") {
  startMcpStdioServer();
} else if (argv[0] === "list") {
  console.log(JSON.stringify(Object.entries(ORIANCY_APIFY_ACTORS).map(([key, v]) => ({ key, slug: v.slug, storeUrl: v.storeUrl, title: v.title })), null, 2));
} else if (argv[0] === "run" && argv[1]) {
  const inputJson = argv[2] ? JSON.parse(argv[2]) : {};
  const res = await runOriancyApifyActor(argv[1], inputJson);
  console.log(JSON.stringify(res, null, 2));
} else {
  console.log(`apify-eu-b2b-mcp v1.0.0 (MIT) — 6 Live Oriancy Pay-Per-Event Apify Actors
Commands:
  node bin/cli.mjs list
  APIFY_TOKEN=... node bin/cli.mjs run sec_form_d_funding_signals '{"daysBack":7,"maxResults":10}'
  APIFY_TOKEN=... node bin/cli.mjs --mcp   # Start JSON-RPC 2.0 MCP stdio server

Apify Store Profile: https://apify.com/oriancy`);
}
