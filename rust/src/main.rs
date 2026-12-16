#![forbid(unsafe_code)]

use serde_json::{json, Value};
use std::fmt::Write as _;
use std::io::{self, BufRead, BufReader, ErrorKind, Write};
use std::process::{Command, ExitCode};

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

        for (k, v) in headers {
            cmd.arg("--header").arg(format!("{k}: {v}"));
        }

        if let Some(payload) = body {
            cmd.arg("--data-raw").arg(payload);
        }

        cmd.arg("-w").arg("\n%{http_code}").arg("--").arg(url);
        cmd.output()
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

pub fn run_oriancy_apify_actor(
    tool_key: &str,
    input: &Value,
    token: Option<&str>,
    client: &dyn HttpClient,
) -> Result<Value, String> {
    let spec = find_actor(tool_key)
        .ok_or_else(|| format!("Unknown Oriancy Apify actor key: {tool_key}"))?;

    let token_val = token.filter(|t| !t.is_empty());
    let Some(tok) = token_val else {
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
    };

    let actor_path = encode_uri_component(&spec.slug.replace('/', "~"));
    let url = format!(
        "https://api.apify.com/v2/acts/{actor_path}/run-sync-get-dataset-items?token={}",
        encode_uri_component(tok)
    );
    let body = serde_json::to_string(input).map_err(|e| e.to_string())?;
    let headers = [("Content-Type", "application/json")];

    let res = client.request("POST", &url, &headers, Some(&body), 90)?;
    if !res.ok() {
        let preview: String = res.body.chars().take(400).collect();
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
                let err_resp = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": {
                        "code": -32700,
                        "message": err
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
                    eprintln!("Error: {err}");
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
        F: Fn(&str, &str, Option<&str>) -> Result<HttpResponse, String>,
    {
        fn request(
            &self,
            method: &str,
            url: &str,
            _headers: &[(&str, &str)],
            body: Option<&str>,
            _timeout_secs: u64,
        ) -> Result<HttpResponse, String> {
            (self.0)(method, url, body)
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
    fn run_actor_fails_gracefully_without_token_and_posts_with_token() {
        let noop = MockHttp(|_: &str, _: &str, _: Option<&str>| unreachable!("must not hit network without token"));
        let missing = run_oriancy_apify_actor("sec_form_d_funding_signals", &json!({}), Some(""), &noop)
            .expect("graceful missing token result");
        assert_eq!(missing["ok"], false);
        assert_eq!(missing["error"], "APIFY_TOKEN_REQUIRED");

        let captured_url = RefCell::new(String::new());
        let client = MockHttp(|method: &str, url: &str, _body: Option<&str>| {
            assert_eq!(method, "POST");
            *captured_url.borrow_mut() = url.to_string();
            Ok(HttpResponse {
                status: 200,
                body: r#"[{"issuer":"Acme AI Inc","amountUsd":5000000}]"#.to_string(),
            })
        });
        let ok_res = run_oriancy_apify_actor(
            "sec_form_d_funding_signals",
            &json!({"daysBack": 3}),
            Some("apify_test_tok"),
            &client,
        )
        .expect("successful actor run");
        assert_eq!(ok_res["ok"], true);
        assert_eq!(ok_res["count"], 1);
        assert!(captured_url
            .borrow()
            .contains("oriancy~sec-form-d-funding-signals-mcp/run-sync-get-dataset-items"));
    }

    #[test]
    fn mcp_handler_exposes_six_tools_and_executes_tools_call() {
        let client = MockHttp(|_: &str, _: &str, _: Option<&str>| {
            Ok(HttpResponse {
                status: 200,
                body: r#"[{"match":false,"score":0}]"#.to_string(),
            })
        });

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
            Some("tok"),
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
}
