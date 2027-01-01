//! Manual integer bounds before checked primitive conversions.
use ra_ap_syntax::{AstNode, ast::HasArgList, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
#[cfg(test)]
use whippy_evidence::Answer;
use whippy_evidence::{Ask, Facts, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::checked_conversions",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

const UNSIGNED: [&str; 6] = ["u8", "u16", "u32", "u64", "u128", "usize"];
const SIGNED: [&str; 6] = ["i8", "i16", "i32", "i64", "i128", "isize"];
const INTEGERS: [&str; 12] = [
    "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize",
];

pub struct Site {
    pub range: TextRange,
    value: Ask,
    bound: Ask,
    evidence: Vec<Ask>,
    form: Form,
    replacement: String,
}

enum Form {
    Upper,
    Both,
}

struct Limit {
    primitive: String,
    evidence: Ask,
    widened: Ask,
}

fn peel(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?
    }
    Some(expr)
}

fn limit(expr: ast::Expr, maximum: bool) -> Option<Limit> {
    let expr = peel(expr)?;
    let widened = ask(expr.syntax().text_range(), Want::Type);
    let value = match expr {
        ast::Expr::CastExpr(cast)
            if INTEGERS.contains(&cast.ty()?.syntax().text().to_string().as_str()) =>
        {
            cast.expr()?
        },
        ast::Expr::CallExpr(call) => {
            let path = call.expr()?.syntax().text().to_string();
            if !INTEGERS.contains(&path.strip_suffix("::from")?) {
                return None;
            }
            let mut args = call.arg_list()?.args();
            let first = args.next()?;
            if args.next().is_some() {
                return None;
            }
            first
        },
        _ => return None,
    };
    let text = value.syntax().text().to_string();
    let (primitive, member) = text.split_once("::")?;
    if !INTEGERS.contains(&primitive)
        || !(if maximum {
            matches!(member, "MAX" | "max_value()")
        } else {
            matches!(member, "MIN" | "min_value()")
        })
    {
        return None;
    }
    Some(Limit {
        primitive: primitive.to_owned(),
        evidence: ask(value.syntax().text_range(), Want::IntegerBoundary),
        widened,
    })
}

fn ordered(expr: ast::Expr) -> Option<(ast::Expr, ast::Expr)> {
    let ast::Expr::BinExpr(bin) = peel(expr)? else {
        return None;
    };
    match bin.op_token()?.text() {
        "<=" => Some((bin.lhs()?, bin.rhs()?)),
        ">=" => Some((bin.rhs()?, bin.lhs()?)),
        _ => None,
    }
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expr = ast::BinExpr::cast(node.clone())?;
        if in_const_context(node) {
            return None;
        }
        match expr.op_token()?.text() {
            "&&" => {
                let first = ordered(expr.lhs()?)?;
                let second = ordered(expr.rhs()?)?;
                Self::from_bounds(node, &first, Some(&second))
                    .or_else(|| Self::from_bounds(node, &second, Some(&first)))
            },
            "<=" | ">=" => Self::from_bounds(node, &ordered(ast::Expr::BinExpr(expr))?, None),
            _ => None,
        }
    }
    fn from_bounds(
        node: &SyntaxNode,
        upper: &(ast::Expr, ast::Expr),
        lower: Option<&(ast::Expr, ast::Expr)>,
    ) -> Option<Self> {
        let ast::Expr::PathExpr(path) = &upper.0 else {
            return None;
        };
        let local = path.path()?.as_single_name_ref()?;
        let range = path.syntax().text_range();
        let high = limit(upper.1.clone(), true)?;
        let mut evidence = vec![high.evidence];
        let form = if let Some((min, other)) = lower {
            if !matches!(other, ast::Expr::PathExpr(_))
                || other.syntax().text() != path.syntax().text()
            {
                return None;
            }
            evidence.push(ask(
                range,
                Want::SameLocal(crate::span(other.syntax().text_range())),
            ));
            if UNSIGNED.contains(&high.primitive.as_str()) {
                if min.syntax().text() != "0" {
                    return None;
                }
            } else {
                let low = limit(min.clone(), false)?;
                if high.primitive != low.primitive {
                    return None;
                }
                evidence.push(low.evidence);
            }
            Form::Both
        } else {
            evidence.push(ask(range, Want::Parameter));
            Form::Upper
        };
        Some(Self {
            range: node.text_range(),
            value: ask(range, Want::Type),
            bound: high.widened,
            evidence,
            form,
            replacement: format!("{}::try_from({}).is_ok()", high.primitive, local.text()),
        })
    }
    pub fn asks(&self) -> Vec<Ask> {
        self.evidence
            .iter()
            .copied()
            .chain([self.value, self.bound])
            .collect()
    }
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Type::Integer(ty) = facts.type_of(self.value.span)? else {
            return None;
        };
        let allowed = match self.form {
            Form::Upper => &UNSIGNED,
            Form::Both => &SIGNED,
        };
        if !allowed.contains(&ty.as_str())
            || facts.type_of(self.value.span) != facts.type_of(self.bound.span)
            || !self.evidence.iter().all(|q| facts.holds(q.span, q.want))
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "checked cast can be simplified",
        })
    }
    pub fn edit(&self) -> crate::SourceEdit {
        crate::SourceEdit {
            range: self.range,
            replacement: self.replacement.clone(),
        }
    }
}

fn in_const_context(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        matches!(
            ancestor.kind(),
            SyntaxKind::CONST
                | SyntaxKind::STATIC
                | SyntaxKind::CONST_ARG
                | SyntaxKind::ARRAY_TYPE
                | SyntaxKind::VARIANT
        ) || ast::Fn::cast(ancestor.clone()).is_some_and(|function| {
            function
                .syntax()
                .children_with_tokens()
                .any(|child| child.kind() == SyntaxKind::CONST_KW)
        })
    })
}
fn ask(range: TextRange, want: Want) -> Ask {
    Ask {
        span: Span {
            start: range.start().into(),
            end: range.end().into(),
        },
        want,
    }
}
#[cfg(test)]
#[path = "tests/checked_conversions.rs"]
mod tests;
