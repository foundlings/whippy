//! Detect standard raw constructors given the same simple length and capacity.
use ra_ap_syntax::{
    AstNode, AstToken, SyntaxNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::same_length_and_capacity",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let path = match call.expr()? {
            ast::Expr::PathExpr(path) => path.path()?,
            _ => return None,
        };
        let last = path.segments().last()?;
        if last.name_ref()?.text() != "from_raw_parts" {
            return None;
        }
        let mut arguments = call.arg_list()?.args();
        let _pointer = arguments.next()?;
        let length = arguments.next()?;
        let capacity = arguments.next()?;
        if arguments.next().is_some() || !same_value(length, capacity)? {
            return None;
        }
        Some(Self {
            range: call.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::Definition)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Definition::Method {
            owner:
                Owner::Inherent {
                    origin: Origin::Builtin,
                    path,
                },
            name,
        } = facts.definition(crate::span(self.range))?
        else {
            return None;
        };
        let message = match (path.as_str(), name.as_str()) {
            ("vec::Vec", "from_raw_parts") => {
                "usage of `Vec::from_raw_parts` with the same expression for length and capacity"
            },
            ("string::String", "from_raw_parts") => {
                "usage of `String::from_raw_parts` with the same expression for length and capacity"
            },
            _ => return None,
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

fn same_value(left: ast::Expr, right: ast::Expr) -> Option<bool> {
    let mut pending = vec![(left, right)];
    while let Some((left, right)) = pending.pop() {
        match (ungroup(left)?, ungroup(right)?) {
            (ast::Expr::PathExpr(a), ast::Expr::PathExpr(b)) => {
                if a.path()?.syntax().text() != b.path()?.syntax().text() {
                    return Some(false);
                }
            },
            (ast::Expr::Literal(a), ast::Expr::Literal(b)) => {
                let (ast::LiteralKind::IntNumber(a), ast::LiteralKind::IntNumber(b)) =
                    (a.kind(), b.kind())
                else {
                    return None;
                };
                if a.syntax().text().chars().filter(|c| *c != '_').ne(b
                    .syntax()
                    .text()
                    .chars()
                    .filter(|c| *c != '_'))
                {
                    return Some(false);
                }
            },
            (ast::Expr::BinExpr(a), ast::Expr::BinExpr(b))
                if a.op_kind()? == ast::BinaryOp::ArithOp(ast::ArithOp::Add)
                    && b.op_kind()? == a.op_kind()? =>
            {
                pending.push((a.lhs()?, b.lhs()?));
                pending.push((a.rhs()?, b.rhs()?));
            },
            _ => return None,
        }
    }
    Some(true)
}

fn ungroup(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    Some(expr)
}

#[cfg(test)]
#[path = "tests/same_length_and_capacity.rs"]
mod tests;
