#![forbid(unsafe_code)]

use serde_json::{json, Value};
use std::fmt::Write as _;
use std::io::{self, BufRead, BufReader, ErrorKind, Write};
use std::process::{Command, ExitCode, Stdio};

const HELP_TEXT: &str = r#"apify-eu-b2b-mcp v1.0.0 (MIT) — 6 Live Oriancy Pay-Per-Event Apify Actors
Commands:
  node bin/cli.mjs list
  APIFY_TOKEN=... node bin/cli.mjs run sec_form_d_funding_signals '{"daysBack":7,"maxResults":10}'
  APIFY_TOKEN=... node bin/cli.mjs --mcp   # Start JSON-RPC 2.0 MCP stdio server

Apify Store Profile: https://apify.com/oriancy"#;

#[derive(Debug, Clone)]
pub struct ActorSpec {
    pub key: &'static str,
    pub actor_id: &'static str,
    pub slug: &'static str,
    pub store_url: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub input_schema: Value,
}

pub fn oriancy_apify_actors() -> Vec<ActorSpec> {
    vec![
        ActorSpec {
            key: "eu_fr_kyb_compliance",
            actor_id: "jHCD67eVBrZl2oVfB",
            slug: "oriancy/eu-fr-kyb-compliance-mcp",
            store_url: "https://apify.com/oriancy/eu-fr-kyb-compliance-mcp",
            title: "EU & France KYB Compliance Verification (VIES, INSEE, BODACC, OpenPeppol)",
            description: "Verify European & French companies against EC VIES, INSEE SIREN/SIRET, DILA BODACC insolvency, and OpenPeppol SMP in 1 pay-per-event call.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "vatNumber": {
                        "type": "string",
                        "description": "EU VAT number (e.g. FR81775670417)"
                    },
                    "siren": {
                        "type": "string",
                        "description": "9-digit French SIREN"
                    },
                    "query": {
                        "type": "string",
                        "description": "Company name or identifier"
                    }
                }
            }),
        },
        ActorSpec {
            key: "eu_fr_public_tenders",
            actor_id: "BFXqbAPHOZUSugHdZ",
            slug: "oriancy/eu-fr-public-tenders-mcp",
            store_url: "https://apify.com/oriancy/eu-fr-public-tenders-mcp",
            title: "EU & France Public Procurement Tenders (BOAMP + TED)",
            description: "Search live French BOAMP & European TED public procurement contracts with CPV codes, deadlines, and buyer details.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "keywords": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Tender keywords"
                    },
                    "cpvCodes": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "CPV codes"
                    },
                    "maxResults": {
                        "type": "number",
                        "default": 25
                    }
                }
            }),
        },
        ActorSpec {
            key: "global_eu_sanctions_screening",
            actor_id: "V1sH5XaxA5Bn73zYo",
            slug: "oriancy/global-eu-sanctions-screening-mcp",
            store_url: "https://apify.com/oriancy/global-eu-sanctions-screening-mcp",
            title: "Global & EU Sanctions Screening (OFAC, EU, UN, UK, DG Trésor)",
            description: "Screen entities and individuals against OFAC SDN, EU Consolidated Sanctions, UN, UK OFSI, and France DG Trésor lists with fuzzy scoring.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "names": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Entity or person names to screen"
                    },
                    "threshold": {
                        "type": "number",
                        "default": 0.8
                    }
                },
                "required": ["names"]
            }),
        },
        ActorSpec {
            key: "sec_form_d_funding_signals",
            actor_id: "cURR6H4sinOYRmXsU",
            slug: "oriancy/sec-form-d-funding-signals-mcp",
            store_url: "https://apify.com/oriancy/sec-form-d-funding-signals-mcp",
            title: "SEC EDGAR Form D Private Funding Signals",
            description: "Extract fresh US SEC Form D private placement filings (newly funded startups, raise amounts, executives, industry) via pure HTTP.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "daysBack": {
                        "type": "number",
                        "default": 7
                    },
                    "minOfferingUsd": {
                        "type": "number",
                        "default": 500_000
                    },
                    "maxResults": {
                        "type": "number",
                        "default": 25
                    }
                }
            }),
        },
        ActorSpec {
            key: "fr_rge_btp_lead_enricher",
            actor_id: "9mTq1NqUj624DFqYY",
            slug: "oriancy/fr-rge-btp-lead-enricher",
            store_url: "https://apify.com/oriancy/fr-rge-btp-lead-enricher",
            title: "France ADEME RGE Certified BTP / Energy Contractor Enricher",
            description: "Query certified French RGE energy-renovation contractors (solar, heat pumps, insulation) enriched with official SIRET and domain data.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "department": {
                        "type": "string",
                        "description": "French department code (e.g. 69, 75)"
                    },
                    "qualification": {
                        "type": "string",
                        "description": "RGE qualification filter"
                    },
                    "maxResults": {
                        "type": "number",
                        "default": 25
                    }
                }
            }),
        },
        ActorSpec {
            key: "eu_taric_hs_duty_oracle",
            actor_id: "dCZGjyRqTF0WK0f5J",
            slug: "oriancy/eu-taric-hs-duty-oracle",
            store_url: "https://apify.com/oriancy/eu-taric-hs-duty-oracle",
            title: "EU TARIC HS Code & Customs Duty Oracle",
            description: "Look up EU customs duty rates, HS/CN tariff chapters, and €5/HS parcel surcharge exposure for cross-border e-commerce shipments.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "hsCodes": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "6-to-10-digit HS/CN codes"
                    },
                    "originCountry": {
                        "type": "string",
                        "default": "CN"
                    }
                },
                "required": ["hsCodes"]
            }),
        },
    ]
}

fn find_actor(key: &str) -> Option<ActorSpec> {
    oriancy_apify_actors().into_iter().find(|a| a.key == key)
}

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

impl HttpResponse {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

pub trait HttpClient {
    fn request(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&str>,
        timeout_secs: u64,
    ) -> Result<HttpResponse, String>;
}

pub struct CurlHttpClient;

impl CurlHttpClient {
    fn run_curl(
        program: &str,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&str>,
        timeout_secs: u64,
    ) -> io::Result<std::process::Output> {
        let mut cmd = Command::new(program);
        cmd.arg("--silent")
            .arg("--show-error")
            .arg("--location")
            .arg("--proto")
            .arg("=https,http")
            .arg("--max-time")
            .arg(timeout_secs.to_string())
            .arg("--request")
            .arg(method);

        let has_headers = !headers.is_empty();
        if has_headers {
            // Pass headers over stdin instead of argv to avoid exposing Authorization secrets in ps/cmdline.
            cmd.arg("--header").arg("@-").stdin(Stdio::piped());
        } else {
            cmd.stdin(Stdio::null());
        }

        if let Some(payload) = body {
            cmd.arg("--data-raw").arg(payload);
        }

        cmd.arg("-w")
            .arg("\n%{http_code}")
            .arg("--")
            .arg(url)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd.spawn()?;
        if has_headers {
            if let Some(mut stdin) = child.stdin.take() {
                for (k, v) in headers {
                    let clean_k = k.replace(['\r', '\n'], "");
                    let clean_v = v.replace(['\r', '\n'], "");
                    if let Err(err) = writeln!(stdin, "{clean_k}: {clean_v}") {
                        if err.kind() != ErrorKind::BrokenPipe {
                            return Err(err);
                        }
                        break;
                    }
                }
            }
        }
        child.wait_with_output()
    }
}

impl HttpClient for CurlHttpClient {
    fn request(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&str>,
        timeout_secs: u64,
    ) -> Result<HttpResponse, String> {
        let output = match Self::run_curl("curl", method, url, headers, body, timeout_secs) {
            Ok(out) => out,
            Err(err) if err.kind() == ErrorKind::NotFound => {
                Self::run_curl("/usr/bin/curl", method, url, headers, body, timeout_secs)
                    .map_err(|e| format!("failed to execute curl: {e}"))?
            }
            Err(err) => return Err(format!("failed to execute curl: {err}")),
        };

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(if stderr.is_empty() {
                format!("curl exited with status {}", output.status)
            } else {
                stderr
            });
        }

        let raw = String::from_utf8_lossy(&output.stdout);
        let (resp_body, code_str) = raw
            .rsplit_once('\n')
            .ok_or_else(|| "unexpected curl output without HTTP status".to_string())?;
        let status = code_str
            .trim()
            .parse::<u16>()
            .map_err(|e| format!("invalid HTTP status code '{code_str}': {e}"))?;

        Ok(HttpResponse {
            status,
            body: resp_body.to_string(),
        })
    }
}

fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric()
            || matches!(b, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')')
        {
            out.push(char::from(b));
        } else {
            let _ = write!(&mut out, "%{b:02X}");
        }
    }
    out
}

fn js_display_opt(val: Option<&Value>) -> String {
    match val {
        None => "undefined".to_string(),
        Some(Value::Null) => "null".to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(other) => other.to_string(),
    }
}

pub fn build_actor_run_url(slug: &str) -> String {
    let actor_path = encode_uri_component(&slug.replace('/', "~"));
    format!("https://api.apify.com/v2/acts/{actor_path}/run-sync-get-dataset-items")
}

pub fn redact_token(input: &str, token: &str) -> String {
    let trimmed = token.trim();
    if token.is_empty() && trimmed.is_empty() {
        return input.to_string();
    }
    let mut candidates = Vec::with_capacity(4);
    for cand in [
        token.to_string(),
        trimmed.to_string(),
        encode_uri_component(token),
        encode_uri_component(trimmed),
    ] {
        if !cand.is_empty() && !candidates.contains(&cand) {
            candidates.push(cand);
        }
    }
    candidates.sort_by(|a, b| b.len().cmp(&a.len()));
    let mut out = input.to_string();
    for cand in candidates {
        out = out.replace(&cand, "[REDACTED]");
    }
    out
}

pub fn run_oriancy_apify_actor(
    tool_key: &str,
    input: &Value,
    token: Option<&str>,
    client: &dyn HttpClient,
) -> Result<Value, String> {
    let spec = find_actor(tool_key)
        .ok_or_else(|| format!("Unknown Oriancy Apify actor key: {tool_key}"))?;

    let raw_tok = token.unwrap_or("");
    let trimmed_tok = raw_tok.trim();
    if trimmed_tok.is_empty() {
        return Ok(json!({
            "ok": false,
            "error": "APIFY_TOKEN_REQUIRED",
            "message": format!(
                "Set APIFY_TOKEN env var to run {} directly, or test it in browser at {}",
                spec.slug, spec.store_url
            ),
            "actor": spec.slug,
            "storeUrl": spec.store_url,
        }));
    }
    if trimmed_tok.contains('\r') || trimmed_tok.contains('\n') {
        return Ok(json!({
            "ok": false,
            "error": "INVALID_APIFY_TOKEN",
            "message": "APIFY_TOKEN must not contain newline characters",
            "actor": spec.slug,
            "storeUrl": spec.store_url,
        }));
    }

    let url = build_actor_run_url(spec.slug);
    let body = serde_json::to_string(input).map_err(|e| e.to_string())?;
    let auth_header = format!("Bearer {trimmed_tok}");
    let headers = [
        ("Content-Type", "application/json"),
        ("Authorization", auth_header.as_str()),
    ];

    let res = client
        .request("POST", &url, &headers, Some(&body), 90)
        .map_err(|err| redact_token(&err, raw_tok))?;
    if !res.ok() {
        let sanitized = redact_token(&res.body, raw_tok);
        let preview: String = sanitized.chars().take(400).collect();
        return Ok(json!({
            "ok": false,
            "status": res.status,
            "actor": spec.slug,
            "storeUrl": spec.store_url,
            "error": preview,
        }));
    }

    let items: Value = serde_json::from_str(&res.body)
        .unwrap_or_else(|_| json!([{ "raw": res.body }]));
    let count = items.as_array().map_or(1, Vec::len);

    Ok(json!({
        "ok": true,
        "actor": spec.slug,
        "storeUrl": spec.store_url,
        "count": count,
        "items": items,
    }))
}

pub fn mcp_tools() -> Value {
    let tools: Vec<Value> = oriancy_apify_actors()
        .into_iter()
        .map(|spec| {
            json!({
                "name": spec.key,
                "description": format!("{} (Apify Store: {})", spec.description, spec.store_url),
                "inputSchema": spec.input_schema,
            })
        })
        .collect();
    Value::Array(tools)
}

pub fn list_actors_summary() -> Value {
    let items: Vec<Value> = oriancy_apify_actors()
        .into_iter()
        .map(|spec| {
            json!({
                "key": spec.key,
                "slug": spec.slug,
                "storeUrl": spec.store_url,
                "title": spec.title,
            })
        })
        .collect();
    Value::Array(items)
}

pub fn handle_mcp_request(
    req: &Value,
    token: Option<&str>,
    client: &dyn HttpClient,
) -> Result<Option<Value>, String> {
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let method_val = req.get("method");
    let method = method_val.and_then(Value::as_str);

    match method {
        Some("initialize") => Ok(Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "apify-eu-b2b-mcp",
                    "version": "1.0.0"
                }
            }
        }))),
        Some("notifications/initialized") => Ok(None),
        Some("tools/list") => Ok(Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": { "tools": mcp_tools() }
        }))),
        Some("tools/call") => {
            let params = req.get("params");
            let name_val = params.and_then(|p| p.get("name"));
            let name_str = name_val.and_then(Value::as_str);

            let Some(name) = name_str.filter(|n| find_actor(n).is_some()) else {
                return Ok(Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": {
                        "code": -32601,
                        "message": format!("Unknown tool: {}", js_display_opt(name_val))
                    }
                })));
            };

            let empty_obj = json!({});
            let args = params
                .and_then(|p| p.get("arguments"))
                .filter(|v| !v.is_null())
                .unwrap_or(&empty_obj);

            let data = run_oriancy_apify_actor(name, args, token, client)?;
            let text = serde_json::to_string_pretty(&data).unwrap_or_default();
            Ok(Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "content": [{ "type": "text", "text": text }]
                }
            })))
        }
        _ => Ok(Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": -32601,
                "message": format!("Method not found: {}", js_display_opt(method_val))
            }
        }))),
    }
}

fn start_mcp_stdio_server(client: &dyn HttpClient) {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let reader = BufReader::new(stdin.lock());

    for line in reader.lines() {
        let Ok(raw_line) = line else { break };
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let env_token = std::env::var("APIFY_TOKEN").ok();
        let parsed = serde_json::from_str::<Value>(trimmed).map_err(|e| e.to_string());
        let outcome = parsed.and_then(|req| handle_mcp_request(&req, env_token.as_deref(), client));
        match outcome {
            Ok(Some(res)) => {
                if let Ok(serialized) = serde_json::to_string(&res) {
                    let _ = writeln!(out, "{serialized}");
                    let _ = out.flush();
                }
            }
            Ok(None) => {}
            Err(err) => {
                let safe_err = env_token
                    .as_deref()
                    .map_or_else(|| err.clone(), |tok| redact_token(&err, tok));
                let err_resp = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": {
                        "code": -32700,
                        "message": safe_err
                    }
                });
                if let Ok(serialized) = serde_json::to_string(&err_resp) {
                    let _ = writeln!(out, "{serialized}");
                    let _ = out.flush();
                }
            }
        }
    }
}

fn print_pretty_json(val: &Value) {
    if let Ok(s) = serde_json::to_string_pretty(val) {
        println!("{s}");
    }
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let client = CurlHttpClient;

    if argv.iter().any(|a| a == "--mcp") || argv.first().map(String::as_str) == Some("mcp") {
        start_mcp_stdio_server(&client);
        return ExitCode::SUCCESS;
    }

    match argv.first().map(String::as_str) {
        Some("list") => {
            print_pretty_json(&list_actors_summary());
            ExitCode::SUCCESS
        }
        Some("run") if argv.len() >= 2 => {
            let input_json: Value = match argv.get(2) {
                Some(raw) => match serde_json::from_str(raw) {
                    Ok(v) => v,
                    Err(err) => {
                        eprintln!("Invalid JSON input: {err}");
                        return ExitCode::FAILURE;
                    }
                },
                None => json!({}),
            };
            let env_token = std::env::var("APIFY_TOKEN").ok();
            match run_oriancy_apify_actor(&argv[1], &input_json, env_token.as_deref(), &client) {
                Ok(res) => {
                    print_pretty_json(&res);
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    let safe_err = env_token
                        .as_deref()
                        .map_or_else(|| err.clone(), |tok| redact_token(&err, tok));
                    eprintln!("Error: {safe_err}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            println!("{HELP_TEXT}");
            ExitCode::SUCCESS
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct MockHttp<F>(F);

    impl<F> HttpClient for MockHttp<F>
    where
        F: Fn(&str, &str, &[(&str, &str)], Option<&str>) -> Result<HttpResponse, String>,
    {
        fn request(
            &self,
            method: &str,
            url: &str,
            headers: &[(&str, &str)],
            body: Option<&str>,
            _timeout_secs: u64,
        ) -> Result<HttpResponse, String> {
            (self.0)(method, url, headers, body)
        }
    }

    #[test]
    fn catalog_exposes_all_six_actors_with_valid_store_urls() {
        let actors = oriancy_apify_actors();
        assert_eq!(actors.len(), 6);
        for spec in &actors {
            assert!(!spec.actor_id.is_empty());
            assert!(spec.slug.starts_with("oriancy/"));
            assert!(spec.store_url.starts_with("https://apify.com/oriancy/"));
        }
    }

    #[test]
    fn run_actor_fails_gracefully_without_token_and_never_hits_network() {
        let noop = MockHttp(
            |_: &str, _: &str, _: &[(&str, &str)], _: Option<&str>| {
                unreachable!("must not hit network without a valid token")
            },
        );
        for bad in [None, Some(""), Some("   "), Some("\t\n")] {
            let missing = run_oriancy_apify_actor("sec_form_d_funding_signals", &json!({}), bad, &noop)
                .expect("graceful missing token result");
            assert_eq!(missing["ok"], false);
            assert_eq!(missing["error"], "APIFY_TOKEN_REQUIRED");
        }

        let injected = "apify_secret_line1\nX-Injected: evil";
        let invalid = run_oriancy_apify_actor(
            "sec_form_d_funding_signals",
            &json!({}),
            Some(injected),
            &noop,
        )
        .expect("graceful invalid token result");
        assert_eq!(invalid["ok"], false);
        assert_eq!(invalid["error"], "INVALID_APIFY_TOKEN");
        assert!(!invalid.to_string().contains("apify_secret_line1"));
    }

    #[test]
    fn run_actor_sends_bearer_header_and_no_token_in_url() {
        let secret_token = "test_apify_secret+Token/123";
        let encoded_token = encode_uri_component(secret_token);
        let captured_url = RefCell::new(String::new());
        let captured_headers: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());

        let client = MockHttp(
            |method: &str, url: &str, headers: &[(&str, &str)], _body: Option<&str>| {
                assert_eq!(method, "POST");
                *captured_url.borrow_mut() = url.to_string();
                *captured_headers.borrow_mut() = headers
                    .iter()
                    .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                    .collect();
                Ok(HttpResponse {
                    status: 200,
                    body: r#"[{"issuer":"Acme AI Inc","amountUsd":5000000}]"#.to_string(),
                })
            },
        );
        let padded_token = format!("  {secret_token}  ");
        let ok_res = run_oriancy_apify_actor(
            "sec_form_d_funding_signals",
            &json!({"daysBack": 3}),
            Some(&padded_token),
            &client,
        )
        .expect("successful actor run");
        assert_eq!(ok_res["ok"], true);
        assert_eq!(ok_res["count"], 1);

        let url = captured_url.borrow();
        assert_eq!(
            url.as_str(),
            build_actor_run_url("oriancy/sec-form-d-funding-signals-mcp")
        );
        assert_eq!(
            url.as_str(),
            "https://api.apify.com/v2/acts/oriancy~sec-form-d-funding-signals-mcp/run-sync-get-dataset-items"
        );
        assert!(!url.contains('?'));
        assert!(!url.contains("token"));
        assert!(!url.contains(secret_token));
        assert!(!url.contains(&encoded_token));

        let headers = captured_headers.borrow();
        assert!(headers
            .iter()
            .any(|(k, v)| k == "Content-Type" && v == "application/json"));
        assert!(headers
            .iter()
            .any(|(k, v)| k == "Authorization" && v == &format!("Bearer {secret_token}")));
    }

    #[test]
    fn run_actor_redacts_token_from_upstream_and_transport_errors() {
        let secret_token = "test_apify_leak+42/xyz";
        let encoded_token = encode_uri_component(secret_token);

        let err_client = MockHttp(
            |_: &str, _: &str, _: &[(&str, &str)], _: Option<&str>| {
                Ok(HttpResponse {
                    status: 401,
                    body: format!(
                        "Upstream auth rejected Bearer {secret_token} encoded {encoded_token}"
                    ),
                })
            },
        );
        let err_res = run_oriancy_apify_actor(
            "sec_form_d_funding_signals",
            &json!({}),
            Some(secret_token),
            &err_client,
        )
        .expect("structured error response");
        assert_eq!(err_res["ok"], false);
        assert_eq!(err_res["status"], 401);
        let err_msg = err_res["error"].as_str().expect("error string");
        assert!(err_msg.contains("[REDACTED]"));
        assert!(!err_msg.contains(secret_token));
        assert!(!err_msg.contains(&encoded_token));

        // Boundary case: token straddles the 400-char preview truncation offset
        let boundary_client = MockHttp(
            |_: &str, _: &str, _: &[(&str, &str)], _: Option<&str>| {
                Ok(HttpResponse {
                    status: 500,
                    body: format!("{}{}trailing", "x".repeat(395), secret_token),
                })
            },
        );
        let boundary_res = run_oriancy_apify_actor(
            "sec_form_d_funding_signals",
            &json!({}),
            Some(secret_token),
            &boundary_client,
        )
        .expect("structured boundary error response");
        let boundary_msg = boundary_res["error"].as_str().expect("error string");
        assert_eq!(boundary_msg.chars().count(), 400);
        assert!(!boundary_msg.contains("test_apify_"));

        // Transport error containing secret
        let transport_err_client = MockHttp(
            |_: &str, _: &str, _: &[(&str, &str)], _: Option<&str>| {
                Err(format!(
                    "curl failed for Bearer {secret_token} ({encoded_token})"
                ))
            },
        );
        let transport_err = run_oriancy_apify_actor(
            "sec_form_d_funding_signals",
            &json!({}),
            Some(secret_token),
            &transport_err_client,
        )
        .expect_err("transport error");
        assert!(transport_err.contains("[REDACTED]"));
        assert!(!transport_err.contains(secret_token));
        assert!(!transport_err.contains(&encoded_token));

        assert_eq!(redact_token("clean message", ""), "clean message");
    }

    #[test]
    fn mcp_handler_exposes_six_tools_passes_bearer_and_redacts_errors() {
        let secret_token = "test_apify_mcp_999";
        let seen_url = RefCell::new(String::new());
        let seen_auth = RefCell::new(String::new());
        let client = MockHttp(
            |_: &str, url: &str, headers: &[(&str, &str)], _: Option<&str>| {
                *seen_url.borrow_mut() = url.to_string();
                if let Some((_, val)) = headers.iter().find(|(k, _)| *k == "Authorization") {
                    *seen_auth.borrow_mut() = (*val).to_string();
                }
                Ok(HttpResponse {
                    status: 200,
                    body: r#"[{"match":false,"score":0}]"#.to_string(),
                })
            },
        );

        let init = handle_mcp_request(
            &json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"}),
            None,
            &client,
        )
        .expect("ok")
        .expect("response");
        assert_eq!(init["result"]["serverInfo"]["name"], "apify-eu-b2b-mcp");

        let notif = handle_mcp_request(
            &json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            None,
            &client,
        )
        .expect("ok");
        assert!(notif.is_none());

        let list = handle_mcp_request(
            &json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
            None,
            &client,
        )
        .expect("ok")
        .expect("response");
        assert_eq!(list["result"]["tools"].as_array().map(Vec::len), Some(6));
        assert_eq!(mcp_tools().as_array().map(Vec::len), Some(6));

        let call = handle_mcp_request(
            &json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {
                    "name": "global_eu_sanctions_screening",
                    "arguments": { "names": ["Acme SAS"] }
                }
            }),
            Some(secret_token),
            &client,
        )
        .expect("ok")
        .expect("response");
        let text = call["result"]["content"][0]["text"]
            .as_str()
            .expect("content text");
        let parsed: Value = serde_json::from_str(text).expect("valid json");
        assert_eq!(parsed["ok"], true);
        assert_eq!(parsed["actor"], "oriancy/global-eu-sanctions-screening-mcp");
        assert!(!seen_url.borrow().contains("token"));
        assert_eq!(seen_auth.borrow().as_str(), format!("Bearer {secret_token}"));

        let err_client = MockHttp(
            |_: &str, _: &str, _: &[(&str, &str)], _: Option<&str>| {
                Ok(HttpResponse {
                    status: 403,
                    body: format!("Forbidden for {secret_token}"),
                })
            },
        );
        let err_call = handle_mcp_request(
            &json!({
                "jsonrpc": "2.0",
                "id": 30,
                "method": "tools/call",
                "params": {
                    "name": "global_eu_sanctions_screening",
                    "arguments": { "names": ["Acme SAS"] }
                }
            }),
            Some(secret_token),
            &err_client,
        )
        .expect("ok")
        .expect("response");
        let err_text = err_call["result"]["content"][0]["text"]
            .as_str()
            .expect("error content text");
        assert!(err_text.contains("[REDACTED]"));
        assert!(!err_text.contains(secret_token));

        let unknown_tool = handle_mcp_request(
            &json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "tools/call",
                "params": { "name": "missing_actor", "arguments": {} }
            }),
            None,
            &client,
        )
        .expect("ok")
        .expect("response");
        assert_eq!(unknown_tool["error"]["code"], -32601);
        assert_eq!(
            unknown_tool["error"]["message"],
            "Unknown tool: missing_actor"
        );

        let unknown_method = handle_mcp_request(
            &json!({"jsonrpc": "2.0", "id": 5, "method": "ping/unknown"}),
            None,
            &client,
        )
        .expect("ok")
        .expect("response");
        assert_eq!(unknown_method["error"]["code"], -32601);
        assert_eq!(
            unknown_method["error"]["message"],
            "Method not found: ping/unknown"
        );
    }

    #[test]
    fn curl_http_client_sends_bearer_header_via_stdin_over_loopback() {
        use std::io::Read;
        use std::net::TcpListener;
        use std::thread;
        use std::time::Duration;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().expect("local addr");

        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).expect("read request");
            let raw_req = String::from_utf8_lossy(&buf[..n]).to_string();
            let body = r#"[{"ok":true}]"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(resp.as_bytes()).expect("write response");
            raw_req
        });

        let secret = "test_apify_loopback_777";
        let auth = format!("Bearer {secret}");
        let url = format!("http://{addr}/v2/acts/oriancy~test/run-sync-get-dataset-items");
        let resp = CurlHttpClient
            .request(
                "POST",
                &url,
                &[
                    ("Content-Type", "application/json"),
                    ("Authorization", auth.as_str()),
                ],
                Some(r#"{"daysBack":1}"#),
                5,
            )
            .expect("curl loopback request");

        let raw_req = server.join().expect("server thread");
        assert_eq!(resp.status, 200);
        assert_eq!(resp.body, r#"[{"ok":true}]"#);
        let first_line = raw_req.lines().next().unwrap_or("");
        assert_eq!(
            first_line,
            "POST /v2/acts/oriancy~test/run-sync-get-dataset-items HTTP/1.1"
        );
        let lower = raw_req.to_ascii_lowercase();
        assert!(lower.contains(&format!("authorization: bearer {}", secret.to_ascii_lowercase())));
        assert!(lower.contains("content-type: application/json"));
    }
}
