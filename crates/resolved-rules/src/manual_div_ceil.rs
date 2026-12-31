use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, ArithOp, BinaryOp, Expr, HasArgList, HasAttrs, HasName, UnaryOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardItem, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_site::location;
use crate::operator_value::{literal_integer, strip};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_div_ceil",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    dividend: TextRange,
    divisor: TextRange,
    adjustment: Adjustment,
    integer_roundings_feature: bool,
    shared_reference_divisor: bool,
    msrv: crate::written_msrv::Msrv,
}

enum Adjustment {
    Literal,
    NegativeLiteral,
    SameLocal(Ask),
    StandardMultiple(Ask),
    MacroLiteral { ask: Ask, one_less: u128 },
}

impl Adjustment {
    fn question(&self) -> Option<Ask> {
        match *self {
            Self::Literal | Self::NegativeLiteral => None,
            Self::SameLocal(ask) | Self::StandardMultiple(ask) => Some(ask),
            Self::MacroLiteral { ask, .. } => Some(ask),
        }
    }
}

impl Site {
    #[must_use]
    pub fn lower(binary: &ast::BinExpr) -> Option<Self> {
        if binary.op_kind()? != BinaryOp::ArithOp(ArithOp::Div)
            || !crate::written_msrv::supports_at(binary.syntax(), (1, 73))
        {
            return None;
        }
        let msrv = crate::written_msrv::inherited(binary.syntax())?;
        let divisor = strip(binary.rhs()?)?;
        if let Some(magnitude) = negative_magnitude(&divisor) {
            return Self::lower_negative(binary, &divisor, magnitude);
        }
        let literal = literal_integer(divisor.clone());
        if literal.is_none()
            && let Some(call) = zero_argument_local_macro(&divisor)
        {
            let Expr::BinExpr(adjustment) = strip(binary.lhs()?)? else {
                return None;
            };
            if adjustment.op_kind()? != BinaryOp::ArithOp(ArithOp::Add) {
                return None;
            }
            let left = strip(adjustment.lhs()?)?;
            let right = strip(adjustment.rhs()?)?;
            let (base, one_less) = if let Some((value, _)) = literal_integer(right.clone()) {
                (left, value)
            } else {
                let (value, _) = literal_integer(left.clone())?;
                (right, value)
            };
            return Some(Self {
                range: location(binary.syntax()),
                dividend: base.syntax().text_range(),
                divisor: divisor.syntax().text_range(),
                adjustment: Adjustment::MacroLiteral {
                    ask: crate::ask(call.syntax().text_range(), Want::Expansion),
                    one_less,
                },
                integer_roundings_feature: crate::operator_site::crate_has_feature(
                    binary.syntax(),
                    "int_roundings",
                ),
                shared_reference_divisor: false,
                msrv,
            });
        }
        if literal.is_some_and(|(value, _)| value == 0)
            || (literal.is_none() && !matches!(divisor, Expr::PathExpr(_)))
        {
            return None;
        }
        let numerator = strip(binary.lhs()?)?;
        let integer_roundings_feature =
            crate::operator_site::crate_has_feature(binary.syntax(), "int_roundings");
        if let Some(proof) = literal.and_then(|factor| standard_multiple(&numerator, factor)) {
            return Some(Self {
                range: location(binary.syntax()),
                dividend: numerator.syntax().text_range(),
                divisor: divisor.syntax().text_range(),
                adjustment: proof,
                integer_roundings_feature,
                shared_reference_divisor: false,
                msrv,
            });
        }
        let Expr::BinExpr(adjustment) = numerator else {
            return None;
        };
        let operation = adjustment.op_kind()?;
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only adjustment by addition or subtraction is supported"
        )]
        let (base, proof) = match operation {
            BinaryOp::ArithOp(ArithOp::Add) => {
                let left = strip(adjustment.lhs()?)?;
                let right = strip(adjustment.rhs()?)?;
                if let Some(proof) = one_less(&right, &divisor, literal) {
                    (left, proof)
                } else {
                    let proof = one_less(&left, &divisor, literal)?;
                    (right, proof)
                }
            },
            BinaryOp::ArithOp(ArithOp::Sub) => {
                let Expr::BinExpr(add) = strip(adjustment.lhs()?)? else {
                    return None;
                };
                if !is_one(&strip(adjustment.rhs()?)?)
                    || add.op_kind()? != BinaryOp::ArithOp(ArithOp::Add)
                {
                    return None;
                }
                let left = strip(add.lhs()?)?;
                let right = strip(add.rhs()?)?;
                if let Some(proof) = same_divisor(&right, &divisor, literal) {
                    (left, proof)
                } else if literal.is_some() {
                    (right, same_divisor(&left, &divisor, literal)?)
                } else {
                    return None;
                }
            },
            _ => return None,
        };
        if matches!(proof, Adjustment::SameLocal(_))
            && base
                .syntax()
                .descendants()
                .any(|node| ast::MacroExpr::can_cast(node.kind()))
        {
            return None;
        }
        let shared_reference_divisor = matches!(&proof, Adjustment::SameLocal(_))
            && shared_unsigned_parameter(binary, &divisor);
        Some(Self {
            range: location(binary.syntax()),
            dividend: base.syntax().text_range(),
            divisor: divisor.syntax().text_range(),
            adjustment: proof,
            integer_roundings_feature,
            shared_reference_divisor,
            msrv,
        })
    }

    fn lower_negative(binary: &ast::BinExpr, divisor: &Expr, magnitude: u128) -> Option<Self> {
        if magnitude == 0 || !written_integer_roundings(binary) {
            return None;
        }
        let expected = magnitude.checked_add(1)?;
        let Expr::BinExpr(adjustment) = strip(binary.lhs()?)? else {
            return None;
        };
        let left = strip(adjustment.lhs()?)?;
        let right = strip(adjustment.rhs()?)?;
        let operation = adjustment.op_kind()?;
        let base = if operation == BinaryOp::ArithOp(ArithOp::Add)
            && negative_magnitude(&right) == Some(expected)
        {
            left
        } else if operation == BinaryOp::ArithOp(ArithOp::Add)
            && negative_magnitude(&left) == Some(expected)
        {
            right
        } else if operation == BinaryOp::ArithOp(ArithOp::Sub)
            && literal_integer(right).is_some_and(|(value, _)| value == expected)
        {
            left
        } else {
            return None;
        };
        if base
            .syntax()
            .descendants()
            .any(|node| ast::MacroExpr::can_cast(node.kind()))
        {
            return None;
        }
        Some(Self {
            range: location(binary.syntax()),
            dividend: base.syntax().text_range(),
            divisor: divisor.syntax().text_range(),
            adjustment: Adjustment::NegativeLiteral,
            integer_roundings_feature: true,
            shared_reference_divisor: false,
            msrv: crate::written_msrv::inherited(binary.syntax())?,
        })
    }

    /// Apply Clippy's effective MSRV after the nearest written item override.
    #[must_use]
    pub fn supports_msrv(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        match self.msrv {
            crate::written_msrv::Msrv::Explicit(major, minor) => (major, minor) >= (1, 73),
            crate::written_msrv::Msrv::Unspecified => match configured {
                Some(text) => crate::written_msrv::parse(text).is_some_and(|v| v >= (1, 73)),
                None => manifest.is_none_or(|v| v >= (1, 73)),
            },
        }
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![
            crate::ask(self.dividend, Want::Type),
            crate::ask(self.divisor, Want::Type),
        ];
        if let Some(ask) = self.adjustment.question() {
            asks.push(ask);
        }
        asks
    }

    pub fn literal_macro_target(&self) -> Option<TextRange> {
        match &self.adjustment {
            Adjustment::MacroLiteral { ask, .. } => Some(TextRange::new(
                ra_ap_syntax::TextSize::from(ask.span.start),
                ra_ap_syntax::TextSize::from(ask.span.end),
            )),
            _ => None,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if let Some(ask) = self.adjustment.question()
            && !matches!(self.adjustment, Adjustment::MacroLiteral { .. })
            && !facts.holds(ask.span, ask.want)
        {
            return None;
        }
        if let Adjustment::MacroLiteral { ask, one_less } = &self.adjustment {
            let expected = one_less.checked_add(1)?;
            let expansion = facts.expansion(ask.span)?;
            if expansion
                .integer_literals
                .iter()
                .filter(|literal| literal.at == ask.span && literal.magnitude == expected)
                .count()
                != 1
            {
                return None;
            }
        }
        let dividend = facts.type_of(crate::ask(self.dividend, Want::Type).span)?;
        let divisor = facts.type_of(crate::ask(self.divisor, Want::Type).span)?;
        let divisor_type = match &divisor {
            Type::Reference(inner) if self.shared_reference_divisor => {
                if !matches!(inner.as_ref(), Type::Integer(name) if name.starts_with('u')) {
                    return None;
                }
                inner.as_ref()
            },
            other => other,
        };
        if dividend != divisor_type || !matches!(dividend, Type::Integer(_)) {
            return None;
        }
        let signed = matches!(divisor_type, Type::Integer(name) if name.starts_with('i'));
        if (signed && !self.integer_roundings_feature)
            || (matches!(self.adjustment, Adjustment::NegativeLiteral) && !signed)
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual implementation of `div_ceil`",
        })
    }
}

fn zero_argument_local_macro(expression: &Expr) -> Option<ast::MacroCall> {
    let Expr::MacroExpr(expression) = expression else {
        return None;
    };
    let call = expression.macro_call()?;
    let path = call.path()?;
    if path.qualifier().is_some()
        || path.coloncolon_token().is_some()
        || !call.token_tree().is_some_and(|tree| {
            matches!(
                tree.syntax().text().to_string().as_str(),
                "()" | "[]" | "{}"
            )
        })
    {
        return None;
    }
    Some(call)
}

fn shared_unsigned_parameter(binary: &ast::BinExpr, divisor: &Expr) -> bool {
    let Expr::PathExpr(path_expr) = divisor else {
        return false;
    };
    let Some(name) = path_expr.path().and_then(|path| path.as_single_name_ref()) else {
        return false;
    };
    let written_name = name.text();
    let Some(function) = binary.syntax().ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    let Some(body) = function.body() else {
        return false;
    };
    let Some(parameter) = function.param_list().and_then(|parameters| {
        parameters.params().find(|parameter| {
            matches!(parameter.pat(), Some(ast::Pat::IdentPat(binding))
                if binding.pat().is_none()
                    && binding.ref_token().is_none()
                    && binding.mut_token().is_none()
                    && binding.name().is_some_and(|binding| binding.text() == written_name))
        })
    }) else {
        return false;
    };
    if parameter.attrs().next().is_some() {
        return false;
    }
    let Some(ty) = parameter.ty() else {
        return false;
    };
    let Some(inner) = crate::written_types::shared_reference(&ty) else {
        return false;
    };
    let ast::Type::PathType(path) = inner else {
        return false;
    };
    let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
        return false;
    };
    matches!(name.text(), "u8" | "u16" | "u32" | "u64" | "u128" | "usize")
        && !body
            .syntax()
            .descendants()
            .filter_map(ast::IdentPat::cast)
            .any(|binding| {
                binding
                    .name()
                    .is_some_and(|binding| binding.text() == written_name)
            })
}

fn negative_magnitude(expression: &Expr) -> Option<u128> {
    let Expr::PrefixExpr(prefix) = expression else {
        return None;
    };
    if prefix.op_kind()? != UnaryOp::Neg {
        return None;
    }
    Some(literal_integer(strip(prefix.expr()?)?)?.0)
}

fn written_integer_roundings(binary: &ast::BinExpr) -> bool {
    binary
        .syntax()
        .ancestors()
        .find_map(ast::SourceFile::cast)
        .is_some_and(|source| {
            source
                .attrs()
                .filter_map(|attribute| attribute.as_simple_call())
                .any(|(name, arguments)| {
                    name == "feature"
                        && arguments
                            .syntax()
                            .children_with_tokens()
                            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
                            .any(|token| token.text() == "int_roundings")
                })
        })
}

fn standard_multiple(numerator: &Expr, expected: (u128, bool)) -> Option<Adjustment> {
    let mut arguments;
    let name;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only methods and associated function calls can round to a multiple"
    )]
    match numerator {
        Expr::MethodCallExpr(call) => {
            name = call.name_ref()?;
            arguments = call.arg_list()?.args();
        },
        Expr::CallExpr(call) => {
            let Expr::PathExpr(path) = call.expr()? else {
                return None;
            };
            name = path.path()?.segment()?.name_ref()?;
            arguments = call.arg_list()?.args();
            arguments.next()?;
        },
        _ => return None,
    }
    if name.text() != "next_multiple_of" {
        return None;
    }
    let factor = strip(arguments.next()?)?;
    if arguments.next().is_some()
        || literal_integer(factor).is_none_or(|(value, _)| value != expected.0)
        || numerator
            .syntax()
            .descendants()
            .any(|node| ast::MacroExpr::can_cast(node.kind()))
    {
        return None;
    }
    Some(Adjustment::StandardMultiple(crate::ask(
        numerator.syntax().text_range(),
        Want::StandardItem(StandardItem::IntegerNextMultipleOf),
    )))
}

fn is_one(expr: &Expr) -> bool {
    literal_integer(expr.clone()).is_some_and(|(value, _)| value == 1)
}

fn same_divisor(
    adjusted: &Expr,
    divisor: &Expr,
    literal: Option<(u128, bool)>,
) -> Option<Adjustment> {
    if let Some(expected) = literal {
        return (literal_integer(adjusted.clone()) == Some(expected))
            .then_some(Adjustment::Literal);
    }
    let (Expr::PathExpr(adjusted), Expr::PathExpr(divisor)) = (adjusted, divisor) else {
        return None;
    };
    if adjusted.path()?.as_single_name_ref()?.text() != divisor.path()?.as_single_name_ref()?.text()
    {
        return None;
    }
    let divisor = crate::ask(divisor.syntax().text_range(), Want::Type).span;
    Some(Adjustment::SameLocal(crate::ask(
        adjusted.syntax().text_range(),
        Want::SameLocal(divisor),
    )))
}

fn one_less(expr: &Expr, divisor: &Expr, literal: Option<(u128, bool)>) -> Option<Adjustment> {
    if let Some((denominator, suffix)) = literal
        && literal_integer(expr.clone()).is_some_and(|(value, written_suffix)| {
            value.checked_add(1) == Some(denominator) && written_suffix == suffix
        })
    {
        return Some(Adjustment::Literal);
    }
    let Expr::BinExpr(subtraction) = expr else {
        return None;
    };
    if subtraction.op_kind()? != BinaryOp::ArithOp(ArithOp::Sub)
        || !is_one(&strip(subtraction.rhs()?)?)
    {
        return None;
    }
    same_divisor(&strip(subtraction.lhs()?)?, divisor, literal)
}

#[cfg(test)]
#[path = "tests/manual_div_ceil.rs"]
mod tests;
