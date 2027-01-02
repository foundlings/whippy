//! Independent visitors for host supplied item and expression syntax.
use whippy_lint_api::{
    syntax::{NodeHandle, SyntaxAccess, SyntaxRow},
    Baseline, Contract, Descriptor, Finding, Fix, Request, Scope, Status,
};

const REQUIRED: u64 = 6;
const MAX_NODES: usize = 128;

fn id(index: u32) -> &'static str {
    if index == 0 {
        "fixture_syntax::item_fn"
    } else {
        "fixture_syntax::expression_bin_expr"
    }
}

fn describe(index: u32) -> Descriptor {
    Descriptor {
        major: 1,
        minor: 1,
        required: REQUIRED,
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
        required: REQUIRED,
        inputs: "path,source,syntax".into(),
        groups: "fixture_syntax::structure".into(),
    }
}

fn find_node(
    row: &SyntaxRow,
    request: &Request<'_>,
    output: &mut Vec<Finding>,
) -> Result<(), Status> {
    let kind = row.kind_name()?;
    let selected = (request.rule == 0 && kind == "FN") || (request.rule == 1 && kind == "BIN_EXPR");
    if selected {
        let _text = row.text(request.source.as_str())?;
        output.push(Finding {
            start: row.start,
            end: row.end,
            message: if request.rule == 0 {
                "visited function item"
            } else {
                "visited binary expression"
            }
            .to_owned(),
            replacement: String::new(),
            fix: Fix::None,
        });
    }
    Ok(())
}

fn visit(
    handle: NodeHandle,
    access: SyntaxAccess,
    request: &Request<'_>,
    seen: &mut Vec<u32>,
    output: &mut Vec<Finding>,
) -> Result<(), Status> {
    if handle.index == u32::MAX || seen.contains(&handle.index) {
        return Ok(());
    }
    if seen.len() >= MAX_NODES {
        return Err(Status::Limit);
    }
    seen.push(handle.index);
    let row = (access.query)(handle);
    if row.status != Status::Ok {
        return Err(row.status);
    }
    find_node(&row, request, output)?;
    let mut child = row.first_child;
    while child.index != u32::MAX {
        let child_row = (access.query)(child);
        if child_row.status != Status::Ok {
            return Err(child_row.status);
        }
        let next = child_row.next_sibling;
        visit(child, access, request, seen, output)?;
        child = next;
    }
    Ok(())
}

fn scan(request: Request<'_>, access: SyntaxAccess) -> Result<Vec<Finding>, Status> {
    if request.rule > 1 {
        return Err(Status::Invalid);
    }
    if request.source.as_str().contains("// probe foreign handle") {
        let foreign = NodeHandle {
            request: access.root.request.wrapping_add(1),
            ..access.root
        };
        if (access.query)(foreign).status != Status::Invalid {
            return Err(Status::Unsupported);
        }
        // Deliberately swallow the error. The host must reject this clean result.
        return Ok(Vec::new());
    }
    let mut seen = Vec::new();
    let mut output = Vec::new();
    visit(access.root, access, &request, &mut seen, &mut output)?;
    Ok(output)
}

whippy_lint_api::export_syntax_lints!(describe, scan);
whippy_lint_api::export_contract!(contract);
