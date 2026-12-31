use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, Span, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::enum_clike_unportable_variant",
    groups: &["clippy::correctness", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Deny,
};

#[derive(Clone, Copy)]
enum Repr {
    Inferred,
    Isize,
    Usize,
    Other,
}

pub struct Site {
    pub range: TextRange,
    value: Span,
    repr: Repr,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Vec<Self> {
        let Some(enumeration) = ast::Enum::cast(node.clone()) else {
            return Vec::new();
        };
        let repr = enumeration_repr(&enumeration);
        if matches!(repr, Repr::Other) {
            return Vec::new();
        }
        enumeration
            .variant_list()
            .into_iter()
            .flat_map(|variants| variants.variants())
            .filter_map(move |variant| {
                let expression = variant.const_arg()?.expr()?;
                if !matches!(expression, ast::Expr::BinExpr(_) | ast::Expr::PathExpr(_)) {
                    return None;
                }
                let span = expression.syntax().text_range();
                Some(Self {
                    range: crate::item_span(variant.syntax())?,
                    value: Span {
                        start: span.start().into(),
                        end: span.end().into(),
                    },
                    repr,
                })
            })
            .collect()
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.value,
            want: Want::DirectConstant,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Answer::Constant(Constant::Integer(value)) =
            facts.answer(self.value, Want::DirectConstant)?
        else {
            return None;
        };
        let unportable = match self.repr {
            Repr::Usize => *value > i128::from(u32::MAX),
            Repr::Isize | Repr::Inferred => {
                *value < i128::from(i32::MIN) || *value > i128::from(i32::MAX)
            },
            Repr::Other => false,
        };
        unportable.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "C-like enum variant discriminant is not portable to 32-bit targets",
        })
    }
}

pub fn check(node: &SyntaxNode) -> impl Iterator<Item = Candidate> + use<> {
    let enumeration = ast::Enum::cast(node.clone());
    enumeration
        .into_iter()
        .flat_map(|enumeration| enumeration.variant_list())
        .flat_map(|variants| variants.variants())
        .filter_map(|variant| {
            let expression = variant.const_arg()?.expr()?;
            let repr = enumeration_repr(&ast::Enum::cast(node.clone())?);
            let should_report = is_unportable(&expression, repr)?;
            should_report.then_some(Candidate {
                lint: &LINT,
                range: crate::item_span(variant.syntax())?,
                message: "C-like enum variant discriminant is not portable to 32-bit targets",
            })
        })
        .collect::<Vec<_>>()
        .into_iter()
}

fn is_unportable(expression: &ast::Expr, repr: Repr) -> Option<bool> {
    let negative = matches!(expression, ast::Expr::PrefixExpr(_));
    let literal = if let ast::Expr::PrefixExpr(prefix) = expression {
        if prefix.op_kind()? != ast::UnaryOp::Neg {
            return None;
        }
        prefix.expr()?
    } else {
        expression.clone()
    };
    let ast::Expr::Literal(literal) = literal else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    let Ok(value) = number.value() else {
        return None;
    };
    Some(match repr {
        Repr::Usize => !negative && value > u128::from(u32::MAX),
        Repr::Isize | Repr::Inferred => {
            value
                > if negative {
                    2_147_483_648u128
                } else {
                    2_147_483_647u128
                }
        },
        Repr::Other => false,
    })
}

fn enumeration_repr(enumeration: &ast::Enum) -> Repr {
    for attribute in enumeration.attrs() {
        let text = attribute.syntax().text().to_string();
        if text.starts_with("#[repr(") {
            if text.contains("usize") {
                return Repr::Usize;
            }
            if text.contains("isize") {
                return Repr::Isize;
            }
            return Repr::Other;
        }
    }
    Repr::Inferred
}

#[cfg(test)]
#[path = "tests/enum_clike_unportable_variant.rs"]
mod tests;
