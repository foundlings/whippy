use crate::collection_expression::{small_integer, SmallInteger, method};
use ra_ap_syntax::{
    ast::{self, HasArgList},
    AstNode, SyntaxNode, TextRange,
};
use whippy_candidate::Candidate;
use whippy_evidence::{collection_use::CollectionUse, Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::len_zero",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    call: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        use ast::{BinaryOp, CmpOp};
        let binary = ast::BinExpr::cast(node.clone())?;
        let (left, right) = (binary.lhs()?, binary.rhs()?);
        let op = binary.op_kind()?;
        let find = |length, limit, reversed| {
            let allowed = match (op, reversed) {
                (BinaryOp::CmpOp(CmpOp::Eq { .. }), _)
                | (
                    BinaryOp::CmpOp(CmpOp::Ord {
                        ordering: ast::Ordering::Greater,
                        strict: true,
                    }),
                    false,
                )
                | (
                    BinaryOp::CmpOp(CmpOp::Ord {
                        ordering: ast::Ordering::Less,
                        strict: true,
                    }),
                    true,
                ) => SmallInteger::Zero,
                (
                    BinaryOp::CmpOp(
                        CmpOp::Ord {
                            ordering: ast::Ordering::Less,
                            strict: true,
                        }
                        | CmpOp::Ord {
                            ordering: ast::Ordering::Greater,
                            strict: false,
                        },
                    ),
                    false,
                )
                | (
                    BinaryOp::CmpOp(
                        CmpOp::Ord {
                            ordering: ast::Ordering::Greater,
                            strict: true,
                        }
                        | CmpOp::Ord {
                            ordering: ast::Ordering::Less,
                            strict: false,
                        },
                    ),
                    true,
                ) => SmallInteger::One,
                _ => return None,
            };
            let call = method(length, "len")?;
            (call.arg_list()?.args().next().is_none() && small_integer(limit) == Some(allowed))
                .then_some(call)
        };
        let call = find(left.clone(), right.clone(), false).or_else(|| find(right, left, true))?;
        if node
            .ancestors()
            .find_map(ast::Fn::cast)
            .and_then(|function| ast::HasName::name(&function))
            .is_some_and(|name| name.text() == "is_empty")
        {
            return None;
        }
        Some(Self {
            range: crate::code_range(node),
            call: call.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(self) -> Ask {
        crate::ask(self.call, Want::CollectionUse(CollectionUse::Length))
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let ask = self.ask();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            range: self.range,
            lint: &LINT,
            message: "checking the collection length to test emptiness",
        })
    }
}

#[cfg(test)]
#[path = "tests/len_zero.rs"]
mod tests;
