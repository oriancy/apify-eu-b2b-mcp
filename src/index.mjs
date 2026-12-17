export const ORIANCY_APIFY_ACTORS = Object.freeze({
  eu_fr_kyb_compliance: {
    actorId: "jHCD67eVBrZl2oVfB",
    slug: "oriancy/eu-fr-kyb-compliance-mcp",
    storeUrl: "https://apify.com/oriancy/eu-fr-kyb-compliance-mcp",
    title: "EU & France KYB Compliance Verification (VIES, INSEE, BODACC, OpenPeppol)",
    description: "Verify European & French companies against EC VIES, INSEE SIREN/SIRET, DILA BODACC insolvency, and OpenPeppol SMP in 1 pay-per-event call.",
    inputSchema: {
      type: "object",
      properties: {
        vatNumber: { type: "string", description: "EU VAT number (e.g. FR81775670417)" },
        siren: { type: "string", description: "9-digit French SIREN" },
        query: { type: "string", description: "Company name or identifier" },
      },
    },
  },
  eu_fr_public_tenders: {
    actorId: "BFXqbAPHOZUSugHdZ",
    slug: "oriancy/eu-fr-public-tenders-mcp",
    storeUrl: "https://apify.com/oriancy/eu-fr-public-tenders-mcp",
    title: "EU & France Public Procurement Tenders (BOAMP + TED)",
    description: "Search live French BOAMP & European TED public procurement contracts with CPV codes, deadlines, and buyer details.",
    inputSchema: {
      type: "object",
      properties: {
        keywords: { type: "array", items: { type: "string" }, description: "Tender keywords" },
        cpvCodes: { type: "array", items: { type: "string" }, description: "CPV codes" },
        maxResults: { type: "number", default: 25 },
      },
    },
  },
  global_eu_sanctions_screening: {
    actorId: "V1sH5XaxA5Bn73zYo",
    slug: "oriancy/global-eu-sanctions-screening-mcp",
    storeUrl: "https://apify.com/oriancy/global-eu-sanctions-screening-mcp",
    title: "Global & EU Sanctions Screening (OFAC, EU, UN, UK, DG Trésor)",
    description: "Screen entities and individuals against OFAC SDN, EU Consolidated Sanctions, UN, UK OFSI, and France DG Trésor lists with fuzzy scoring.",
    inputSchema: {
      type: "object",
      properties: {
        names: { type: "array", items: { type: "string" }, description: "Entity or person names to screen" },
        threshold: { type: "number", default: 0.8 },
      },
      required: ["names"],
    },
  },
  sec_form_d_funding_signals: {
    actorId: "cURR6H4sinOYRmXsU",
    slug: "oriancy/sec-form-d-funding-signals-mcp",
    storeUrl: "https://apify.com/oriancy/sec-form-d-funding-signals-mcp",
    title: "SEC EDGAR Form D Private Funding Signals",
    description: "Extract fresh US SEC Form D private placement filings (newly funded startups, raise amounts, executives, industry) via pure HTTP.",
    inputSchema: {
      type: "object",
      properties: {
        daysBack: { type: "number", default: 7 },
        minOfferingUsd: { type: "number", default: 500000 },
        maxResults: { type: "number", default: 25 },
      },
    },
  },
  fr_rge_btp_lead_enricher: {
    actorId: "9mTq1NqUj624DFqYY",
    slug: "oriancy/fr-rge-btp-lead-enricher",
    storeUrl: "https://apify.com/oriancy/fr-rge-btp-lead-enricher",
    title: "France ADEME RGE Certified BTP / Energy Contractor Enricher",
    description: "Query certified French RGE energy-renovation contractors (solar, heat pumps, insulation) enriched with official SIRET and domain data.",
    inputSchema: {
      type: "object",
      properties: {
        department: { type: "string", description: "French department code (e.g. 69, 75)" },
        qualification: { type: "string", description: "RGE qualification filter" },
        maxResults: { type: "number", default: 25 },
      },
    },
  },
  eu_taric_hs_duty_oracle: {
    actorId: "dCZGjyRqTF0WK0f5J",
    slug: "oriancy/eu-taric-hs-duty-oracle",
    storeUrl: "https://apify.com/oriancy/eu-taric-hs-duty-oracle",
    title: "EU TARIC HS Code & Customs Duty Oracle",
    description: "Look up EU customs duty rates, HS/CN tariff chapters, and €5/HS parcel surcharge exposure for cross-border e-commerce shipments.",
    inputSchema: {
      type: "object",
      properties: {
        hsCodes: { type: "array", items: { type: "string" }, description: "6-to-10-digit HS/CN codes" },
        originCountry: { type: "string", default: "CN" },
      },
      required: ["hsCodes"],
    },
  },
});

export function buildActorRunUrl(slug) {
  return `https://api.apify.com/v2/acts/${encodeURIComponent(slug.replace("/", "~"))}/run-sync-get-dataset-items`;
}

export function redactToken(text, token) {
  const str = String(text ?? "");
  if (typeof token !== "string") return str;
  const trimmed = token.trim();
  const candidates = [
    ...new Set(
      [
        token,
        trimmed,
        encodeURIComponent(token),
        encodeURIComponent(trimmed),
      ].filter(Boolean)
    ),
  ].sort((a, b) => b.length - a.length);
  let out = str;
  for (const candidate of candidates) {
    out = out.split(candidate).join("[REDACTED]");
  }
  return out;
}

export async function runOriancyApifyActor(toolKey, input = {}, { token = process.env.APIFY_TOKEN, fetchImpl = fetch } = {}) {
  const spec = ORIANCY_APIFY_ACTORS[toolKey];
  if (!spec) throw new Error(`Unknown Oriancy Apify actor key: ${toolKey}`);
  const rawToken = typeof token === "string" ? token : "";
  const trimmedToken = rawToken.trim();
  if (!trimmedToken) {
    return {
      ok: false,
      error: "APIFY_TOKEN_REQUIRED",
      message: `Set APIFY_TOKEN env var to run ${spec.slug} directly, or test it in browser at ${spec.storeUrl}`,
      actor: spec.slug,
      storeUrl: spec.storeUrl,
    };
  }
  if (/[\r\n]/.test(trimmedToken)) {
    return {
      ok: false,
      error: "INVALID_APIFY_TOKEN",
      message: "APIFY_TOKEN must not contain newline characters",
      actor: spec.slug,
      storeUrl: spec.storeUrl,
    };
  }
  const url = buildActorRunUrl(spec.slug);
  let res;
  let text;
  try {
    res = await fetchImpl(url, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Authorization: `Bearer ${trimmedToken}`,
      },
      body: JSON.stringify(input),
      signal: AbortSignal.timeout(90_000),
    });
    text = await res.text();
  } catch (err) {
    throw new Error(redactToken(err?.message || String(err), rawToken));
  }
  if (!res.ok) {
    return {
      ok: false,
      status: res.status,
      actor: spec.slug,
      storeUrl: spec.storeUrl,
      error: redactToken(text, rawToken).slice(0, 400),
    };
  }
  let items = [];
  try { items = JSON.parse(text); } catch { items = [{ raw: text }]; }
  return { ok: true, actor: spec.slug, storeUrl: spec.storeUrl, count: Array.isArray(items) ? items.length : 1, items };
}
