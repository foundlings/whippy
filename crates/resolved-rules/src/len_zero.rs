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

use crate::{
    collection_expression::ungroup,
    written_msrv::{self, Msrv},
};

pub enum Edit {
    Machine(String),
    Review(String),
}

pub struct Site {
    pub range: TextRange,
    call: TextRange,
    bound: SmallInteger,
    expansion: Option<Ask>,
    version: Msrv,
    pub edit: Edit,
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
            if call.arg_list()?.args().next().is_some() {
                return None;
            }
            #[expect(
                clippy::wildcard_enum_match_arm,
                reason = "Other limits require the ordinary expression check"
            )]
            let expansion = match ungroup(limit)? {
                ast::Expr::MacroExpr(expr) => Some(crate::ask(
                    expr.macro_call()?.syntax().text_range(),
                    Want::CollectionUse(match allowed {
                        SmallInteger::Zero => CollectionUse::MacroZero,
                        SmallInteger::One => CollectionUse::MacroOne,
                    }),
                )),
                value => {
                    if small_integer(value)? != allowed {
                        return None;
                    }
                    None
                },
            };
            Some((call, allowed, expansion))
        };
        let (call, bound, expansion) =
            find(left.clone(), right.clone(), false).or_else(|| find(right, left, true))?;
        if node
            .ancestors()
            .find_map(ast::Fn::cast)
            .and_then(|function| ast::HasName::name(&function))
            .is_some_and(|name| name.text() == "is_empty")
        {
            return None;
        }
        let receiver = call.receiver()?;
        let negate = match op {
            BinaryOp::CmpOp(CmpOp::Eq { negated }) => negated,
            BinaryOp::CmpOp(CmpOp::Ord { strict, .. }) => bound == SmallInteger::Zero || !strict,
            BinaryOp::LogicOp(_) | BinaryOp::ArithOp(_) | BinaryOp::Assignment { .. } => {
                return None;
            },
        };
        let prefix = if negate { "!" } else { "" };
        let replacement = format!("{prefix}{}.is_empty()", receiver.syntax().text());
        let edit = if matches!(ungroup(receiver)?, ast::Expr::RangeExpr(_)) {
            Edit::Review(replacement)
        } else {
            Edit::Machine(replacement)
        };
        Some(Self {
            bound,
            expansion,
            edit,
            version: written_msrv::inherited(node)?,
            range: crate::code_range(node),
            call: call.syntax().text_range(),
        })
    }

    fn method_question(
        &self,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<Ask> {
        let version = match self.version {
            Msrv::Explicit(a, b) => Some((u64::from(a), u64::from(b))),
            Msrv::Unspecified => {
                if let Some(value) = configured {
                    let (a, b) = written_msrv::parse(value)?;
                    Some((u64::from(a), u64::from(b)))
                } else {
                    manifest
                }
            },
        };
        let kind = if version.is_some_and(|v| v < (1, 47)) {
            CollectionUse::HasIsEmptyBefore147
        } else {
            CollectionUse::HasIsEmpty
        };
        Some(crate::ask(self.call, Want::CollectionUse(kind)))
    }

    pub fn asks(
        &self,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> impl Iterator<Item = Ask> + use<> {
        self.method_question(configured, manifest)
            .into_iter()
            .chain(self.expansion)
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<Candidate> {
        let ask = self.method_question(configured, manifest)?;
        if !facts.holds(ask.span, ask.want)
            || self.expansion.is_some_and(|q| !facts.holds(q.span, q.want))
        {
            return None;
        }
        Some(Candidate {
            range: self.range,
            lint: &LINT,
            message: match self.bound {
                SmallInteger::Zero => "length comparison to zero",
                SmallInteger::One => "length comparison to one",
            },
        })
    }
}

#[cfg(test)]
#[path = "tests/len_zero.rs"]
mod tests;
