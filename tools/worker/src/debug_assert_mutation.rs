//! Resolve mutable calls written in core debug assertion operands.
use ra_ap_hir::{Access, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, Edition, SourceFile, TextRange, ast, ast::HasArgList};
use whippy_evidence::{Answer, DebugAssertionMutations, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn call_name(call: &ast::MacroCall) -> Option<String> {
    Some(call.path()?.segment()?.name_ref()?.text().to_owned())
}

fn argument_ranges(call: &ast::MacroCall, count: usize) -> Option<Vec<TextRange>> {
    let tree = call.token_tree()?;
    let delimiter = tree.syntax().last_token()?.text_range().start();
    let mut parts = tree
        .syntax()
        .children_with_tokens()
        .skip(1)
        .filter(|part| !part.kind().is_trivia() && part.text_range().end() <= delimiter);
    let mut segment = Vec::new();
    let mut ranges = Vec::new();
    for part in parts.by_ref() {
        let comma = part.as_token().is_some_and(|token| token.text() == ",");
        if !comma {
            segment.push(part);
            continue;
        }
        let Some(first) = segment.first() else {
            return None;
        };
        let Some(last) = segment.last() else {
            return None;
        };
        let range = TextRange::new(first.text_range().start(), last.text_range().end());
        let offset = tree.syntax().text_range().start();
        let text = tree.syntax().text().slice(TextRange::new(
            range.start().checked_sub(offset)?,
            range.end().checked_sub(offset)?,
        ));
        let parsed = ast::Expr::parse(&text.to_string(), Edition::CURRENT);
        if parsed.errors().is_empty() {
            ranges.push(range);
            segment.clear();
            if ranges.len() == count {
                return Some(ranges);
            }
        } else {
            segment.push(part);
        }
    }
    let first = segment.first()?;
    let last = segment.last()?;
    let range = TextRange::new(first.text_range().start(), last.text_range().end());
    let offset = tree.syntax().text_range().start();
    let text = tree.syntax().text().slice(TextRange::new(
        range.start().checked_sub(offset)?,
        range.end().checked_sub(offset)?,
    ));
    let parsed = ast::Expr::parse(&text.to_string(), Edition::CURRENT);
    parsed.errors().is_empty().then(|| {
        ranges.push(range);
        ranges
    })
}

fn source_span(
    sema: &Sema<'_>,
    call: &ast::Expr,
    origin: ra_ap_hir::HirFileId,
    arguments: TextRange,
) -> Option<Span> {
    let mapped = sema.original_range_opt(call.syntax())?;
    (mapped.file_id == origin && arguments.contains_range(mapped.range)).then_some(Span {
        start: mapped.range.start().into(),
        end: mapped.range.end().into(),
    })
}

fn adjusted_mutable(sema: &Sema<'_>, expr: &ast::Expr) -> Option<bool> {
    let info = sema.type_of_expr(expr)?;
    let adjusted = info.adjusted();
    (!adjusted.is_unknown()).then(|| adjusted.is_mutable_reference())
}

fn observe_mutability(sema: &Sema<'_>, expr: &ast::Expr, mutable: &mut bool, unknown: &mut bool) {
    match adjusted_mutable(sema, expr) {
        Some(true) => *mutable = true,
        Some(false) => {},
        None => *unknown = true,
    }
}

fn call_mutability(sema: &Sema<'_>, expr: &ast::Expr) -> Option<bool> {
    let mut mutable = false;
    let mut unknown = false;
    match expr {
        ast::Expr::CallExpr(call) => {
            for argument in call.arg_list()?.args() {
                observe_mutability(sema, &argument, &mut mutable, &mut unknown);
            }
        },
        ast::Expr::MethodCallExpr(call) => {
            if let Some(function) = sema.resolve_method_call(call) {
                mutable |= function
                    .self_param(sema.db)
                    .is_some_and(|parameter| parameter.access(sema.db) == Access::Exclusive);
            } else {
                unknown = true;
            }
            observe_mutability(sema, &call.receiver()?, &mut mutable, &mut unknown);
            for argument in call.arg_list()?.args() {
                observe_mutability(sema, &argument, &mut mutable, &mut unknown);
            }
        },
        _ => return Some(false),
    }
    if mutable {
        Some(true)
    } else if unknown {
        None
    } else {
        Some(false)
    }
}

fn explicit_mutable_borrow(expr: &ast::Expr) -> bool {
    expr.syntax()
        .descendants()
        .filter_map(ast::RefExpr::cast)
        .any(|borrow| {
            borrow.mut_token().is_some()
                && borrow
                    .syntax()
                    .ancestors()
                    .skip(1)
                    .find(|ancestor| {
                        ast::CallExpr::can_cast(ancestor.kind())
                            || ast::MethodCallExpr::can_cast(ancestor.kind())
                    })
                    .is_some_and(|nearest| nearest.text_range() == expr.syntax().text_range())
        })
}

fn operand_mutations(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    origin: ra_ap_hir::HirFileId,
    arguments: TextRange,
) -> Option<(Vec<Span>, Vec<Span>)> {
    let operand = crate::macro_operand::written_operand(sema, source, span, Some)?;
    let mut calls = Vec::new();
    let mut unresolved = Vec::new();
    for expr in operand.syntax().descendants().filter_map(ast::Expr::cast) {
        if !matches!(expr, ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_)) {
            continue;
        }
        let Some(span) = source_span(sema, &expr, origin, arguments) else {
            continue;
        };
        match (explicit_mutable_borrow(&expr), call_mutability(sema, &expr)) {
            (true, _) | (false, Some(true)) => {
                calls.push(span);
                break;
            },
            (false, Some(false)) => {},
            (false, None) => {
                unresolved.push(span);
                break;
            },
        }
    }
    calls.sort_unstable();
    calls.dedup();
    unresolved.sort_unstable();
    unresolved.dedup();
    Some((calls, unresolved))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let name = call_name(&call).ok_or(Reason::NoNode)?;
    let count = match name.as_str() {
        "debug_assert" => 1,
        "debug_assert_eq" | "debug_assert_ne" => 2,
        _ => return Err(Reason::NoNode),
    };
    if !crate::assertion_division::core_macro(sema, &call, &name).ok_or(Reason::Unresolved)? {
        return Ok(Answer::DebugAssertionMutations(DebugAssertionMutations {
            calls: Vec::new(),
            unresolved: Vec::new(),
        }));
    }
    let ranges = argument_ranges(&call, count).ok_or(Reason::NoNode)?;
    let origin = sema.original_range(call.syntax()).file_id;
    let arguments = call
        .token_tree()
        .ok_or(Reason::NoNode)?
        .syntax()
        .text_range();
    let mut calls = Vec::new();
    let mut unresolved = Vec::new();
    for range in ranges {
        let operand_span = Span {
            start: range.start().into(),
            end: range.end().into(),
        };
        let (found, unknown) =
            operand_mutations(sema, source, operand_span, origin.into(), arguments)
                .ok_or(Reason::Unresolved)?;
        calls.extend(found);
        unresolved.extend(unknown);
    }
    calls.sort_unstable();
    calls.dedup();
    unresolved.sort_unstable();
    unresolved.dedup();
    Ok(Answer::DebugAssertionMutations(DebugAssertionMutations {
        calls,
        unresolved,
    }))
}
