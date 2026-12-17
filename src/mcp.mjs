import readline from "node:readline";
import { ORIANCY_APIFY_ACTORS, redactToken, runOriancyApifyActor } from "./index.mjs";

export const MCP_TOOLS = Object.entries(ORIANCY_APIFY_ACTORS).map(([name, spec]) => ({
  name,
  description: `${spec.description} (Apify Store: ${spec.storeUrl})`,
  inputSchema: spec.inputSchema,
}));

export async function handleMcpRequest(req, opts = {}) {
  const id = req?.id ?? null;
  if (req?.method === "initialize") {
    return {
      jsonrpc: "2.0",
      id,
      result: {
        protocolVersion: "2024-11-05",
        capabilities: { tools: {} },
        serverInfo: { name: "apify-eu-b2b-mcp", version: "1.0.0" },
        instructions: "Read-only MCP bridge to Oriancy EU & B2B compliance/signals Apify Actors (EU VAT/VIES/Peppol, France SIREN/BODACC, BOAMP/TED public tenders, SEC Form D, EU CSRD/PPWR). Requires APIFY_TOKEN env var; all tools query public registries without modifying external state.",

      },
    };
  }
  if (req?.method === "notifications/initialized") return null;
  if (req?.method === "tools/list") {
    return { jsonrpc: "2.0", id, result: { tools: MCP_TOOLS.map((t) => ({ annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: true }, ...t })) } };
  }
  if (req?.method === "tools/call") {
    const name = req?.params?.name;
    if (!ORIANCY_APIFY_ACTORS[name]) {
      return { jsonrpc: "2.0", id, error: { code: -32601, message: `Unknown tool: ${name}` } };
    }
    const data = await runOriancyApifyActor(name, req?.params?.arguments || {}, opts);
    return {
      jsonrpc: "2.0",
      id,
      result: { content: [{ type: "text", text: JSON.stringify(data, null, 2) }] },
    };
  }
  return { jsonrpc: "2.0", id, error: { code: -32601, message: `Method not found: ${req?.method}` } };
}

export function startMcpStdioServer() {
  const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
  rl.on("line", async (line) => {
    const trimmed = line.trim();
    if (!trimmed) return;
    try {
      const res = await handleMcpRequest(JSON.parse(trimmed));
      if (res) process.stdout.write(`${JSON.stringify(res)}\n`);
    } catch (err) {
      const safeMessage = redactToken(err?.message || "Parse error", process.env.APIFY_TOKEN);
      process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", id: null, error: { code: -32700, message: safeMessage } })}\n`);
    }
  });
}
