use crate::tail_position::unparenthesized;
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, FloatAccuracy, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::imprecise_flops",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    method: Span,
    form: FloatAccuracy,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let range = node.text_range();
        let (method, form) = if let Some(subtraction) = ast::BinExpr::cast(node.clone()) {
            if subtraction.op_kind()? != BinaryOp::ArithOp(ArithOp::Sub) {
                return None;
            }
            let ast::Expr::MethodCallExpr(method) = unparenthesized(subtraction.lhs()?)? else {
                return None;
            };
            if method.name_ref()?.text() != "exp" {
                return None;
            }
            let one = unparenthesized(subtraction.rhs()?)?;
            (
                method,
                FloatAccuracy::ExpMinusOne(span(one.syntax().text_range())),
            )
        } else {
            let method = ast::MethodCallExpr::cast(node.clone())?;
            let form = method_form(&method)?;
            (method, form)
        };
        method
            .arg_list()
            .filter(|args| args.args().next().is_none())?;
        Some(Self {
            range,
            method: span(method.syntax().text_range()),
            form,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.method,
            want: Want::FloatAccuracy(self.form),
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.question();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.form {
                FloatAccuracy::ExpMinusOne(_) => "(e.pow(x) - 1) can be computed more accurately",
                FloatAccuracy::LogOnePlus { .. } => "ln(1 + x) can be computed more accurately",
                FloatAccuracy::Hypotenuse => "hypotenuse can be computed more accurately",
            },
        })
    }
}

fn method_form(method: &ast::MethodCallExpr) -> Option<FloatAccuracy> {
    let receiver = unparenthesized(method.receiver()?)?;
    match (method.name_ref()?.text(), receiver) {
        ("ln", ast::Expr::BinExpr(addition))
            if addition.op_kind()? == BinaryOp::ArithOp(ArithOp::Add) =>
        {
            let left = unparenthesized(addition.lhs()?)?;
            let right = unparenthesized(addition.rhs()?)?;
            Some(FloatAccuracy::LogOnePlus {
                left: span(left.syntax().text_range()),
                right: span(right.syntax().text_range()),
            })
        },
        ("sqrt", ast::Expr::BinExpr(addition))
            if addition.op_kind()? == BinaryOp::ArithOp(ArithOp::Add) =>
        {
            Some(FloatAccuracy::Hypotenuse)
        },
        ("sqrt", ast::Expr::MethodCallExpr(call)) if call.name_ref()?.text() == "mul_add" => {
            Some(FloatAccuracy::Hypotenuse)
        },
        _ => None,
    }
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}
