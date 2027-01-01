//! Detect standard raw constructors given the same simple length and capacity.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::same_length_and_capacity",
    groups: &["clippy::all", "clippy::default", "clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
}

#[derive(PartialEq, Eq)]
enum SimpleValue {
    Path(String),
    Integer(String),
    Addition(Box<Self>, Box<Self>),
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
        let arguments = call.arg_list()?.args().collect::<Vec<_>>();
        if arguments.len() != 3 {
            return None;
        }
        let length = simple_value(arguments.get(1)?.clone())?;
        let capacity = simple_value(arguments.get(2)?.clone())?;
        (length == capacity).then_some(Self {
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
            owner: Owner::Inherent {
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
            }
            ("string::String", "from_raw_parts") => {
                "usage of `String::from_raw_parts` with the same expression for length and capacity"
            }
            _ => return None,
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

fn simple_value(expr: ast::Expr) -> Option<SimpleValue> {
    let expr = ungroup(expr)?;
    match expr {
        ast::Expr::PathExpr(path) => Some(SimpleValue::Path(path.path()?.syntax().text().to_string())),
        ast::Expr::Literal(literal) => {
            let ast::LiteralKind::IntNumber(_) = literal.kind() else {
                return None;
            };
            Some(SimpleValue::Integer(
                literal.syntax().text().to_string().replace('_', ""),
            ))
        }
        ast::Expr::BinExpr(binary)
            if binary.op_kind()? == ast::BinaryOp::ArithOp(ast::ArithOp::Add) =>
        {
            Some(SimpleValue::Addition(
                Box::new(simple_value(binary.lhs()?)?),
                Box::new(simple_value(binary.rhs()?)?),
            ))
        }
        _ => None,
    }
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
