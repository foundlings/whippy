use crate::cast_lossless::Cast;
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Constant, Facts, Type};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_cast",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(cast: &Cast, facts: &Facts) -> Option<Candidate> {
    if cast.has_macro_tokens() {
        return None;
    }
    if let Some(question) = cast.raw_pointer_question() {
        return matches!(
            facts.answer(question.span, question.want),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: cast.same_type_range(),
            message: "casting raw pointers to the same type and constness is unnecessary",
        });
    }
    let target = cast.target_primitive()?;
    let [source, expression] = cast.asks();
    let source = facts.type_of(source.span)?;
    let output = facts.type_of(expression.span)?;
    if let (Type::Integer(_), Type::Float(float)) = (source, output) {
        if target != float.as_str() {
            return None;
        }
        let question = cast.integer_to_float_literal_question()?;
        let Some(Answer::Constant(Constant::Integer(value))) =
            facts.answer(question.span, question.want)
        else {
            return None;
        };
        let bits = u128::BITS.checked_sub(value.unsigned_abs().leading_zeros())?;
        let mantissa = match float.as_str() {
            "f32" => 23,
            "f64" => 52,
            _ => return None,
        };
        return (bits != 0 && bits <= mantissa).then_some(Candidate {
            lint: &LINT,
            range: cast.range,
            message: "casting an exactly representable integer literal to a float is unnecessary",
        });
    }
    if !cast.is_same_type_source_safe(facts) {
        return None;
    }
    let name = match (source, output) {
        (Type::Integer(left), Type::Integer(right)) if left == right => left,
        (Type::Float(left), Type::Float(right)) if left == right => left,
        _ => return None,
    };
    let message = if cast.is_method_float_cast() {
        match target {
            "f32" => "casting to the same type is unnecessary (`f32` -> `f32`)",
            "f64" => "casting to the same type is unnecessary (`f64` -> `f64`)",
            _ => return None,
        }
    } else {
        "casting to the same type is unnecessary"
    };
    (name == target).then_some(Candidate {
        lint: &LINT,
        range: cast.same_type_range(),
        message,
    })
}

#[cfg(test)]
#[path = "tests/unnecessary_cast.rs"]
mod tests;

use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_evidence::{Ask, Want};

pub struct Edit {
    pub range: TextRange,
    pub question: Ask,
    pub message: String,
    pub replacement: String,
}

impl Edit {
    #[must_use]
    pub fn candidate(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.question.span, self.question.want),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "unnecessary cast",
        })
    }

    #[must_use]
    pub fn written(node: &SyntaxNode) -> Option<Self> {
        Self::lower(&ast::CastExpr::cast(node.clone())?, false, &Some)
    }

    pub fn assertion(
        expr: &ast::Expr,
        source: &dyn Fn(TextRange) -> Option<TextRange>,
        edits: &mut Vec<Self>,
    ) {
        edits.extend(
            expr.syntax()
                .descendants()
                .filter_map(ast::CastExpr::cast)
                .filter_map(|cast| Self::lower(&cast, true, source)),
        );
    }

    fn lower(
        cast: &ast::CastExpr,
        assertion: bool,
        source: &dyn Fn(TextRange) -> Option<TextRange>,
    ) -> Option<Self> {
        let operand = cast.expr()?;
        let target = cast.ty()?;
        let name = target.syntax().text().to_string();
        let mut outer = cast.syntax().clone();
        while let Some(paren) = outer.parent().and_then(ast::ParenExpr::cast) {
            outer = paren.syntax().clone();
        }
        let parent = outer.parent()?;
        let borrowed = ast::RefExpr::can_cast(parent.kind());
        let receiver = ast::MethodCallExpr::cast(parent.clone())
            .is_some_and(|call| call.receiver().is_some_and(|r| r.syntax() == &outer));
        let mut text = operand.syntax().text().to_string();
        let mut literal = false;
        if let ast::Expr::Literal(value) = &operand
            && matches!(value.kind(), ast::LiteralKind::Bool(_))
        {
            if name != "bool" || assertion || borrowed {
                return None;
            }
        } else {
            let ty = crate::cast_input::primitive(target)?;
            #[expect(
                clippy::wildcard_enum_match_arm,
                reason = "Other operand shapes require the general cast check"
            )]
            match &operand {
                ast::Expr::PathExpr(_) if borrowed || assertion => {
                    if borrowed {
                        text = format!("{{ {text} }}");
                    }
                },
                ast::Expr::PrefixExpr(prefix)
                    if prefix.op_kind() == Some(ast::UnaryOp::Deref) && receiver =>
                {
                    text = format!("({text})");
                },
                ast::Expr::ParenExpr(paren)
                    if receiver
                        && matches!(ty, "f32" | "f64")
                        && matches!(paren.expr()?, ast::Expr::BinExpr(_)) =>
                {
                    text = format!("({text})");
                },
                _ => {
                    #[expect(
                        clippy::wildcard_enum_match_arm,
                        reason = "Only operators with known precedence can be unwrapped"
                    )]
                    let (op, inner) = match &operand {
                        ast::Expr::PrefixExpr(p)
                            if p.op_kind() == Some(ast::UnaryOp::Neg)
                                && matches!(p.expr()?, ast::Expr::ParenExpr(_))
                                && ty.starts_with('i') =>
                        {
                            ("-", p.expr()?)
                        },
                        ast::Expr::PrefixExpr(p)
                            if assertion && p.op_kind() == Some(ast::UnaryOp::Not) =>
                        {
                            ("!", p.expr()?)
                        },
                        ast::Expr::Literal(_) if assertion => ("", operand.clone()),
                        _ => return None,
                    };
                    if ty.starts_with('f') || borrowed {
                        return None;
                    }
                    let mut inner = inner;
                    while let ast::Expr::ParenExpr(p) = inner {
                        inner = p.expr()?;
                    }
                    let ast::Expr::Literal(value) = inner else {
                        return None;
                    };
                    let ast::LiteralKind::IntNumber(number) = value.kind() else {
                        return None;
                    };
                    if let Some(suffix) = number.suffix() {
                        if suffix != ty || !assertion {
                            return None;
                        }
                    } else {
                        let digits = number.to_string();
                        if !digits.chars().all(|c| c.is_ascii_digit() || c == '_') {
                            return None;
                        }
                        text = format!("{op}{}_{ty}", digits.trim_end_matches('_'));
                        literal = true;
                    }
                    if receiver && !op.is_empty() {
                        text = format!("({text})");
                    }
                },
            }
        }
        let message = if literal {
            format!("casting integer literal to `{name}` is unnecessary")
        } else {
            format!("casting to the same type is unnecessary (`{name}` -> `{name}`)")
        };
        Some(Self {
            range: source(crate::code_range(&outer))?,
            question: crate::ask(
                source(cast.syntax().text_range())?,
                Want::UnnecessaryCastSource,
            ),
            message,
            replacement: text,
        })
    }
}

/// Retain only the written type and literal class until the worker proves a cast redundant.
pub enum Description {
    Integer(&'static str),
    Float(&'static str),
    Same(&'static str),
    Pointer(String),
}

impl Description {
    #[must_use]
    pub fn lower(node: &SyntaxNode, cast: &Cast) -> Option<Self> {
        let expression = ast::CastExpr::cast(node.clone())?;
        if cast.raw_pointer_question().is_some() {
            let ast::Type::PtrType(pointer) = expression.ty()? else {
                return None;
            };
            return Some(Self::Pointer(pointer_name(&pointer)?));
        }
        let name = cast.target_primitive()?;
        let mut operand = expression.expr()?;
        if let ast::Expr::PrefixExpr(prefix) = &operand
            && prefix.op_kind() == Some(ast::UnaryOp::Neg)
        {
            operand = prefix.expr()?;
        }
        if let ast::Expr::Literal(literal) = operand {
            match literal.kind() {
                // The lexer classifies an integral spelling such as 1f32 as an integer token.
                ast::LiteralKind::IntNumber(n) if matches!(n.suffix(), Some("f32" | "f64")) => {
                    return Some(Self::Float(name));
                },
                ast::LiteralKind::IntNumber(_) => return Some(Self::Integer(name)),
                ast::LiteralKind::FloatNumber(_) => return Some(Self::Float(name)),
                ast::LiteralKind::String(_)
                | ast::LiteralKind::ByteString(_)
                | ast::LiteralKind::CString(_)
                | ast::LiteralKind::Char(_)
                | ast::LiteralKind::Byte(_)
                | ast::LiteralKind::Bool(_) => {},
            }
        }
        Some(Self::Same(name))
    }

    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::Integer(name) => format!("casting integer literal to `{name}` is unnecessary"),
            Self::Float(name) => format!("casting float literal to `{name}` is unnecessary"),
            Self::Same(name) => {
                format!("casting to the same type is unnecessary (`{name}` -> `{name}`)")
            },
            Self::Pointer(name) => format!(
                "casting raw pointers to the same type and constness is unnecessary (`{name}` -> `{name}`)"
            ),
        }
    }
}

fn pointer_name(pointer: &ast::PtrType) -> Option<String> {
    use ast::HasName;
    let ty = pointer.ty()?;
    let mut name = ty.syntax().text().to_string();
    // Qualify a directly declared pointee inside an inline module.
    if let ast::Type::PathType(path) = ty
        && let Some(ident) = path.path()?.as_single_name_ref()
        && let Some(module) = pointer.syntax().ancestors().find_map(ast::Module::cast)
        && module
            .item_list()?
            .syntax()
            .children()
            .filter_map(ast::Struct::cast)
            .any(|item| item.name().is_some_and(|n| n.text() == ident.text()))
    {
        for m in pointer.syntax().ancestors().filter_map(ast::Module::cast) {
            name = format!("{}::{name}", m.name()?);
        }
    }
    let kind = if pointer.mut_token().is_some() {
        "mut"
    } else {
        "const"
    };
    Some(format!("*{kind} {name}"))
}
