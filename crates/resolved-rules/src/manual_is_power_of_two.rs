use ra_ap_syntax::{AstNode, TextRange, ast::{self, BinaryOp, CmpOp, Expr, HasArgList, HasName}};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::operator_value::{literal_integer, strip};

pub static LINT: Lint<'static> = Lint { name: "clippy::manual_is_power_of_two", groups: &["clippy::all", "clippy::pedantic"], default: Level::Allow };

pub struct Site { pub range: TextRange, receiver: TextRange, ask: Ask }

impl Site {
    #[must_use]
    pub fn lower(binary: &ast::BinExpr) -> Option<Self> {
        if binary.op_kind()? != BinaryOp::CmpOp(CmpOp::Eq) { return None; }
        let lhs = strip(binary.lhs()?)?;
        let rhs = strip(binary.rhs()?)?;
        for (candidate, constant) in [(&lhs, &rhs), (&rhs, &lhs)] {
            if let Some((value, _)) = literal_integer(constant.clone()) {
                if value == 1 {
                    if let Some(receiver) = count_ones(candidate) { return Some(Self::new(binary, receiver)); }
                } else if value == 0 {
                    if let Some(receiver) = and_minus_one(candidate) { return Some(Self::new(binary, receiver)); }
                }
            }
        }
        None
    }
    fn new(binary: &ast::BinExpr, receiver: &Expr) -> Self { Self { range: binary.syntax().text_range(), receiver: receiver.syntax().text_range(), ask: crate::ask(receiver.syntax().text_range(), Want::Type) } }
    #[must_use] pub fn asks(&self) -> Vec<Ask> { vec![self.ask] }
    #[must_use] pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Type::Integer(name) = facts.type_of(self.ask.span)? else { return None; };
        if !name.starts_with('u') { return None; }
        Some(Candidate { lint: &LINT, range: self.range, message: "manually reimplementing `is_power_of_two`" })
    }
    #[must_use] pub fn receiver(&self) -> TextRange { self.receiver }
}

fn count_ones(expr: &Expr) -> Option<&Expr> {
    let Expr::MethodCallExpr(call) = expr else { return None; };
    (call.name_ref()?.text() == "count_ones" && call.arg_list()?.args().next().is_none()).then(|| call.receiver()).flatten()
}
fn and_minus_one(expr: &Expr) -> Option<&Expr> {
    let Expr::BinExpr(and) = expr else { return None; };
    if and.op_kind()? != BinaryOp::ArithOp(ra_ap_syntax::ast::ArithOp::BitAnd) { return None; }
    let lhs = strip(and.lhs()?)?; let rhs = strip(and.rhs()?)?;
    one_less(&lhs, &rhs).or_else(|| one_less(&rhs, &lhs))
}
fn one_less(greater: &Expr, smaller: &Expr) -> Option<&Expr> {
    let Expr::BinExpr(sub) = smaller else { return None; };
    if sub.op_kind()? != BinaryOp::ArithOp(ra_ap_syntax::ast::ArithOp::Sub) { return None; }
    let base = strip(sub.lhs()?)?; let amount = strip(sub.rhs()?)?;
    if literal_integer(amount)?.0 != 1 || base.syntax().text() != greater.syntax().text() { return None; }
    Some(greater)
}
