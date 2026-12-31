//! Keep the original arm body and move its condition before the arrow.
use crate::{if_same_then_else::same_tokens, pattern_sites};
use ra_ap_syntax::{AstNode, SyntaxKind, TextRange, ast};
use whippy_candidate::Candidate;

pub struct GuardEdit {
    pub range: TextRange,
    pub replacement: &'static str,
}

fn edit(range: TextRange, replacement: &'static str) -> GuardEdit {
    GuardEdit { range, replacement }
}

fn parenthesize_or(condition: &ast::Expr, edits: &mut Vec<GuardEdit>) {
    if matches!(condition, ast::Expr::BinExpr(expr)
        if expr.op_kind() == Some(ast::BinaryOp::LogicOp(ast::LogicOp::Or)))
    {
        let range = condition.syntax().text_range();
        edits.push(edit(TextRange::empty(range.start()), "("));
        edits.push(edit(TextRange::empty(range.end()), ")"));
    }
}

// Guards cannot move or mutate pattern bindings. Restrict the syntax-only
// path to direct boolean tests and comparisons with borrowed operands.
fn simple_test(expr: &ast::Expr) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Unknown guard expressions cannot prove a safe collapse"
    )]
    match expr {
        ast::Expr::Literal(_) | ast::Expr::PathExpr(_) => true,
        ast::Expr::ParenExpr(group) => group.expr().as_ref().is_some_and(simple_test),
        ast::Expr::BinExpr(binary) => {
            matches!(
                binary.op_kind(),
                Some(ast::BinaryOp::LogicOp(_) | ast::BinaryOp::CmpOp(_))
            ) && binary.lhs().as_ref().is_some_and(simple_test)
                && binary.rhs().as_ref().is_some_and(simple_test)
        },
        _ => false,
    }
}

fn same_fallback(outer: ast::Expr, branch: &ast::IfExpr) -> Option<()> {
    let outer = pattern_sites::peel_body(outer, false)?;
    let inner = match branch.else_branch() {
        Some(ast::ElseBranch::Block(block)) => Some(pattern_sites::peel_body(
            ast::Expr::BlockExpr(block),
            false,
        )?),
        Some(ast::ElseBranch::IfExpr(_)) => return None,
        None => None,
    };
    if super::unit(Some(&outer)) && super::unit(inner.as_ref()) {
        return Some(());
    }
    (matches!(outer, ast::Expr::Literal(_)) && same_tokens(outer.syntax(), inner?.syntax()))
        .then_some(())
}

#[must_use]
pub fn guard(matching: &ast::MatchExpr) -> Option<(Candidate, Vec<GuardEdit>)> {
    let mut arms = pattern_sites::complete_arms(matching)?.arms();
    let mut arm = arms.next()?;
    let mut fallback = arms.next()?;
    for next in arms {
        arm = fallback;
        fallback = next;
    }
    if fallback.guard().is_some()
        || !matches!(fallback.pat()?, ast::Pat::WildcardPat(_))
        || pattern_sites::conditional(&arm)
        || pattern_sites::conditional(&fallback)
    {
        return None;
    }
    let guard = arm.guard().and_then(|guard| guard.condition());
    let arrow_start = guard
        .as_ref()
        .map_or(arm.pat()?.syntax().text_range().end(), |g| {
            g.syntax().text_range().end()
        });
    let mut expr = arm.expr()?;
    let mut edits = Vec::new();
    let wrapped = matches!(expr, ast::Expr::BlockExpr(_));
    if let ast::Expr::BlockExpr(block) = expr {
        if block.modifier().is_some() || block.label().is_some() {
            return None;
        }
        let list = block.stmt_list()?;
        if list.statements().next().is_some() {
            return None;
        }
        expr = list.tail_expr()?;
        let open = list.l_curly_token()?;
        let close = list.r_curly_token()?;
        let closing_start = close
            .prev_token()
            .filter(|t| t.kind() == SyntaxKind::WHITESPACE)
            // A comma following the brace must stay outside a line comment.
            .filter(|t| !t.prev_token().is_some_and(|prev| {
                prev.kind() == SyntaxKind::COMMENT && prev.text().starts_with("//")
            }))
            .map_or(close.text_range().start(), |t| t.text_range().start());
        edits.push(edit(
            TextRange::new(arrow_start, open.text_range().end()),
            if open.text_range().end() == expr.syntax().text_range().start() {
                " "
            } else {
                ""
            },
        ));
        edits.push(edit(
            TextRange::new(closing_start, close.text_range().end()),
            "",
        ));
    }
    let range = expr.syntax().text_range();
    while let ast::Expr::ParenExpr(group) = expr {
        expr = group.expr()?;
    }
    let ast::Expr::IfExpr(branch) = expr else {
        return None;
    };
    let condition = branch.condition()?;
    if !simple_test(&condition) {
        return None;
    }
    same_fallback(fallback.expr()?, &branch)?;
    let keyword = branch.if_token()?.text_range();
    let then = branch.then_branch()?.syntax().text_range();
    if !wrapped {
        edits.push(edit(TextRange::new(arrow_start, range.start()), " "));
    }
    if let Some(existing) = guard {
        parenthesize_or(&existing, &mut edits);
        edits.push(edit(keyword, "&&"));
    }
    let inner = branch.syntax().text_range();
    if range != inner {
        edits.push(edit(TextRange::new(range.start(), inner.start()), ""));
        edits.push(edit(TextRange::new(inner.end(), range.end()), ""));
    }
    parenthesize_or(&condition, &mut edits);
    edits.push(edit(TextRange::empty(then.start()), "=> "));
    if branch.else_branch().is_some() {
        edits.push(edit(TextRange::new(then.end(), inner.end()), ""));
    }
    // Discarding a comment or an attribute would make the fix lossy.
    if arm.syntax().descendants_with_tokens().any(|element| {
        matches!(element.kind(), SyntaxKind::COMMENT | SyntaxKind::ATTR)
            && edits.iter().any(|edit| {
                edit.range
                    .intersect(element.text_range())
                    .is_some_and(|span| !span.is_empty())
            })
    }) {
        return None;
    }
    edits.sort_by_key(|edit| (edit.range.start(), edit.range.end()));
    Some((
        Candidate {
            lint: &super::LINT,
            range,
            message: "this `if` can be collapsed into the outer `match`",
        },
        edits,
    ))
}
