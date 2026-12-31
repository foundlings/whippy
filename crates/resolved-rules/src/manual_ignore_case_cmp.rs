use crate::string_sites::{peel, range};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, BinaryOp, CmpOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, AsciiArgument, Ask, Facts, Want};
use ra_ap_syntax::{TextRange, ast::HasArgList};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_ignore_case_cmp",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[derive(PartialEq, Eq)]
enum Direction {
    Lower,
    Upper,
}

enum Operand {
    Conversion {
        direction: Direction,
        question: Ask,
        receiver: String,
    },
    Literal {
        mode: AsciiArgument,
        text: String,
    },
}

impl Operand {
    fn lower(expr: ast::Expr) -> Option<Self> {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only literals and case conversion calls are supported comparison operands"
        )]
        match peel(expr)? {
            ast::Expr::MethodCallExpr(call) if call.arg_list()?.args().next().is_none() => {
                let direction = match call.name_ref()?.text() {
                    "to_ascii_lowercase" => Direction::Lower,
                    "to_ascii_uppercase" => Direction::Upper,
                    _ => return None,
                };
                Some(Self::Conversion {
                    direction,
                    question: crate::ask(call.syntax().text_range(), Want::AsciiComparison),
                    receiver: call.receiver()?.syntax().to_string(),
                })
            },
            ast::Expr::Literal(literal) => {
                let mode = match literal.kind() {
                    ast::LiteralKind::Char(_) | ast::LiteralKind::Byte(_) => AsciiArgument::Borrow,
                    ast::LiteralKind::String(_) | ast::LiteralKind::ByteString(_) => {
                        AsciiArgument::Direct
                    },
                    ast::LiteralKind::CString(_)
                    | ast::LiteralKind::IntNumber(_)
                    | ast::LiteralKind::FloatNumber(_)
                    | ast::LiteralKind::Bool(_) => return None,
                };
                Some(Self::Literal {
                    mode,
                    text: literal.syntax().to_string(),
                })
            },
            _ => None,
        }
    }

    fn question(&self) -> Option<Ask> {
        match self {
            Self::Conversion { question, .. } => Some(*question),
            Self::Literal { .. } => None,
        }
    }

    fn resolve(&self, facts: &Facts) -> Option<(&str, AsciiArgument)> {
        match self {
            Self::Literal { mode, text } => Some((text, *mode)),
            Self::Conversion {
                question, receiver, ..
            } => {
                let Answer::AsciiComparison(Some(mode)) =
                    facts.answer(question.span, question.want)?
                else {
                    return None;
                };
                Some((receiver, *mode))
            },
        }
    }
}

pub struct Site {
    pub range: TextRange,
    left: Operand,
    right: Operand,
    negated: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let binary = ast::BinExpr::cast(node.clone())?;
        let BinaryOp::CmpOp(CmpOp::Eq { negated }) = binary.op_kind()? else {
            return None;
        };
        let left = Operand::lower(binary.lhs()?)?;
        let right = Operand::lower(binary.rhs()?)?;
        match (&left, &right) {
            (Operand::Literal { .. }, Operand::Literal { .. }) => return None,
            (
                Operand::Conversion { direction: a, .. },
                Operand::Conversion { direction: b, .. },
            ) if a != b => return None,
            _ => {},
        }
        Some(Self {
            range: range(&binary),
            left,
            right,
            negated,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        self.left
            .question()
            .into_iter()
            .chain(self.right.question())
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String)> {
        let (left, _) = self.left.resolve(facts)?;
        let (right, mode) = self.right.resolve(facts)?;
        let prefix = if self.negated { "!" } else { "" };
        let borrow = match mode {
            AsciiArgument::Direct => "",
            AsciiArgument::Borrow => "&",
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "manual case-insensitive ASCII comparison",
            },
            format!("{prefix}{left}.eq_ignore_ascii_case({borrow}{right})"),
        ))
    }
}

#[cfg(test)]
#[path = "tests/manual_ignore_case_cmp.rs"]
mod tests;
