use crate::{SourceEdit, ask, cast_lossless::fixed_integer};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_type_cast",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    type_range: TextRange,
    initializer: Initializer,
    source: &'static str,
    target_question: Ask,
}

#[derive(Clone, Copy)]
struct Initializer {
    magnitude: u128,
    negative: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let statement = ast::LetStmt::cast(node.clone())?;
        if statement.syntax().ancestors().any(|ancestor| {
            ast::MacroCall::can_cast(ancestor.kind())
        }) {
            return None;
        }
        let ty = statement.ty()?;
        let source = ty.syntax().text().to_string();
        let source_name = match source.as_str() {
            "i8" => "i8",
            "i16" => "i16",
            "i32" => "i32",
            "i64" => "i64",
            "i128" => "i128",
            "u8" => "u8",
            "u16" => "u16",
            "u32" => "u32",
            "u64" => "u64",
            "u128" => "u128",
            "isize" => "isize",
            "usize" => "usize",
            _ => return None,
        };
        let initializer = literal_initializer(statement.initializer()?)?;
        let question = ask(statement.syntax().text_range(), Want::IntegerCastTarget);
        Some(Self {
            range: ty.syntax().text_range(),
            type_range: ty.syntax().text_range(),
            initializer,
            source: source_name,
            target_question: question,
        })
    }

    #[must_use]
    pub fn target_question(&self) -> Ask {
        self.target_question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, SourceEdit)> {
        let Answer::Type(target @ Type::Integer(_)) = facts.answer(
            self.target_question.span,
            self.target_question.want,
        )?
        else {
            return None;
        };
        let Type::Integer(target_name) = target else {
            return None;
        };
        if target_name == self.source || !self.fits(target_name) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.type_range,
                message: "this binding is always cast to another integer type",
            },
            SourceEdit {
                range: self.type_range,
                replacement: target_name.clone(),
            },
        ))
    }

    fn fits(&self, target: &str) -> bool {
        let (sign, bits) =
            if let Some((sign, bits)) = fixed_integer(&Type::Integer(target.to_owned())) {
                (sign, bits)
            } else {
                match target {
                    // The smallest pointer width supported by Rust is 16 bits.
                    // A portable suggestion must fit that target as well.
                    "usize" => (crate::cast_lossless::Signedness::Unsigned, 16),
                    "isize" => (crate::cast_lossless::Signedness::Signed, 16),
                    _ => return false,
                }
            };
        if self.initializer.negative {
            if sign == crate::cast_lossless::Signedness::Unsigned {
                return false;
            }
            return self.initializer.magnitude <= (1_u128 << (bits - 1));
        }
        match sign {
            crate::cast_lossless::Signedness::Unsigned => {
                bits == 128 || self.initializer.magnitude < (1_u128 << bits)
            },
            crate::cast_lossless::Signedness::Signed => {
                self.initializer.magnitude < (1_u128 << (bits - 1))
            },
        }
    }
}

fn literal_initializer(expression: ast::Expr) -> Option<Initializer> {
    let (expression, negative) = if let ast::Expr::PrefixExpr(prefix) = expression {
        if prefix.op_kind()? != ast::UnaryOp::Neg {
            return None;
        }
        (prefix.expr()?, true)
    } else {
        (expression, false)
    };
    let ast::Expr::Literal(literal) = expression else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    if number.suffix().is_some() {
        return None;
    }
    Some(Initializer {
        magnitude: number.value().ok()?,
        negative,
    })
}

#[cfg(test)]
#[path = "tests/needless_type_cast.rs"]
mod tests;
