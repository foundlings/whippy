use ra_ap_syntax::ast::HasArgList as _;
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, Origin, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::duration_subsec",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    divisor: TextRange,
    method: &'static str,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let binary = ast::BinExpr::cast(node.clone())?;
        if binary.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Div) {
            return None;
        }
        let left = ast::MethodCallExpr::cast(binary.lhs()?.syntax().clone())?;
        if left.arg_list()?.args().next().is_some() {
            return None;
        }
        let name = left.name_ref()?;
        let divisor = binary.rhs()?;
        // The driver only uses constants computed without reading another item.
        if divisor.syntax().descendants().any(|node| {
            ast::PathExpr::can_cast(node.kind()) || ast::MacroExpr::can_cast(node.kind())
        }) {
            return None;
        }
        let method = match name.text() {
            "subsec_micros" => "subsec_micros",
            "subsec_nanos" => "subsec_nanos",
            _ => return None,
        };
        Some(Self {
            range: node.text_range(),
            receiver: left.receiver()?.syntax().text_range(),
            divisor: divisor.syntax().text_range(),
            method,
        })
    }

    #[must_use]
    pub fn asks(&self) -> [Ask; 2] {
        [
            ask(self.receiver, Want::Receiver),
            ask(self.divisor, Want::DirectConstant),
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let receiver = ask(self.receiver, Want::Receiver);
        let divisor = ask(self.divisor, Want::DirectConstant);
        let Some(Answer::Type(receiver_type)) = facts.answer(receiver.span, receiver.want) else {
            return None;
        };
        if !is_duration(receiver_type) {
            return None;
        }
        let Some(Answer::Constant(Constant::Integer(value))) =
            facts.answer(divisor.span, divisor.want)
        else {
            return None;
        };
        let expected = match (self.method, *value) {
            ("subsec_micros", 1_000) | ("subsec_nanos", 1_000 | 1_000_000) => true,
            _ => false,
        };
        expected.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "subsecond duration conversion can use a standard method",
        })
    }
}

fn is_duration(ty: &Type) -> bool {
    match ty {
        Type::Reference(inner) => is_duration(inner),
        Type::Adt {
            origin: Origin::Builtin,
            path,
            ..
        } => path == "time::Duration",
        Type::Integer(_)
        | Type::Float(_)
        | Type::Never
        | Type::EmptyEnum
        | Type::Other
        | Type::Unknown
        | Type::Adt { .. } => false,
    }
}

fn ask(range: TextRange, want: Want) -> Ask {
    Ask {
        span: Span {
            start: range.start().into(),
            end: range.end().into(),
        },
        want,
    }
}

#[cfg(test)]
#[path = "tests/duration_subsec.rs"]
mod tests;
