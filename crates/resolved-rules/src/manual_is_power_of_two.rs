use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, BinaryOp, CmpOp, Expr, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_value::{literal_integer, strip};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_is_power_of_two",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    receiver_text: String,
    ask: Ask,
    msrv: crate::written_msrv::Msrv,
    const_context: bool,
}

impl Site {
    #[must_use]
    pub fn lower(binary: &ast::BinExpr) -> Option<Self> {
        if binary.op_kind()? != BinaryOp::CmpOp(CmpOp::Eq { negated: false }) {
            return None;
        }
        let lhs = strip(binary.lhs()?)?;
        let rhs = strip(binary.rhs()?)?;
        for (candidate, constant) in [(&lhs, &rhs), (&rhs, &lhs)] {
            if let Some((value, _)) = literal_integer(constant.clone()) {
                let receiver = if value == 1 {
                    count_ones(candidate)
                } else if value == 0 {
                    and_minus_one(candidate)
                } else {
                    None
                };
                if let Some(receiver) = receiver {
                    return Self::new(binary, &receiver);
                }
            }
        }
        None
    }
    fn new(binary: &ast::BinExpr, receiver: &Expr) -> Option<Self> {
        let written = receiver.syntax().text().to_string();
        let receiver_text = if ast::CastExpr::can_cast(receiver.syntax().kind()) {
            format!("({written})")
        } else {
            written
        };
        Some(Self {
            range: binary.syntax().text_range(),
            receiver_text,
            ask: crate::ask(receiver.syntax().text_range(), Want::Type),
            msrv: crate::written_msrv::inherited(binary.syntax())?,
            const_context: binary.syntax().ancestors().any(|node| {
                ast::Const::can_cast(node.kind())
                    || ast::BlockExpr::cast(node.clone()).is_some_and(|b| b.const_token().is_some())
                    || ast::Fn::cast(node).is_some_and(|function| function.const_token().is_some())
            }),
        })
    }
    #[must_use]
    pub fn supports_msrv(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        if !self.const_context {
            return true;
        }
        match self.msrv {
            crate::written_msrv::Msrv::Explicit(a, b) => (a, b) >= (1, 32),
            crate::written_msrv::Msrv::Unspecified => configured.map_or_else(
                || manifest.is_none_or(|v| v >= (1, 32)),
                |text| crate::written_msrv::parse(text).is_some_and(|v| v >= (1, 32)),
            ),
        }
    }
    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        vec![self.ask]
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Type::Integer(name) = facts.type_of(self.ask.span)? else {
            return None;
        };
        if !name.starts_with('u') {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manually reimplementing `is_power_of_two`",
        })
    }
    #[must_use]
    pub fn edit(&self) -> crate::SourceEdit {
        crate::SourceEdit {
            range: self.range,
            replacement: format!("{}.is_power_of_two()", self.receiver_text),
        }
    }
}

fn count_ones(expr: &Expr) -> Option<Expr> {
    match expr {
        Expr::MethodCallExpr(call) => (call.name_ref()?.text() == "count_ones"
            && call.arg_list()?.args().next().is_none())
        .then(|| call.receiver())
        .flatten(),
        Expr::CallExpr(call) => {
            let Expr::PathExpr(path) = call.expr()? else {
                return None;
            };
            let path_text = path.syntax().text().to_string();
            let owner = path_text.strip_suffix("::count_ones")?;
            if !matches!(owner, "u8" | "u16" | "u32" | "u64" | "u128" | "usize") {
                return None;
            }
            let mut args = call.arg_list()?.args();
            let receiver = args.next()?;
            args.next().is_none().then_some(receiver)
        },
        _ => None,
    }
}
fn and_minus_one(expr: &Expr) -> Option<Expr> {
    let Expr::BinExpr(and) = expr else {
        return None;
    };
    if and.op_kind()? != BinaryOp::ArithOp(ra_ap_syntax::ast::ArithOp::BitAnd) {
        return None;
    }
    let lhs = strip(and.lhs()?)?;
    let rhs = strip(and.rhs()?)?;
    one_less(&lhs, &rhs).or_else(|| one_less(&rhs, &lhs))
}
fn one_less(greater: &Expr, smaller: &Expr) -> Option<Expr> {
    let Expr::BinExpr(sub) = smaller else {
        return None;
    };
    if sub.op_kind()? != BinaryOp::ArithOp(ra_ap_syntax::ast::ArithOp::Sub) {
        return None;
    }
    let base = strip(sub.lhs()?)?;
    let amount = strip(sub.rhs()?)?;
    if literal_integer(amount)?.0 != 1 || base.syntax().text() != greater.syntax().text() {
        return None;
    }
    Some(greater.clone())
}

#[cfg(test)]
#[path = "tests/manual_is_power_of_two.rs"]
mod tests;
