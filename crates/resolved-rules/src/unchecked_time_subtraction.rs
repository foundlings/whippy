use crate::written_msrv::Msrv;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Facts, Origin, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unchecked_time_subtraction",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    left: TextRange,
    right: TextRange,
    method: Option<TextRange>,
    written_msrv: Msrv,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let (left, right, method) = if let Some(binary) = ast::BinExpr::cast(node.clone()) {
            if binary.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Sub) {
                return None;
            }
            (
                binary.lhs()?.syntax().text_range(),
                binary.rhs()?.syntax().text_range(),
                None,
            )
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            if call.name_ref()?.text() != "sub" {
                return None;
            }
            let mut arguments = call.arg_list()?.args();
            let right = arguments.next()?.syntax().text_range();
            if arguments.next().is_some() {
                return None;
            }
            (
                call.receiver()?.syntax().text_range(),
                right,
                Some(node.text_range()),
            )
        } else {
            return None;
        };
        Some(Self {
            range: node.text_range(),
            left,
            right,
            method,
            written_msrv: crate::written_msrv::inherited(node)?,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![
            ask(self.left, Want::Type),
            ask(self.right, Want::Type),
            ask(self.left, Want::TimeDurationNanoseconds),
            ask(self.right, Want::TimeDurationNanoseconds),
        ];
        if let Some(method) = self.method {
            asks.push(ask(method, Want::StandardSubMethod));
        }
        asks
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured_msrv: Option<&str>,
        manifest_msrv: Option<(u64, u64)>,
    ) -> Option<Candidate> {
        if !self.supports_try_from(configured_msrv, manifest_msrv) {
            return None;
        }
        if let Some(method) = self.method
            && !facts.holds(span(method), Want::StandardSubMethod)
        {
            return None;
        }
        let left_type = facts.type_of(span(self.left))?;
        let right_type = facts.type_of(span(self.right))?;
        let left_is_instant = is_time_type(left_type, "time::Instant");
        let left_is_duration = is_time_type(left_type, "time::Duration");
        let right_is_duration = is_time_type(right_type, "time::Duration");
        if left_is_instant && right_is_duration {
            return Some(candidate(self.range, false));
        }
        if !left_is_duration || !right_is_duration {
            return None;
        }
        let (Some(left), Some(right)) = (
            duration_nanoseconds(facts.answer(span(self.left), Want::TimeDurationNanoseconds)),
            duration_nanoseconds(facts.answer(span(self.right), Want::TimeDurationNanoseconds)),
        ) else {
            return Some(candidate(self.range, false));
        };
        (left < right).then(|| candidate(self.range, true))
    }

    fn supports_try_from(
        &self,
        configured_msrv: Option<&str>,
        manifest_msrv: Option<(u64, u64)>,
    ) -> bool {
        let version = match self.written_msrv {
            Msrv::Explicit(major, minor) => (u64::from(major), u64::from(minor)),
            Msrv::Unspecified => {
                if let Some(configured) = configured_msrv {
                    let Some(version) = crate::written_msrv::parse(configured) else {
                        return false;
                    };
                    (u64::from(version.0), u64::from(version.1))
                } else if let Some(version) = manifest_msrv {
                    version
                } else {
                    return true;
                }
            },
        };
        version >= (1, 34)
    }
}

fn is_time_type(ty: &Type, expected: &str) -> bool {
    matches!(ty, Type::Adt { origin: Origin::Builtin, path, .. } if path == expected)
}

fn duration_nanoseconds(answer: Option<&Answer>) -> Option<i128> {
    if let Some(Answer::Constant(Constant::Integer(value))) = answer {
        Some(*value)
    } else {
        None
    }
}

fn candidate(range: TextRange, underflow: bool) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: if underflow {
            "unchecked subtraction of two `Duration` that will underflow"
        } else {
            "unchecked subtraction of a `Duration`"
        },
    }
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

fn ask(range: TextRange, want: Want) -> Ask {
    Ask {
        span: span(range),
        want,
    }
}

#[cfg(test)]
#[path = "tests/unchecked_time_subtraction.rs"]
mod tests;
