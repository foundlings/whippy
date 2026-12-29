use ra_ap_syntax::ast::HasArgList as _;
use ra_ap_syntax::{AstNode, SyntaxKind, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, StringFact, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::const_is_empty",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    asked: TextRange,
    empty: bool,
    fact: StringFact,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "is_empty" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let receiver = call.receiver()?;
        let literal = ast::Literal::cast(receiver.syntax().clone())?;
        let token = literal
            .syntax()
            .children_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .find(|token| matches!(token.kind(), SyntaxKind::STRING | SyntaxKind::BYTE_STRING))?;
        let empty = empty_literal(token.kind(), token.text());
        let fact = if token.kind() == SyntaxKind::BYTE_STRING {
            StringFact::ByteLength
        } else {
            StringFact::StrMethod
        };
        Some(Self {
            range: node.text_range(),
            asked: node.text_range(),
            empty,
            fact,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.asked.start().into(),
                end: self.asked.end().into(),
            },
            want: Want::StringFact(self.fact),
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.question().span, self.question().want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: if self.empty {
                    "this expression always evaluates to true"
                } else {
                    "this expression always evaluates to false"
                },
            })
    }
}

fn empty_literal(kind: SyntaxKind, source: &str) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "all non-string syntax kinds share the non-raw-literal path"
    )]
    let raw = match kind {
        SyntaxKind::STRING => source.strip_prefix('r'),
        SyntaxKind::BYTE_STRING => source.strip_prefix("br"),
        _ => None,
    };
    if let Some(rest) = raw {
        let Some((hashes, content)) = rest.split_once('"') else {
            return false;
        };
        let Some((content, suffix)) = content.rsplit_once('"') else {
            return false;
        };
        return content.is_empty() && hashes.bytes().all(|byte| byte == b'#') && suffix == hashes;
    }
    let prefix = if kind == SyntaxKind::BYTE_STRING {
        "b\""
    } else {
        "\""
    };
    source
        .strip_prefix(prefix)
        .and_then(|content| content.strip_suffix('"'))
        .is_some_and(str::is_empty)
}

#[cfg(test)]
#[path = "tests/const_is_empty.rs"]
mod tests;
