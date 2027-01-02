//! Two independent consumers of the same written receiver and method.
use whippy_lint_api::{
    semantic::{PlanAccess, PlanResult, Query},
    syntax::SyntaxAccess,
    Baseline, Contract, Descriptor, Finding, Fix, Request, Scope, Status,
};

fn id(index: u32) -> &'static str {
    if index == 0 {
        "fixture_semantic::first"
    } else {
        "fixture_semantic::second"
    }
}

fn describe(index: u32) -> Descriptor {
    Descriptor {
        major: 1,
        minor: 1,
        required: 70,
        rules: 2,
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
        required: 70,
        inputs: "source,syntax,semantic".into(),
        groups: "".into(),
    }
}

fn plan(_: u32, access: PlanAccess) -> Result<PlanResult, Status> {
    let mut result = PlanResult::Submit;
    let mut pending = vec![access.syntax.root];
    while let Some(handle) = pending.pop() {
        let row = (access.syntax.query)(handle);
        let request = |node, query| match (access.ask)(node, query) {
            Status::Ok => Ok(()),
            status => Err(status),
        };
        match row.kind_name()? {
            "METHOD_CALL_EXPR" => {
                request(handle, Query::Definition)?;
                request(row.first_child, Query::Type)?;
            },
            "RETURN_EXPR" => result = PlanResult::Cancelled,
            "MACRO_EXPR" => request(handle, Query::Type)?,
            _ => (),
        }
        for next in [row.first_child, row.next_sibling] {
            if next.index != u32::MAX {
                pending.push(next);
            }
        }
    }
    Ok(result)
}

fn scan(request: Request<'_>, _: SyntaxAccess) -> Result<Vec<Finding>, Status> {
    let facts: serde_json::Value =
        serde_json::from_str(request.facts.as_str()).map_err(|_| Status::Invalid)?;
    let rows = facts
        .get("semantic_v1")
        .and_then(serde_json::Value::as_array)
        .ok_or(Status::Unsupported)?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    if rows.len() != 2
        || !["type", "definition"].iter().all(|key| {
            rows.iter()
                .any(|row| row.get("answer").and_then(|a| a.get(*key)).is_some())
        })
    {
        return Err(Status::Invalid);
    }
    Ok(vec![Finding {
        start: 0,
        end: 2,
        message: format!("shared evidence {rows:?}"),
        replacement: String::new(),
        fix: Fix::None,
    }])
}

whippy_lint_api::export_syntax_lints!(describe, scan);
whippy_lint_api::export_contract!(contract);
whippy_lint_api::export_semantic_plan!(plan);
