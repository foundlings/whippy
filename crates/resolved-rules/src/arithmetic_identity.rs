//! Operand evidence shared by the integer identity and erasure checks.
use ra_ap_syntax::{
    AstNode, SyntaxKind, TextRange,
    ast::{self, ArithOp, Expr},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Definition, Facts, Item, Type, Want};
use whippy_levels::Lint;

use crate::{erasing_op, identity_op, neg_multiply};
use crate::operator_value::{Integer, IntegerType, LiteralSign, Value, bare_type, read_type, strip};

pub struct Arithmetic {
    pub(crate) range: TextRange,
    operation: ArithOp,
    lhs: Operand,
    rhs: Operand,
    negated: bool,
    identity: bool,
    erasure: bool,
    named_operand: Option<(TextRange, String)>,
    comments_absent: bool,
}

struct Operand {
    range: TextRange,
    constant: Option<Value>,
}

impl Operand {
    fn lower(expr: &Expr) -> Self {
        Self {
            range: expr.syntax().text_range(),
            constant: Value::local(expr),
        }
    }

    fn maybe_zero(&self) -> bool {
        self.maybe(|magnitude, _| magnitude == 0)
    }

    fn maybe_one(&self) -> bool {
        self.maybe(|magnitude, sign| magnitude == 1 && sign == LiteralSign::Positive)
    }

    fn maybe_all_bits(&self) -> bool {
        self.maybe(|magnitude, sign| match sign {
            LiteralSign::Positive => {
                magnitude == u128::MAX
                    || magnitude.checked_add(1).is_some_and(u128::is_power_of_two)
            },
            LiteralSign::Negative => magnitude == 1,
        })
    }

    fn maybe(&self, matches_literal: impl FnOnce(u128, LiteralSign) -> bool) -> bool {
        match self.constant.as_ref() {
            Some(Value::IntegerLiteral { magnitude, sign }) => matches_literal(*magnitude, *sign),
            None | Some(Value::Boolean(_)) => false,
            Some(
                Value::BuiltinBoundary { .. }
                | Value::Named(_)
                | Value::Negated(_)
                | Value::Not(_)
                | Value::Calculated { .. },
            ) => true,
        }
    }

    fn integer(&self, ty: IntegerType, facts: &Facts) -> Option<Integer> {
        self.constant.as_ref()?.integer(ty, facts)
    }
}

impl Arithmetic {
    pub(crate) fn lower(
        bin: &ast::BinExpr,
        lhs: &Expr,
        rhs: &Expr,
        operation: ArithOp,
        range: TextRange,
    ) -> Option<Self> {
        let negated = operation == ArithOp::Mul && neg_multiply::has_negated_unit(lhs, rhs);
        let left = Operand::lower(lhs);
        let right = Operand::lower(rhs);
        let named_operand = match (&left.constant, &right.constant) {
            (Some(Value::Named(range)), _)
                if ast::PathExpr::can_cast(lhs.syntax().kind()) =>
            {
                Some((*range, lhs.syntax().text().to_string()))
            },
            (_, Some(Value::Named(range))) if ast::PathExpr::can_cast(rhs.syntax().kind()) => {
                Some((*range, rhs.syntax().text().to_string()))
            },
            _ => None,
        };
        let comments_absent = !bin
            .syntax()
            .descendants_with_tokens()
            .any(|element| element.kind() == SyntaxKind::COMMENT);
        let identity = match operation {
            ArithOp::Add | ArithOp::BitOr | ArithOp::BitXor => {
                left.maybe_zero() || right.maybe_zero()
            },
            ArithOp::Sub | ArithOp::Shl | ArithOp::Shr => right.maybe_zero(),
            ArithOp::Mul => left.maybe_one() || right.maybe_one(),
            ArithOp::Div => right.maybe_one(),
            ArithOp::BitAnd => left.maybe_all_bits() || right.maybe_all_bits(),
            ArithOp::Rem => left.constant.is_some() && right.constant.is_some(),
        } && !uncertain_associated_call(bin, lhs, rhs);
        let erasure = match operation {
            ArithOp::Mul | ArithOp::BitAnd => left.maybe_zero() || right.maybe_zero(),
            ArithOp::Div => left.maybe_zero(),
            ArithOp::Add
            | ArithOp::Sub
            | ArithOp::Rem
            | ArithOp::Shl
            | ArithOp::Shr
            | ArithOp::BitOr
            | ArithOp::BitXor => false,
        };
        (negated || identity || erasure).then_some(Self {
            range,
            operation,
            lhs: left,
            rhs: right,
            negated,
            identity,
            erasure,
            named_operand,
            comments_absent,
        })
    }

    pub(crate) fn identity_edit(&self, facts: &Facts) -> Option<crate::SourceEdit> {
        if self.operation != ArithOp::Mul || !self.comments_absent {
            return None;
        }
        let one = |operand: &Operand| {
            matches!(
                operand.constant.as_ref(),
                Some(Value::IntegerLiteral {
                    magnitude: 1,
                    sign: LiteralSign::Positive,
                })
            )
        };
        let named_range = if one(&self.lhs) {
            match self.rhs.constant.as_ref() {
                Some(Value::Named(range)) => *range,
                _ => return None,
            }
        } else if one(&self.rhs) {
            match self.lhs.constant.as_ref() {
                Some(Value::Named(range)) => *range,
                _ => return None,
            }
        } else {
            return None;
        };
        let (Some(named_operand), Some(lhs_type), Some(rhs_type)) = (
            self.named_operand.as_ref(),
            read_type(facts, self.lhs.range),
            read_type(facts, self.rhs.range),
        ) else {
            return None;
        };
        let (Some(lhs_type), Some(rhs_type)) = (
            IntegerType::from_type(bare_type(lhs_type)),
            IntegerType::from_type(bare_type(rhs_type)),
        ) else {
            return None;
        };
        if lhs_type != rhs_type {
            return None;
        }
        if !matches!(
            facts.answer(crate::ask(named_range, Want::Definition).span, Want::Definition),
            Some(Answer::Definition(Definition::Item(Item::Value)))
        ) || !matches!(
            facts.answer(crate::ask(named_range, Want::DirectConstant).span, Want::DirectConstant),
            Some(Answer::Constant(Constant::Integer(_) | Constant::Unknown))
        ) {
            return None;
        }
        Some(crate::SourceEdit {
            range: self.range,
            replacement: named_operand.1.clone(),
        })
    }

    pub(crate) fn asks(&self, enabled: impl Fn(&'static Lint<'static>) -> bool) -> Vec<Ask> {
        let numeric = (self.identity && enabled(&identity_op::LINT))
            || (self.erasure && enabled(&erasing_op::LINT));
        if !numeric && !(self.negated && enabled(&neg_multiply::LINT)) {
            return Vec::new();
        }
        let mut questions = vec![
            crate::ask(self.lhs.range, Want::Type),
            crate::ask(self.rhs.range, Want::Type),
        ];
        if numeric {
            for constant in [&self.lhs.constant, &self.rhs.constant]
                .into_iter()
                .flatten()
            {
                constant.asks(&mut questions);
            }
        }
        if self.erasure
            && enabled(&erasing_op::LINT)
            && self.operation == ArithOp::Mul
            && (erasing_op::is_literal_zero(self.lhs.constant.as_ref())
                != erasing_op::is_literal_zero(self.rhs.constant.as_ref()))
        {
            questions.push(crate::ask(self.range, Want::Type));
        }
        questions
    }

    pub(crate) fn check(&self, facts: &Facts, findings: &mut Vec<Candidate>) {
        let (Some(lhs), Some(rhs)) = (
            read_type(facts, self.lhs.range),
            read_type(facts, self.rhs.range),
        ) else {
            return;
        };
        if self.negated {
            findings.extend(neg_multiply::check(self.range, lhs, rhs));
        }
        if self.erasure
            && self.operation == ArithOp::Mul
            && let Some(output) = read_type(facts, self.range)
        {
            findings.extend(erasing_op::check_overloaded_product(
                self.range,
                lhs,
                rhs,
                output,
                self.lhs.constant.as_ref(),
                self.rhs.constant.as_ref(),
            ));
        }
        let borrowed_left = matches!(lhs, Type::Reference(_));
        let borrowed_right = matches!(rhs, Type::Reference(_));
        let (Some(lhs), Some(rhs)) = (
            IntegerType::from_type(bare_type(lhs)),
            IntegerType::from_type(bare_type(rhs)),
        ) else {
            return;
        };
        if lhs != rhs && !matches!(self.operation, ArithOp::Shl | ArithOp::Shr) {
            return;
        }
        let left = self.lhs.integer(lhs, facts);
        let right = self.rhs.integer(rhs, facts);
        let all_bits = |operand: &Operand, ty, value| match ty {
            IntegerType::Signed(_) => value == Some(Integer::Signed(-1)),
            IntegerType::Unsigned(_) => {
                operand
                    .constant
                    .as_ref()
                    .and_then(|value| value.extreme(ty, facts))
                    == Some(crate::operator_value::Extreme::Maximum)
            },
        };
        if self.identity && !(self.operation == ArithOp::Rem && (borrowed_left || borrowed_right)) {
            findings.extend(identity_op::check(
                self.range,
                self.operation,
                left,
                right,
                || all_bits(&self.lhs, lhs, left) || all_bits(&self.rhs, rhs, right),
            ));
        }
        if self.erasure {
            findings.extend(erasing_op::check(
                self.range,
                self.operation,
                left.filter(|_| !borrowed_left),
                right.filter(|_| !borrowed_right),
            ));
        }
    }
}

fn uncertain_associated_call(bin: &ast::BinExpr, lhs: &Expr, rhs: &Expr) -> bool {
    let unclear = |expr: &Expr| {
        let expr = if let Expr::RefExpr(reference) = expr {
            reference.expr().and_then(strip)
        } else {
            Some(expr.clone())
        };
        let Some(Expr::CallExpr(call)) = expr else {
            return false;
        };
        let Some(Expr::PathExpr(path)) = call.expr() else {
            return false;
        };
        path.path()
            .and_then(|path| path.qualifier())
            .and_then(|path| path.segment()?.name_ref())
            .is_some_and(|qualifier| qualifier.text().starts_with(char::is_uppercase))
    };
    if !unclear(lhs) && !unclear(rhs) {
        return false;
    }
    let Some(parent) = bin
        .syntax()
        .ancestors()
        .skip(1)
        .find(|node| !ast::ParenExpr::can_cast(node.kind()))
    else {
        return true;
    };
    if let Some(binding) = ast::LetStmt::cast(parent.clone()) {
        return binding.ty().is_none();
    }
    if let Some(list) = ast::StmtList::cast(parent)
        && let Some(function) = list
            .syntax()
            .parent()
            .and_then(|block| block.parent())
            .and_then(ast::Fn::cast)
    {
        return function.ret_type().is_none();
    }
    true
}
