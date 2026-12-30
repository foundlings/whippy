//! Replace an identity branch and a constant fallback with unwrap_or.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Constant, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_unwrap_or",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

use crate::pattern_sites::ask;

pub struct Site {
    pub range: TextRange,
    required: Vec<Ask>,
    default_fallback: bool,
    some_type: Ask,
    none_type: Ask,
    arithmetic: Option<Ask>,
    message: &'static str,
    replacement: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::Expr::cast(node.clone())?;
        if crate::constant_context::contains(node) {
            return None;
        }
        let branch = support::Branch::lower(&expression)?;
        let (variant, message) = if support::is_variant_name(&branch.pattern, "Ok") {
            ("Ok", "this pattern reimplements `Result::unwrap_or`")
        } else {
            ("Some", "this pattern reimplements `Option::unwrap_or`")
        };
        let (name, success) = support::unwrapped_binding(&branch.pattern, variant)?;
        let value = support::plain_expr(branch.success)?;
        if !support::same_written_name(&value, &name) {
            return None;
        }
        let fallback = support::plain_expr(branch.failure)?;
        let arithmetic = match &fallback {
            ast::Expr::Literal(_) => None,
            ast::Expr::BinExpr(_) | ast::Expr::PrefixExpr(_) => {
                Some(ask(&fallback, Want::DirectConstant))
            },
            _ => return None,
        };
        let some_type = ask(&value, Want::Type);
        let none_type = ask(&fallback, Want::Type);
        let input = ask(&branch.input, Want::Type).span;
        let mut required = vec![success, ask(&expression, Want::MovableFallbackInput(input))];
        if matches!(&fallback,ast::Expr::Literal(lit) if matches!(lit.kind(),ast::LiteralKind::String(_)))
        {
            // Expected reference types can introduce a reborrow. Restrict
            // suggestions to statements and untyped local initializers.
            let parent = node.parent()?;
            if !ast::ExprStmt::can_cast(parent.kind())
                && !ast::LetStmt::cast(parent).is_some_and(|stmt| stmt.ty().is_none())
            {
                return None;
            }
            // A literal is a shared &str. Compare the referent independently
            // of its lifetime, keeping the exact reference depth check below.
            required.push(ask(&fallback, Want::SameReferent(some_type.span)));
        } else {
            required.push(ask(&value, Want::UnadjustedExpression));
            required.push(ask(&value, Want::SameType(none_type.span)));
        }
        required.extend(branch.fallback);
        let receiver = match &branch.input {
            ast::Expr::CastExpr(_)
            | ast::Expr::BinExpr(_)
            | ast::Expr::PrefixExpr(_)
            | ast::Expr::RangeExpr(_) => format!("({})", branch.input.syntax()),
            other => other.syntax().to_string(),
        };
        let text = fallback.syntax().to_string();
        let argument = if text.contains('\n') && arithmetic.is_some() {
            reindent(node, &text)
        } else {
            text
        };
        let call = format!("{receiver}.unwrap_or({argument})");
        Some(Self {
            range: branch.range,
            required,
            default_fallback: support::simple_default_literal(&fallback),
            some_type,
            none_type,
            arithmetic,
            message,
            replacement: if branch.braces {
                format!("{{ {call} }}")
            } else {
                call
            },
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.required
            .iter()
            .copied()
            .chain([self.some_type, self.none_type])
            .chain(self.arithmetic)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, default_lint_enabled: bool) -> Option<(Candidate, &str)> {
        if self.default_fallback && default_lint_enabled
            || !self.required.iter().all(|q| holds(facts, *q))
            || facts.type_of(self.some_type.span)? != facts.type_of(self.none_type.span)?
            || self.arithmetic.is_some_and(|q| {
                !matches!(
                    facts.answer(q.span, q.want),
                    Some(Answer::Constant(Constant::Integer(_)))
                )
            })
        {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: self.message,
            },
            &self.replacement,
        ))
    }
}

fn reindent(node: &SyntaxNode, text: &str) -> String {
    let mut previous = node.first_token().and_then(|t| t.prev_token());
    let mut indent = String::new();
    while let Some(token) = previous {
        if let Some((_, line)) = token.text().rsplit_once('\n') {
            indent = line.chars().take_while(|c| c.is_whitespace()).collect();
            break;
        }
        previous = token.prev_token();
    }
    let mut lines = text.split('\n');
    let mut result = lines.next().unwrap_or_default().to_owned();
    let common = lines
        .clone()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.len() - s.trim_start().len())
        .min()
        .unwrap_or(0);
    for line in lines {
        result.push('\n');
        if !line.trim().is_empty() {
            result.push_str(&indent);
            result.push_str(line.get(common..).unwrap_or(line));
        }
    }
    result
}

#[cfg(test)]
#[path = "tests/manual_unwrap_or.rs"]
mod tests;
