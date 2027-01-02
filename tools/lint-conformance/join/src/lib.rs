//! Conformance pack for a full inventory and an incremental join.
use std::collections::{BTreeMap, BTreeSet};
use serde_json::{Value, json};
use whippy_lint_api::{Baseline, Contract, Descriptor, Finding, Fix, Request, Scope, Status};

const REQUIRED: u64 = 2 | 32;

fn id(index: u32) -> &'static str {
    match index {
        0 => "fixture_join::full",
        1 => "fixture_join::incremental",
        2 => "fixture_join::second",
        _ => "fixture_join::targets",
    }
}

fn describe(index: u32) -> Descriptor {
    Descriptor {
        major: 1,
        minor: 1,
        required: REQUIRED | if index == 3 { 128 } else { 0 },
        rules: 4,
        rule: id(index).into(),
        schema: 2,
    }
}

fn contract(index: u32) -> Contract {
    Contract {
        id: id(index).into(),
        scope: Scope::Workspace,
        baseline: Baseline::Eligible,
        schema: 2,
        required: REQUIRED | if index == 3 { 128 } else { 0 },
        inputs: match index {
            0 | 3 => "sources",
            1 => "sources,facts.v1",
            _ => "sources,facts.v2",
        }
        .into(),
        groups: "fixture_join::style".into(),
    }
}

fn payload(message: &Value) -> Finding {
    Finding {
        start: 0,
        end: 0,
        message: message.to_string(),
        replacement: String::new(),
        fix: Fix::None,
    }
}

// Deliberately simple fixture language in Rust comments, one marker per file.
fn extract(source: &str) -> String {
    source
        .lines()
        .find_map(|line| line.strip_prefix("// "))
        .unwrap_or("")
        .to_owned()
}

fn evaluate(records: &BTreeMap<&str, String>) -> Vec<Finding> {
    let defined: BTreeSet<_> = records
        .values()
        .filter_map(|r| r.strip_prefix("def "))
        .collect();
    records
        .iter()
        .filter_map(|(path, record)| {
            let name = record.strip_prefix("use ")?;
            if defined.contains(name) {
                return None;
            }
            Some(payload(
                &json!({"path":path,"start":0u32,"end":2u32,"message":format!("missing {name}")}),
            ))
        })
        .collect()
}

fn scan(request: Request<'_>) -> Result<Vec<Finding>, Status> {
    let input: Value =
        serde_json::from_str(request.facts.as_str()).map_err(|_cause| Status::Invalid)?;
    let action = input
        .get("action")
        .and_then(Value::as_str)
        .ok_or(Status::Invalid)?;
    let options = request.options.as_str();
    match action {
        "extract" => {
            if options == "cancel" && request.path.as_str().ends_with("z.rs") {
                return Ok(vec![payload(&json!({"status":"cancelled"}))]);
            }
            if options == "missing" {
                return Ok(Vec::new());
            }
            let version = if options == "version" {
                99
            } else {
                request.rule
            };
            let data = extract(request.source.as_str()).into_bytes();
            Ok(vec![payload(
                &json!({"status":"ready","version":version,"data":data}),
            )])
        },
        "full" => {
            if options == "no_fallback" {
                return Err(Status::Unsupported);
            }
            let sources = input
                .get("sources")
                .and_then(Value::as_object)
                .ok_or(Status::Invalid)?;
            let records = sources
                .iter()
                .map(|(path, value)| {
                    Ok((
                        path.as_str(),
                        extract(value.as_str().ok_or(Status::Invalid)?),
                    ))
                })
                .collect::<Result<_, Status>>()?;
            Ok(evaluate(&records))
        },
        "join" => {
            if matches!(options, "decline" | "no_fallback") {
                return Err(Status::Unsupported);
            }
            if options == "invalid" {
                return Ok(vec![
                    payload(
                        &json!({"path":"src/a.rs","start":0u32,"end":2u32,"message":"partial"}),
                    ),
                    payload(
                        &json!({"path":"../outside.rs","start":0u32,"end":2u32,"message":"invalid"}),
                    ),
                ]);
            }
            if input.get("version").and_then(Value::as_u64) != Some(u64::from(request.rule)) {
                return Err(Status::Invalid);
            }
            let facts: BTreeMap<String, Vec<u8>> =
                serde_json::from_value(input.get("facts").ok_or(Status::Invalid)?.clone())
                    .map_err(|_cause| Status::Invalid)?;
            let records = facts
                .iter()
                .map(|(path, bytes)| {
                    let value = std::str::from_utf8(bytes).map_err(|_cause| Status::Invalid)?;
                    Ok((path.as_str(), value.to_owned()))
                })
                .collect::<Result<_, Status>>()?;
            Ok(evaluate(&records))
        },
        _ => Err(Status::Unsupported),
    }
}

whippy_lint_api::export_lints!(describe, scan);
whippy_lint_api::export_contract!(contract);

mod targets;
whippy_lint_api::export_target_lints!(targets::scan);
