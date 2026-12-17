# Apify EU & B2B Compliance / Signals MCP Bridge (MIT)

[![Glama MCP Server](https://glama.ai/mcp/servers/@oriancy/apify-eu-b2b-mcp/badge)](https://glama.ai/mcp/servers/@oriancy/apify-eu-b2b-mcp)

Zero-dependency open-source (**MIT**) Node.js **CLI** & **Model Context Protocol (MCP) stdio server** exposing all **6 live Pay-Per-Event Oriancy Apify Actors** directly inside **Claude Desktop, Cursor, Windsurf, Codex, n8n, Make**, and Node.js pipelines.

Zero browser scraping overhead (pure official HTTP registries), zero fixed monthly subscription (strict **Pay-Per-Event** on Apify).

## 6 Live Pay-Per-Event Apify Actors Included

| MCP Tool Name | Apify Actor | Use Case |
| :--- | :--- | :--- |
| `eu_fr_kyb_compliance` | [oriancy/eu-fr-kyb-compliance-mcp](https://apify.com/oriancy/eu-fr-kyb-compliance-mcp) | EC VIES VAT + France INSEE SIREN/SIRET + DILA BODACC insolvency + OpenPeppol |
| `eu_fr_public_tenders` | [oriancy/eu-fr-public-tenders-mcp](https://apify.com/oriancy/eu-fr-public-tenders-mcp) | Live France BOAMP & EU TED public procurement contracts by CPV / keyword |
| `global_eu_sanctions_screening` | [oriancy/global-eu-sanctions-screening-mcp](https://apify.com/oriancy/global-eu-sanctions-screening-mcp) | OFAC SDN, EU Consolidated, UN, UK OFSI & France DG Trésor fuzzy screening |
| `sec_form_d_funding_signals` | [oriancy/sec-form-d-funding-signals-mcp](https://apify.com/oriancy/sec-form-d-funding-signals-mcp) | Real-time US SEC EDGAR Form D private placement funding signals |
| `fr_rge_btp_lead_enricher` | [oriancy/fr-rge-btp-lead-enricher](https://apify.com/oriancy/fr-rge-btp-lead-enricher) | ADEME RGE certified French energy/BTP contractors enriched with SIRET |
| `eu_taric_hs_duty_oracle` | [oriancy/eu-taric-hs-duty-oracle](https://apify.com/oriancy/eu-taric-hs-duty-oracle) | EU TARIC HS/CN customs duty rates & €5/HS parcel surcharge exposure |

## Quick Start (Claude Desktop / Cursor MCP)

```json
{
  "mcpServers": {
    "oriancy-apify-b2b": {
      "command": "node",
      "args": ["/path/to/apify-eu-b2b-mcp/bin/cli.mjs", "--mcp"],
      "env": {
        "APIFY_TOKEN": "apify_api_YOUR_TOKEN"
      }
    }
  }
}
```

## Quick Start (CLI & n8n)

```bash
git clone https://github.com/oriancy/apify-eu-b2b-mcp.git
cd apify-eu-b2b-mcp
npm test

# List all 6 live Actors
node bin/cli.mjs list

# Trigger a live Pay-Per-Event run via Apify API
APIFY_TOKEN=apify_api_... node bin/cli.mjs run sec_form_d_funding_signals '{"daysBack":7,"maxResults":10}'
```

## License

MIT © [Oriancy](https://apify.com/oriancy)