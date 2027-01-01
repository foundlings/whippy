use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp, Expr, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

use crate::{
    operator_site::location,
    operator_value::{literal_integer, strip},
};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_ilog2",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

enum Form {
    LeadingZeros {
        ask: Ask,
        width: u32,
        msrv: crate::written_msrv::Msrv,
    },
    Ilog {
        ask: Ask,
    },
}

pub struct Site {
    pub range: TextRange,
    receiver_text: String,
    form: Form,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(binary) = ast::BinExpr::cast(node.clone()) {
            return Self::leading_zeros(&binary);
        }
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            return Self::ilog(&call);
        }
        None
    }

    fn leading_zeros(binary: &ast::BinExpr) -> Option<Self> {
        if binary.op_kind()? != BinaryOp::ArithOp(ArithOp::Sub) {
            return None;
        }
        let constant = strip(binary.lhs()?)?;
        let (value, _) = literal_integer(constant)?;
        let Expr::MethodCallExpr(call) = strip(binary.rhs()?)? else {
            return None;
        };
        if call.name_ref()?.text() != "leading_zeros" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let written_receiver = call.receiver()?;
        let receiver_text = parenthesize_cast(&written_receiver);
        let receiver = strip(written_receiver)?;
        let width = match value {
            7 => 8,
            15 => 16,
            31 => 32,
            63 => 64,
            127 => 128,
            _ => return None,
        };
        let receiver_range = receiver.syntax().text_range();
        Some(Self {
            range: location(binary.syntax()),
            receiver_text,
            form: Form::LeadingZeros {
                ask: crate::ask(receiver_range, Want::Type),
                width,
                msrv: crate::written_msrv::inherited(binary.syntax())?,
            },
        })
    }

    fn ilog(call: &ast::MethodCallExpr) -> Option<Self> {
        if call.name_ref()?.text() != "ilog" {
            return None;
        }
        let mut arguments = call.arg_list()?.args();
        let argument = strip(arguments.next()?)?;
        if arguments.next().is_some() || literal_integer(argument)?.0 != 2 {
            return None;
        }
        let written_receiver = call.receiver()?;
        let receiver_text = parenthesize_cast(&written_receiver);
        let receiver = strip(written_receiver)?;
        let receiver_range = receiver.syntax().text_range();
        Some(Self {
            range: location(call.syntax()),
            receiver_text,
            form: Form::Ilog {
                ask: crate::ask(receiver_range, Want::Receiver),
            },
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        match &self.form {
            Form::LeadingZeros { ask, .. } | Form::Ilog { ask } => *ask,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        let Some(Answer::Type(Type::Integer(name))) = facts.answer(question.span, question.want)
        else {
            return None;
        };
        match &self.form {
            Form::LeadingZeros { width, .. } if fixed_unsigned_width(name) != Some(*width) => {
                return None;
            },
            Form::Ilog { .. } if !is_integer(name) => return None,
            Form::LeadingZeros { .. } | Form::Ilog { .. } => {},
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manually reimplementing `ilog2`",
        })
    }

    #[must_use]
    pub fn supports_msrv(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        let Form::LeadingZeros { msrv, .. } = &self.form else {
            return true;
        };
        match *msrv {
            crate::written_msrv::Msrv::Explicit(major, minor) => (major, minor) >= (1, 67),
            crate::written_msrv::Msrv::Unspecified => match configured {
                Some(text) => crate::written_msrv::parse(text).is_some_and(|v| v >= (1, 67)),
                None => manifest.is_none_or(|v| v >= (1, 67)),
            },
        }
    }

    #[must_use]
    pub fn edit(&self) -> crate::SourceEdit {
        crate::SourceEdit {
            range: self.range,
            replacement: format!("{}.ilog2()", self.receiver_text),
        }
    }
}

fn fixed_unsigned_width(name: &str) -> Option<u32> {
    match name {
        "u8" => Some(8),
        "u16" => Some(16),
        "u32" => Some(32),
        "u64" => Some(64),
        "u128" => Some(128),
        _ => None,
    }
}

fn is_integer(name: &str) -> bool {
    matches!(
        name,
        "u8" | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
    )
}

fn parenthesize_cast(receiver: &Expr) -> String {
    let written = receiver.syntax().text().to_string();
    if ast::CastExpr::can_cast(receiver.syntax().kind()) {
        format!("({written})")
    } else {
        written
    }
}

#[cfg(test)]
#[path = "tests/manual_ilog2.rs"]
mod tests;
