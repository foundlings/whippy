//! Detect a diverging destructuring fallback with an identity success branch.
use crate::{msrv, pattern_sites, tail_position::unparenthesized};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName},
};
use std::collections::BTreeSet;
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, StandardVariant, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_let_else",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};
pub static QUESTION_MARK: Lint<'static> = Lint {
    name: "clippy::question_mark",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub struct Binding {
    pub range: TextRange,
    failure: Failure,
    question_mark: bool,
    match_variants: Vec<Ask>,
}

enum Failure {
    Diverges,
    Type(Span),
}

impl Binding {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let local = ast::LetStmt::cast(node.clone())?;
        if local.let_else().is_some() || local.ty().is_some() {
            return None;
        }
        let binding = local.pat()?;
        let mut match_variants = Vec::new();
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only if-let and match initializers are candidates"
        )]
        let (pattern, success, failure, question_mark) =
            match unparenthesized(local.initializer()?)? {
                ast::Expr::IfExpr(branch) => {
                    let ast::Expr::LetExpr(condition) = branch.condition()? else {
                        return None;
                    };
                    let pattern = condition.pat()?;
                    let failure = else_expr(branch.else_branch()?);
                    let question_mark = can_use_question_mark(&pattern, &failure);
                    (
                        pattern,
                        ast::Expr::BlockExpr(branch.then_branch()?),
                        failure,
                        question_mark,
                    )
                },
                ast::Expr::MatchExpr(matching) => {
                    let mut arms = pattern_sites::complete_arms(&matching)?.arms();
                    let first = arms.next()?;
                    let second = arms.next()?;
                    if arms.next().is_some()
                        || [&first, &second]
                            .into_iter()
                            .any(|arm| arm.guard().is_some() || pattern_sites::conditional(arm))
                    {
                        return None;
                    }
                    let first_pat = first.pat()?;
                    let second_pat = second.pat()?;
                    if collect_discards(&second_pat, &mut match_variants) {
                        (first_pat, first.expr()?, second.expr()?, false)
                    } else if let Some((left, right)) = opposite_variants(&first_pat, &second_pat) {
                        match_variants.clear();
                        match_variants.extend([
                            pattern_sites::ask(&first_pat, Want::StandardVariant(left)),
                            pattern_sites::ask(&second_pat, Want::StandardVariant(right)),
                        ]);
                        (second_pat, second.expr()?, first.expr()?, false)
                    } else {
                        return None;
                    }
                },
                _ => return None,
            };
        if !msrv::supports_at(node, (1, 65)) || !identity(&binding, &pattern, success) {
            return None;
        }
        let failure = if diverges(&failure) {
            Failure::Diverges
        } else {
            Failure::Type(pattern_sites::span(
                diverging_tail(failure)?.syntax().text_range(),
            ))
        };
        Some(Self {
            range: pattern_sites::local_range(&local)?,
            failure,
            question_mark,
            match_variants,
        })
    }

    #[must_use]
    pub fn suppressed_by_question_mark(&self) -> bool {
        self.question_mark
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.failure_question()
            .into_iter()
            .chain(self.match_variants.iter().copied())
    }

    fn failure_question(&self) -> Option<Ask> {
        match self.failure {
            Failure::Diverges => None,
            Failure::Type(span) => Some(Ask {
                span,
                want: Want::Type,
            }),
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if let Some(ask) = self.failure_question()
            && !matches!(facts.type_of(ask.span), Some(Type::Never))
        {
            return None;
        }
        if !self
            .match_variants
            .iter()
            .all(|ask| pattern_sites::holds(facts, *ask))
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this could be rewritten as `let...else`",
        })
    }
}

fn else_expr(branch: ast::ElseBranch) -> ast::Expr {
    match branch {
        ast::ElseBranch::Block(block) => ast::Expr::BlockExpr(block),
        ast::ElseBranch::IfExpr(branch) => ast::Expr::IfExpr(branch),
    }
}

fn diverging_tail(expression: ast::Expr) -> Option<ast::Expr> {
    let expression = unparenthesized(expression)?;
    if let ast::Expr::BlockExpr(block) = &expression
        && block.label().is_none()
        && block.async_token().is_none()
    {
        let list = block.stmt_list()?;
        if let Some(tail) = list.tail_expr() {
            return diverging_tail(tail);
        }
        if let Some(ast::Stmt::ExprStmt(last)) = list.statements().last() {
            return diverging_tail(last.expr()?);
        }
    }
    Some(expression)
}

pub(crate) fn irrefutable_syntax(pattern: &ast::Pat) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other patterns are not proven irrefutable"
    )]
    match pattern {
        ast::Pat::WildcardPat(_) => true,
        ast::Pat::IdentPat(ident) => ident.pat().is_none(),
        ast::Pat::TuplePat(tuple) => tuple.fields().all(|pat| irrefutable_syntax(&pat)),
        _ => false,
    }
}

fn collect_discards(pattern: &ast::Pat, variants: &mut Vec<Ask>) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other patterns may bind data or name nonstandard variants"
    )]
    match pattern {
        ast::Pat::WildcardPat(_)
        | ast::Pat::LiteralPat(_)
        | ast::Pat::RangePat(_)
        | ast::Pat::RestPat(_) => true,
        ast::Pat::PathPat(_) | ast::Pat::IdentPat(_) => {
            if pattern_sites::variant_pattern_name(pattern).as_deref() != Some("None") {
                return false;
            }
            variants.push(pattern_sites::ask(
                pattern,
                Want::StandardVariant(StandardVariant::OptionNone),
            ));
            true
        },
        ast::Pat::TupleStructPat(tuple) => {
            let variant = match pattern_sites::variant_pattern_name(pattern).as_deref() {
                Some("Some") => StandardVariant::OptionSome,
                Some("Ok") => StandardVariant::ResultOk,
                Some("Err") => StandardVariant::ResultErr,
                _ => return false,
            };
            variants.push(pattern_sites::ask(pattern, Want::StandardVariant(variant)));
            tuple.fields().all(|pat| collect_discards(&pat, variants))
        },
        ast::Pat::ParenPat(paren) => paren
            .pat()
            .is_some_and(|pat| collect_discards(&pat, variants)),
        ast::Pat::OrPat(or) => or.pats().all(|pat| collect_discards(&pat, variants)),
        ast::Pat::TuplePat(tuple) => tuple.fields().all(|pat| collect_discards(&pat, variants)),
        ast::Pat::SlicePat(slice) => slice.pats().all(|pat| collect_discards(&pat, variants)),
        _ => false,
    }
}

fn opposite_variants(
    first: &ast::Pat,
    second: &ast::Pat,
) -> Option<(StandardVariant, StandardVariant)> {
    use StandardVariant::{OptionNone, OptionSome, ResultErr, ResultOk};
    let pair = match (
        pattern_sites::variant_pattern_name(first).as_deref(),
        pattern_sites::variant_pattern_name(second).as_deref(),
    ) {
        (Some("None"), Some("Some")) => (OptionNone, OptionSome),
        (Some("Ok"), Some("Err")) => (ResultOk, ResultErr),
        (Some("Err"), Some("Ok")) => (ResultErr, ResultOk),
        _ => return None,
    };
    if let ast::Pat::TupleStructPat(tuple) = first
        && !tuple
            .fields()
            .all(|field| matches!(field, ast::Pat::WildcardPat(_) | ast::Pat::RestPat(_)))
    {
        return None;
    }
    if let ast::Pat::TupleStructPat(tuple) = second
        && !tuple.fields().all(|field| {
            matches!(
                field,
                ast::Pat::WildcardPat(_) | ast::Pat::IdentPat(_) | ast::Pat::RestPat(_)
            )
        })
    {
        return None;
    }
    Some(pair)
}

fn simple_value(expr: ast::Expr) -> Option<ast::Expr> {
    let mut expr = unparenthesized(expr)?;
    while let ast::Expr::BlockExpr(block) = expr {
        let list = block.stmt_list()?;
        if list.statements().next().is_some() {
            return None;
        }
        expr = unparenthesized(list.tail_expr()?)?;
    }
    Some(expr)
}

fn identity(binding: &ast::Pat, pattern: &ast::Pat, value: ast::Expr) -> bool {
    let Some(value) = simple_value(value) else {
        return false;
    };
    let values: Vec<_> = match (binding, value) {
        (ast::Pat::TuplePat(tuple), ast::Expr::TupleExpr(values)) => {
            let values: Vec<_> = values.fields().collect();
            if tuple.fields().count() != values.len()
                || tuple
                    .fields()
                    .any(|pat| matches!(pat, ast::Pat::RestPat(_)))
            {
                return false;
            }
            values
        },
        (ast::Pat::SlicePat(slice), ast::Expr::ArrayExpr(values)) => {
            let ast::ArrayExprKind::ElementList(values) = values.kind() else {
                return false;
            };
            let values: Vec<_> = values.collect();
            if slice.pats().count() != values.len()
                || slice.pats().any(|pat| matches!(pat, ast::Pat::RestPat(_)))
            {
                return false;
            }
            values
        },
        (_, value @ ast::Expr::PathExpr(_)) => vec![value],
        _ => return false,
    };

    let mut names = BTreeSet::new();
    if !collect_bindings(pattern.clone(), &mut names) {
        return false;
    }
    values.into_iter().all(|value| {
        let Some(ast::Expr::PathExpr(path)) = unparenthesized(value) else {
            return false;
        };
        path.path()
            .and_then(|path| path.as_single_name_ref())
            .is_some_and(|name| names.remove(name.text()))
    })
}

fn collect_bindings(pattern: ast::Pat, names: &mut BTreeSet<String>) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other patterns may contain nested bindings"
    )]
    match pattern {
        ast::Pat::IdentPat(binding) => {
            let Some(name) = binding.name() else {
                return false;
            };
            let text = name.text();
            if text.starts_with(|ch: char| ch.is_uppercase()) {
                return false;
            }
            names.insert(text.to_string());
            binding.pat().is_none_or(|pat| collect_bindings(pat, names))
        },
        ast::Pat::OrPat(or) => or
            .pats()
            .next()
            .is_some_and(|pat| collect_bindings(pat, names)),
        pat => pat.syntax().children().all(|child| {
            if let Some(pat) = ast::Pat::cast(child.clone()) {
                return collect_bindings(pat, names);
            }
            if let Some(fields) = ast::RecordPatFieldList::cast(child) {
                return fields
                    .fields()
                    .all(|field| field.pat().is_some_and(|pat| collect_bindings(pat, names)));
            }
            true
        }),
    }
}

fn diverges(expr: &ast::Expr) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other expressions require evidence of the never type"
    )]
    match expr {
        ast::Expr::ReturnExpr(_) | ast::Expr::ContinueExpr(_) | ast::Expr::BreakExpr(_) => true,
        ast::Expr::BlockExpr(block) if block.label().is_none() && block.async_token().is_none() => {
            let Some(list) = block.stmt_list() else {
                return false;
            };
            list.tail_expr().is_some_and(|tail| diverges(&tail))
                || list.statements().any(|statement| {
                    let ast::Stmt::ExprStmt(statement) = statement else {
                        return false;
                    };
                    statement.expr().is_some_and(|expr| diverges(&expr))
                })
        },
        ast::Expr::ParenExpr(expr) => expr.expr().is_some_and(|expr| diverges(&expr)),
        ast::Expr::IfExpr(branch) => {
            branch.condition().is_some_and(|expr| diverges(&expr))
                || (branch
                    .then_branch()
                    .is_some_and(|block| diverges(&ast::Expr::BlockExpr(block)))
                    && branch
                        .else_branch()
                        .is_some_and(|other| diverges(&else_expr(other))))
        },
        ast::Expr::MatchExpr(matching) => {
            if matching.expr().is_some_and(|expr| diverges(&expr)) {
                return true;
            }
            let Some(arms) = pattern_sites::complete_arms(matching) else {
                return false;
            };
            arms.arms().next().is_some()
                && arms.arms().all(|arm| {
                    !pattern_sites::conditional(&arm)
                        && arm.expr().is_some_and(|expr| diverges(&expr))
                })
        },
        _ => false,
    }
}

fn can_use_question_mark(pattern: &ast::Pat, failure: &ast::Expr) -> bool {
    let ast::Pat::TupleStructPat(tuple) = pattern else {
        return false;
    };
    if pattern_sites::variant_pattern_name(pattern).as_deref() != Some("Some")
        || !tuple.fields().all(|field| irrefutable_syntax(&field))
    {
        return false;
    }
    let ast::Expr::BlockExpr(block) = failure else {
        return false;
    };
    let Some(list) = block.stmt_list() else {
        return false;
    };
    let mut statements = list.statements();
    let ret = match (statements.next(), list.tail_expr()) {
        (None, tail) => tail,
        (Some(ast::Stmt::ExprStmt(statement)), None) if statements.next().is_none() => {
            statement.expr()
        },
        _ => None,
    };
    let Some(ast::Expr::ReturnExpr(ret)) = ret else {
        return false;
    };
    let Some(ast::Expr::PathExpr(path)) = ret.expr() else {
        return false;
    };
    path.path()
        .and_then(|path| path.segment())
        .and_then(|segment| segment.name_ref())
        .is_some_and(|name| name.text() == "None")
}

#[cfg(test)]
#[path = "tests/manual_let_else.rs"]
mod tests;
