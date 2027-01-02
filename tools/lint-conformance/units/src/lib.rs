use whippy_lint_api::{Baseline, Contract, Descriptor, Finding, Request, Scope, Status};
use std::path::{Component, Path};

const REQUIRED: u64 = 18;

fn id(index: u32) -> &'static str {
    if index == 0 {
        "fixture_units::crate_sources"
    } else {
        "fixture_units::graph"
    }
}

fn describe(index: u32) -> Descriptor {
    Descriptor {
        major: 1,
        minor: 1,
        required: REQUIRED,
        rules: 2,
        rule: id(index).into(),
        schema: 2,
    }
}

fn contract(index: u32) -> Contract {
    Contract {
        id: id(index).into(),
        scope: if index == 0 {
            Scope::Crate
        } else {
            Scope::Manifest
        },
        baseline: Baseline::Eligible,
        schema: 2,
        required: REQUIRED,
        inputs: if index == 0 {
            "path,source,graph,sources".into()
        } else {
            "path,source,graph".into()
        },
        groups: id(index).into(),
    }
}

fn valid_anchor(request: &Request<'_>) -> Result<(), Status> {
    if request.path.as_str().is_empty()
        || !request.path.as_str().is_ascii()
        || request.source.as_str().is_empty()
        || !request.source.as_str().is_ascii()
    {
        return Err(Status::Invalid);
    }
    Ok(())
}

fn relative_source_path(path: &str) -> bool {
    !path.is_empty()
        && Path::new(path)
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

fn validate_facts(request: &Request<'_>) -> Result<(), Status> {
    let facts: serde_json::Value =
        serde_json::from_str(request.facts.as_str()).map_err(|_cause| Status::Invalid)?;
    let object = facts.as_object().ok_or(Status::Invalid)?;
    object
        .get("graph")
        .and_then(serde_json::Value::as_object)
        .ok_or(Status::Invalid)?;

    match request.rule {
        0 => {
            let sources = object
                .get("sources")
                .and_then(serde_json::Value::as_object)
                .ok_or(Status::Invalid)?;
            if sources.is_empty()
                || sources
                    .iter()
                    .any(|(path, text)| !relative_source_path(path) || !text.is_string())
                || sources
                    .get(request.path.as_str())
                    .and_then(serde_json::Value::as_str)
                    != Some(request.source.as_str())
            {
                return Err(Status::Invalid);
            }
        },
        1 => {
            if object.contains_key("sources") {
                return Err(Status::Invalid);
            }
        },
        _ => return Err(Status::Invalid),
    }
    Ok(())
}

fn scan(request: Request<'_>) -> Result<Vec<Finding>, Status> {
    valid_anchor(&request)?;
    validate_facts(&request)?;
    Ok(vec![Finding {
        start: 0,
        end: 1,
        message: request.facts.as_str().to_owned(),
        replacement: String::new(),
        fix: whippy_lint_api::Fix::None,
    }])
}

whippy_lint_api::export_lints!(describe, scan);
whippy_lint_api::export_contract!(contract);

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )]

    use super::{contract, describe, scan};
    use whippy_lint_api::{Baseline, Request, Scope, Status};

    const FACTS: &str = r#"{"graph":{"members":["a","b"]},"sources":{"src/lib.rs":"anchor","src/child.rs":"child"}}"#;

    fn request<'a>(rule: u32, path: &'a str, source: &'a str, facts: &'a str) -> Request<'a> {
        Request {
            rule,
            path: path.into(),
            source: source.into(),
            options: "".into(),
            facts: facts.into(),
        }
    }

    #[test]
    fn descriptors_and_contracts_advertise_unit_capabilities() {
        assert_eq!(describe(0).required, 18);
        assert_eq!(describe(1).required, 18);
        assert_eq!(describe(0).schema, 2);
        assert_eq!(describe(1).schema, 2);
        assert_eq!(contract(0).scope, Scope::Crate);
        assert_eq!(contract(1).scope, Scope::Manifest);
        assert_eq!(contract(0).baseline, Baseline::Eligible);
        assert_eq!(contract(1).baseline, Baseline::Eligible);
        assert_eq!(contract(0).required, 18);
        assert_eq!(contract(1).required, 18);
    }

    #[test]
    fn crate_rule_returns_facts_verbatim_at_first_byte() {
        let output = scan(request(0, "src/lib.rs", "anchor", FACTS)).unwrap();
        assert_eq!(output.len(), 1);
        let finding = output.first().unwrap();
        assert_eq!((finding.start, finding.end), (0, 1));
        assert_eq!(finding.message, FACTS);
        assert!(finding.replacement.is_empty());
        assert_eq!(finding.fix, whippy_lint_api::Fix::None);
    }

    #[test]
    fn manifest_rule_returns_graph_facts_verbatim_at_first_byte() {
        let facts = r#"{"graph":{"packages":["a"]}}"#;
        let output = scan(request(1, "Cargo.toml", "[package]", facts)).unwrap();
        let finding = output.first().unwrap();
        assert_eq!((finding.start, finding.end), (0, 1));
        assert_eq!(finding.message, facts);
    }

    #[test]
    fn malformed_and_mismatched_unit_inputs_are_invalid() {
        for (rule, path, source, facts) in [
            (0, "src/lib.rs", "anchor", "not json"),
            (0, "src/lib.rs", "anchor", r#"{"sources":{}}"#),
            (0, "src/lib.rs", "different", FACTS),
            (0, "src/lib.rs", "", FACTS),
            (0, "", "anchor", FACTS),
            (0, "src/lib.rs", "é", FACTS),
            (1, "Cargo.toml", "[package]", r#"{"graph":[],"sources":{}}"#),
            (1, "Cargo.toml", "[package]", FACTS),
            (2, "Cargo.toml", "[package]", r#"{"graph":{}}"#),
        ] {
            assert_eq!(
                scan(request(rule, path, source, facts)).err(),
                Some(Status::Invalid)
            );
        }
    }
}
