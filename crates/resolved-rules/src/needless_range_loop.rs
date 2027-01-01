use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasArgList, HasName, RangeItem},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, RangeIndexUse, Want};

pub struct Bounded {
    pub range: ra_ap_syntax::TextRange,
    binding: ra_ap_syntax::TextRange,
    asked: ra_ap_syntax::TextRange,
}

impl Bounded {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let loop_ = ast::ForExpr::cast(node.clone())?;
        let pattern = loop_.pat()?;
        let binding = pattern.syntax().text().to_string();
        let body = loop_.syntax().children().find_map(ast::BlockExpr::cast)?;
        if copies_indexed_value(&body, &binding) {
            return None;
        }
        let ast::Expr::RangeExpr(range) = loop_.iterable()? else {
            return None;
        };
        let mut bounds = range.syntax().children().filter_map(ast::Expr::cast);
        let start = bounds.next()?;
        let end = bounds.next()?;
        let simple =
            |expr: &ast::Expr| matches!(expr, ast::Expr::Literal(_) | ast::Expr::PathExpr(_));
        if !simple(&start) {
            return None;
        }
        let len_end = ast::MethodCallExpr::cast(end.syntax().clone()).is_some_and(|call| {
            call.name_ref().is_some_and(|name| name.text() == "len")
                && call
                    .arg_list()
                    .is_some_and(|args| args.args().next().is_none())
                && call
                    .receiver()
                    .is_some_and(|receiver| matches!(receiver, ast::Expr::PathExpr(_)))
        });
        if len_end && range.op_kind()? != ast::RangeOp::Exclusive {
            return None;
        }
        let supported = simple(&end)
            || len_end
            || ast::BinExpr::cast(end.syntax().clone()).is_some_and(|end| {
                end.op_token().is_some_and(|token| token.text() == "+")
                    && end
                        .lhs()
                        .zip(end.rhs())
                        .is_some_and(|(lhs, rhs)| simple(&lhs) && simple(&rhs))
            });
        supported.then_some(Self {
            range: range.syntax().text_range(),
            binding: pattern.syntax().text_range(),
            asked: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.asked, Want::BoundedRangeIndex)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String)> {
        let ask = self.question();
        let Answer::BoundedRangeIndex {
            binding,
            collection,
            index_use,
        } = facts.answer(ask.span, ask.want)?
        else {
            return None;
        };
        let emphasis = match index_use {
            RangeIndexUse::SingleAxis | RangeIndexUse::FullArrayRead => "only ",
            RangeIndexUse::MultipleAxes => "",
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "the loop variable is used to index a collection",
            },
            format!("the loop variable `{binding}` is {emphasis}used to index `{collection}`"),
        ))
    }

    #[must_use]
    pub fn edits(&self, facts: &Facts) -> Vec<crate::SourceEdit> {
        let ask = self.question();
        let Some(Answer::BoundedRangeIndex {
            collection,
            index_use: RangeIndexUse::FullArrayRead,
            ..
        }) = facts.answer(ask.span, ask.want)
        else {
            return Vec::new();
        };
        vec![
            crate::SourceEdit {
                range: self.binding,
                replacement: "<item>".to_string(),
            },
            crate::SourceEdit {
                range: self.range,
                replacement: format!("&{collection}"),
            },
        ]
    }
}

use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_range_loop",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::ForExpr::cast(node.clone())?;
    let pattern = loop_expr.pat()?.syntax().text().to_string();
    let range = loop_expr
        .syntax()
        .children()
        .filter_map(ast::RangeExpr::cast)
        .next()?;
    let mut range_parts = range.syntax().children().filter_map(ast::Expr::cast);
    if range_parts.next()?.syntax().text() != "0" {
        return None;
    }
    let ast::Expr::MethodCallExpr(end) = range_parts.next()? else {
        return None;
    };
    if end.name_ref()?.text() != "len" || end.arg_list()?.args().next().is_some() {
        return None;
    }
    if !matches!(end.receiver()?, ast::Expr::PathExpr(_)) {
        return None;
    }
    let body = loop_expr
        .syntax()
        .children()
        .filter_map(ast::BlockExpr::cast)
        .next()?;
    if range.op_kind()? == ast::RangeOp::Exclusive && has_output_macro(&body) {
        return None;
    }
    if copies_indexed_value(&body, &pattern) {
        return None;
    }
    if body
        .syntax()
        .descendants()
        .filter_map(ast::LetStmt::cast)
        .filter_map(|statement| statement.pat())
        .filter_map(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))
        .any(|binding| binding.name().is_some_and(|name| name.text() == pattern))
    {
        return None;
    }
    let mut bases = std::collections::BTreeSet::new();
    let mut indirect = false;
    for index in body.syntax().descendants().filter_map(ast::IndexExpr::cast) {
        let Some((base, subscript)) = index_parts(&index) else {
            continue;
        };
        if subscript.syntax().text().to_string() == pattern {
            if let Some(root) = root_base(base) {
                bases.insert(root);
            }
        } else if uses_binding(&subscript, &pattern) {
            indirect = true;
        }
    }
    (!indirect && bases.len() == 1).then_some(Candidate {
        lint: &LINT,
        range: range.syntax().text_range(),
        message: "the loop variable is used to index a collection",
    })
}

fn copies_indexed_value(body: &ast::BlockExpr, binding: &str) -> bool {
    body.syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .filter(|assignment| {
            assignment
                .op_token()
                .is_some_and(|operator| operator.text() == "=")
        })
        .any(|assignment| {
            let Some(left) = assignment
                .lhs()
                .and_then(|expr| ast::IndexExpr::cast(expr.syntax().clone()))
            else {
                return false;
            };
            let Some(right) = assignment
                .rhs()
                .and_then(|expr| ast::IndexExpr::cast(expr.syntax().clone()))
            else {
                return false;
            };
            let Some((_, left_index)) = index_parts(&left) else {
                return false;
            };
            let Some((_, right_index)) = index_parts(&right) else {
                return false;
            };
            uses_binding(&left_index, binding) || uses_binding(&right_index, binding)
        })
}

fn has_output_macro(body: &ast::BlockExpr) -> bool {
    body.syntax()
        .descendants()
        .filter_map(ast::MacroCall::cast)
        .any(|call| {
            call.path()
                .and_then(|path| path.segments().last())
                .and_then(|segment| segment.name_ref())
                .is_some_and(|name| {
                    matches!(
                        name.text(),
                        "print" | "println" | "eprint" | "eprintln" | "format" | "format_args"
                    )
                })
        })
}

fn index_parts(index: &ast::IndexExpr) -> Option<(ast::Expr, ast::Expr)> {
    let mut expressions = index.syntax().children().filter_map(ast::Expr::cast);
    Some((expressions.next()?, expressions.next()?))
}

fn root_base(mut expression: ast::Expr) -> Option<String> {
    loop {
        if let Some(index) = ast::IndexExpr::cast(expression.syntax().clone()) {
            expression = index
                .syntax()
                .children()
                .filter_map(ast::Expr::cast)
                .next()?;
            continue;
        }
        if let Some(field) = ast::FieldExpr::cast(expression.syntax().clone()) {
            expression = field.expr()?;
            continue;
        }
        return Some(expression.syntax().text().to_string());
    }
}

fn uses_binding(expression: &ast::Expr, binding: &str) -> bool {
    ast::PathExpr::cast(expression.syntax().clone())
        .and_then(|path| path.path())
        .is_some_and(|path| path.syntax().text() == binding)
        || expression
            .syntax()
            .descendants()
            .filter_map(ast::PathExpr::cast)
            .any(|path| {
                path.path()
                    .is_some_and(|path| path.syntax().text() == binding)
            })
}

#[cfg(test)]
#[path = "tests/needless_range_loop.rs"]
mod tests;
