use whippy_lint_api::{Baseline, Contract, Descriptor, Finding, Fix, Request, Scope, Status};

const CONTRACT_REQUIRED: u64 = 2;
const AUXILIARY_REQUIRED: u64 = CONTRACT_REQUIRED | 8;
const RULES: u32 = 3;

fn id(index: u32) -> &'static str {
    match index {
        0 => "fixture_aux::plain",
        1 => "fixture_aux::policy",
        2 => "fixture_aux::shared",
        _ => "fixture_aux::invalid",
    }
}

fn required(index: u32) -> u64 {
    match index {
        0 => CONTRACT_REQUIRED,
        1 | 2 => AUXILIARY_REQUIRED,
        _ => 0,
    }
}

fn describe(index: u32) -> Descriptor {
    Descriptor {
        major: 1,
        minor: 1,
        required: required(index),
        rules: RULES,
        rule: id(index).into(),
        schema: 1,
    }
}

fn contract(index: u32) -> Contract {
    Contract {
        id: id(index).into(),
        scope: Scope::File,
        baseline: Baseline::Eligible,
        schema: 1,
        required: required(index),
        inputs: if index == 0 {
            "path,source".into()
        } else {
            "path,source,auxiliary".into()
        },
        groups: match index {
            0 => "fixture_aux::plain".into(),
            1 => "fixture_aux::policy".into(),
            2 => "fixture_aux::shared".into(),
            _ => "".into(),
        },
    }
}

fn finding(source: &str, message: String) -> Result<Vec<Finding>, Status> {
    if source.is_empty() {
        return Ok(Vec::new());
    }
    if !source.is_ascii() {
        return Err(Status::Invalid);
    }
    let end = u32::try_from(source.len().min(1)).map_err(|_cause| Status::Invalid)?;
    Ok(vec![Finding {
        start: 0,
        end,
        message,
        replacement: String::new(),
        fix: Fix::None,
    }])
}

fn auxiliary_message(request: &Request<'_>) -> Result<String, Status> {
    let facts: serde_json::Value =
        serde_json::from_str(request.facts.as_str()).map_err(|_cause| Status::Invalid)?;
    let auxiliary = facts
        .get("auxiliary")
        .and_then(serde_json::Value::as_object)
        .ok_or(Status::Invalid)?;
    let files = auxiliary
        .get("files")
        .and_then(serde_json::Value::as_object)
        .ok_or(Status::Invalid)?;
    let key = if request.options.is_empty() {
        "policy.txt"
    } else {
        request.options.as_str()
    };
    let policy = files
        .get(key)
        .and_then(serde_json::Value::as_str)
        .ok_or(Status::Invalid)?;
    let directories = auxiliary
        .get("directories")
        .and_then(serde_json::Value::as_object)
        .ok_or(Status::Invalid)?;
    let names = directories
        .get("rules")
        .and_then(serde_json::Value::as_array)
        .ok_or(Status::Invalid)?
        .iter()
        .map(|name| name.as_str().ok_or(Status::Invalid))
        .collect::<Result<Vec<_>, _>>()?;
    let mut sorted_names = names;
    sorted_names.sort_unstable();
    Ok(format!("{policy}|{}", sorted_names.join(",")))
}

fn scan(request: Request<'_>) -> Result<Vec<Finding>, Status> {
    match request.rule {
        0 => finding(request.source.as_str(), "plain".to_owned()),
        1 | 2 => finding(request.source.as_str(), auxiliary_message(&request)?),
        _ => Err(Status::Invalid),
    }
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

    use super::scan;
    use whippy_lint_api::{Request, Status};

    const FACTS: &str = r#"{"attributes":[],"auxiliary":{"files":{"policy.txt":"approved"},"directories":{"rules":["zeta","alpha"]}}}"#;

    fn request<'a>(rule: u32, options: &'a str, facts: &'a str) -> Request<'a> {
        Request {
            rule,
            path: "src/lib.rs".into(),
            source: "x".into(),
            options: options.into(),
            facts: facts.into(),
        }
    }

    #[test]
    fn plain_rule_emits_first_byte_without_auxiliary_data() {
        let output = scan(request(0, "", "{}")).unwrap();
        assert_eq!(output.len(), 1);
        assert_eq!(output.first().unwrap().start, 0);
        assert_eq!(output.first().unwrap().end, 1);
        assert_eq!(output.first().unwrap().message, "plain");
        assert!(output.first().unwrap().replacement.is_empty());
    }

    #[test]
    fn policy_and_shared_rules_read_supplied_auxiliary_facts() {
        for rule in [1, 2] {
            let output = scan(request(rule, "", FACTS)).unwrap();
            assert_eq!(output.first().unwrap().message, "approved|alpha,zeta");
            assert_eq!(output.first().unwrap().fix, whippy_lint_api::Fix::None);
        }
    }

    #[test]
    fn policy_option_selects_a_declared_file_and_bad_facts_fail_closed() {
        let facts = r#"{"auxiliary":{"files":{"custom.txt":"reviewed"},"directories":{"rules":["b","a"]}}}"#;
        let output = scan(request(1, "custom.txt", facts)).unwrap();
        assert_eq!(output.first().unwrap().message, "reviewed|a,b");
        assert_eq!(
            scan(request(1, "missing.txt", facts)).err(),
            Some(Status::Invalid)
        );
        assert_eq!(
            scan(request(1, "", "not json")).err(),
            Some(Status::Invalid)
        );
        assert_eq!(
            scan(request(1, "", r#"{"auxiliary":{}}"#)).err(),
            Some(Status::Invalid)
        );
    }
}
