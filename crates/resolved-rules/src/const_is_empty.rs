use ra_ap_syntax::ast::HasArgList as _;
use ra_ap_syntax::{AstNode, SyntaxKind, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, StringFact, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::const_is_empty",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    call: TextRange,
    receiver: TextRange,
    method: Method,
}

#[derive(Clone, Copy)]
enum Method {
    String,
    Bytes,
    Either,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "is_empty" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let receiver = call.receiver()?;
        let method = if let Some(literal) = ast::Literal::cast(receiver.syntax().clone()) {
            let token = literal
                .syntax()
                .children_with_tokens()
                .filter_map(ra_ap_syntax::NodeOrToken::into_token)
                .find(|token| {
                    matches!(token.kind(), SyntaxKind::STRING | SyntaxKind::BYTE_STRING)
                })?;
            if token.kind() == SyntaxKind::BYTE_STRING {
                Method::Bytes
            } else {
                Method::String
            }
        } else if ast::PathExpr::can_cast(receiver.syntax().kind()) {
            Method::Either
        } else {
            return None;
        };
        Some(Self {
            range: node.text_range(),
            call: node.text_range(),
            receiver: receiver.syntax().text_range(),
            method,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.call.start().into(),
                end: self.call.end().into(),
            },
            want: Want::StringFact(match self.method {
                Method::Bytes => StringFact::ByteLength,
                Method::String | Method::Either => StringFact::StrMethod,
            }),
        }
    }

    #[must_use]
    pub fn questions(&self) -> Vec<Ask> {
        let mut questions = vec![self.question()];
        if matches!(self.method, Method::Either) {
            questions.push(Ask {
                span: self.question().span,
                want: Want::StringFact(StringFact::ByteLength),
            });
        }
        questions.push(Ask {
            span: Span {
                start: self.receiver.start().into(),
                end: self.receiver.end().into(),
            },
            want: Want::StringEmptiness,
        });
        questions
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let method_matches = match self.method {
            Method::String => facts.holds(self.question().span, self.question().want),
            Method::Bytes => facts.holds(self.question().span, self.question().want),
            Method::Either => {
                facts.holds(self.question().span, self.question().want)
                    || facts.holds(
                        self.question().span,
                        Want::StringFact(StringFact::ByteLength),
                    )
            },
        };
        if !method_matches {
            return None;
        }
        let receiver = Span {
            start: self.receiver.start().into(),
            end: self.receiver.end().into(),
        };
        let Answer::Holds(empty) = facts.answer(receiver, Want::StringEmptiness)? else {
            return None;
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: if *empty {
                "this expression always evaluates to true"
            } else {
                "this expression always evaluates to false"
            },
        })
    }
}

#[cfg(test)]
#[path = "tests/const_is_empty.rs"]
mod tests;
