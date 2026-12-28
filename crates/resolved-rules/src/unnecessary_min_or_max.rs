use crate::collection_expression::{one_argument, small_integer, ungroup, SmallInteger};
use ra_ap_syntax::{ast, AstNode, SyntaxNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_min_or_max",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    call: TextRange,
    receiver: Operand,
    argument: Operand,
}

#[derive(Clone, Copy)]
struct Operand {
    range: TextRange,
    form: Form,
}

#[derive(Clone, Copy)]
enum Form {
    Literal,
    NamedBound(TextRange),
    ComputedBound,
    ZeroComplement,
    Other,
}

impl Operand {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only written constant expression shapes need additional evidence"
    )]
    fn lower(expr: ast::Expr) -> Option<Self> {
        let expr = ungroup(expr)?;
        let form = match &expr {
            ast::Expr::Literal(_) => Form::Literal,
            ast::Expr::PrefixExpr(prefix)
                if prefix.op_kind() == Some(ast::UnaryOp::Neg)
                    && matches!(prefix.expr(), Some(ast::Expr::Literal(_))) =>
            {
                Form::Literal
            },
            ast::Expr::PrefixExpr(prefix)
                if prefix.op_kind() == Some(ast::UnaryOp::Not)
                    && small_integer(prefix.expr()?) == Some(SmallInteger::Zero) =>
            {
                Form::ZeroComplement
            },
            ast::Expr::PathExpr(_) => named_bound(&expr).map_or(Form::Other, Form::NamedBound),
            ast::Expr::BinExpr(binary) => match binary.op_kind()? {
                ast::BinaryOp::ArithOp(ast::ArithOp::Add | ast::ArithOp::Sub)
                    if small_integer(binary.rhs()?) == Some(SmallInteger::Zero) =>
                {
                    let lhs = ungroup(binary.lhs()?)?;
                    named_bound(&lhs).map_or(Form::ComputedBound, Form::NamedBound)
                },
                _ => Form::ComputedBound,
            },
            _ => Form::Other,
        };
        Some(Self {
            range: expr.syntax().text_range(),
            form,
        })
    }

    fn constant(self) -> Option<Ask> {
        (!matches!(self.form, Form::Other | Form::ZeroComplement))
            .then(|| crate::ask(self.range, Want::DirectConstant))
    }

    fn value(self, facts: &Facts) -> Option<i128> {
        let ask = self.constant()?;
        let Answer::Constant(Constant::Integer(value)) = facts.answer(ask.span, ask.want)? else {
            return None;
        };
        Some(*value)
    }

    fn named_bound(self) -> Option<Ask> {
        let Form::NamedBound(range) = self.form else {
            return None;
        };
        Some(crate::ask(range, Want::PrimitiveIntegerBound))
    }

    fn extreme(self, facts: &Facts, name: &str) -> bool {
        if self
            .named_bound()
            .is_some_and(|ask| facts.holds(ask.span, ask.want))
        {
            return true;
        }
        if name.starts_with('u') {
            if matches!(self.form, Form::ZeroComplement) {
                return true;
            }
            if self.value(facts) == Some(0) {
                return true;
            }
        }
        let (min, max) = match name {
            "u8" => (0, i128::from(u8::MAX)),
            "u16" => (0, i128::from(u16::MAX)),
            "u32" => (0, i128::from(u32::MAX)),
            "u64" => (0, i128::from(u64::MAX)),
            "i8" => (i128::from(i8::MIN), i128::from(i8::MAX)),
            "i16" => (i128::from(i16::MIN), i128::from(i16::MAX)),
            "i32" => (i128::from(i32::MIN), i128::from(i32::MAX)),
            "i64" => (i128::from(i64::MIN), i128::from(i64::MAX)),
            "i128" => (i128::MIN, i128::MAX),
            _ => return false,
        };
        self.value(facts)
            .is_some_and(|value| value == min || value == max)
    }
}

fn named_bound(expr: &ast::Expr) -> Option<TextRange> {
    let ast::Expr::PathExpr(path) = expr else {
        return None;
    };
    let name = path.path()?.segment()?.name_ref()?;
    matches!(name.text(), "MIN" | "MAX").then(|| path.syntax().text_range())
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr, node: &SyntaxNode) -> Option<Self> {
        let receiver = Operand::lower(call.receiver()?)?;
        let argument = Operand::lower(one_argument(call)?)?;
        (!matches!((receiver.form, argument.form), (Form::Other, Form::Other))).then_some(Self {
            range: crate::code_range(node),
            call: node.text_range(),
            receiver,
            argument,
        })
    }

    pub fn asks(self) -> impl Iterator<Item = Ask> {
        [
            crate::ask(self.call, Want::OrdMinMax),
            crate::ask(self.receiver.range, Want::Type),
        ]
        .into_iter()
        .chain(self.receiver.constant())
        .chain(self.receiver.named_bound())
        .chain(self.argument.constant())
        .chain(self.argument.named_bound())
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let method = crate::ask(self.call, Want::OrdMinMax);
        if !facts.holds(method.span, method.want) {
            return None;
        }
        let ty = crate::ask(self.receiver.range, Want::Type);
        let Type::Integer(name) = facts.type_of(ty.span)? else {
            return None;
        };
        let literal_pair = matches!(
            (self.receiver.form, self.argument.form),
            (Form::Literal, Form::Literal)
        ) && self.receiver.value(facts).is_some()
            && self.argument.value(facts).is_some();
        (literal_pair || self.receiver.extreme(facts, name) || self.argument.extreme(facts, name))
            .then_some(Candidate {
                range: self.range,
                lint: &LINT,
                message: "an operand of this `min` or `max` call cannot affect the result",
            })
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_min_or_max.rs"]
mod tests;
