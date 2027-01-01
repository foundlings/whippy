use crate::{SourceEdit, system_calls::asked};
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts, StringFact, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::case_sensitive_file_extension_comparisons",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: ra_ap_syntax::TextRange,
    method: whippy_evidence::Ask,
    receiver: whippy_evidence::Ask,
    owned_receiver: whippy_evidence::Ask,
    msrv: crate::written_msrv::Msrv,
    edits: [SourceEdit; 4],
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "ends_with" {
            return None;
        }
        let mut arguments = call.arg_list()?.args();
        let ast::Expr::Literal(literal) = arguments.next()? else {
            return None;
        };
        if arguments.next().is_some() {
            return None;
        }
        let ast::LiteralKind::String(value) = literal.kind() else {
            return None;
        };
        let extension = value.value().ok()?;
        if !eligible(&extension) {
            return None;
        }
        let receiver = call.receiver()?;
        if normalized(&receiver) {
            return None;
        }
        let range = receiver
            .syntax()
            .text_range()
            .cover(call.syntax().text_range());
        let receiver_text = receiver.syntax().text().to_string();
        let receiver_indent = indentation(node);
        let suffix = extension.strip_prefix('.')?;
        let render = |receiver: &str, combinator: &str| SourceEdit {
            range,
            replacement: format!(
                "std::path::Path::new({receiver})\n{receiver_indent}.extension()\n{receiver_indent}.{combinator}|ext| ext.eq_ignore_ascii_case(\"{suffix}\"))"
            ),
        };
        Some(Self {
            range,
            method: asked(
                call.syntax().text_range(),
                Want::StringFact(StringFact::StringOrStrMethod),
            ),
            receiver: asked(
                receiver.syntax().text_range(),
                Want::StringFact(StringFact::StringLike),
            ),
            owned_receiver: asked(
                receiver.syntax().text_range(),
                Want::StringFact(StringFact::OwnedString),
            ),
            msrv: crate::written_msrv::inherited(call.syntax())?,
            edits: [
                render(&receiver_text, "is_some_and("),
                render(&receiver_text, "map_or(false, "),
                render(&format!("&{receiver_text}"), "is_some_and("),
                render(&format!("&{receiver_text}"), "map_or(false, "),
            ],
        })
    }

    pub fn questions(&self) -> [whippy_evidence::Ask; 3] {
        [self.method, self.receiver, self.owned_receiver]
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<(Candidate, &SourceEdit)> {
        if !facts.holds(self.method.span, self.method.want)
            || !facts.holds(self.receiver.span, self.receiver.want)
        {
            return None;
        }
        let Some(Answer::Holds(owned)) =
            facts.answer(self.owned_receiver.span, self.owned_receiver.want)
        else {
            return None;
        };
        let modern = match self.msrv {
            crate::written_msrv::Msrv::Explicit(major, minor) => (major, minor) >= (1, 70),
            crate::written_msrv::Msrv::Unspecified => match configured {
                Some(text) => {
                    crate::written_msrv::parse(text).is_some_and(|version| version >= (1, 70))
                },
                None => manifest.is_none_or(|version| version >= (1, 70)),
            },
        };
        let index = usize::from(*owned) * 2 + usize::from(!modern);
        let edit = self.edits.get(index)?;
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "case-sensitive file extension comparison",
            },
            edit,
        ))
    }
}

fn eligible(extension: &str) -> bool {
    (2..=6).contains(&extension.len())
        && extension.starts_with('.')
        && (extension
            .chars()
            .skip(1)
            .all(|character| character.is_uppercase() || character.is_ascii_digit())
            || extension
                .chars()
                .skip(1)
                .all(|character| character.is_lowercase() || character.is_ascii_digit()))
        && !extension
            .chars()
            .skip(1)
            .all(|character| character.is_ascii_digit())
}

fn normalized(receiver: &ast::Expr) -> bool {
    ast::MethodCallExpr::cast(receiver.syntax().clone())
        .and_then(|call| call.name_ref().map(|name| name.text().to_string()))
        .is_some_and(|name| {
            matches!(
                name.as_str(),
                "to_lowercase" | "to_uppercase" | "to_ascii_lowercase" | "to_ascii_uppercase"
            )
        })
}

fn indentation(node: &SyntaxNode) -> String {
    let mut width = 0;
    let mut previous = node.first_token().and_then(|token| token.prev_token());
    while let Some(token) = previous {
        let text = token.text();
        let (has_newline, suffix) = text
            .rsplit_once('\n')
            .map_or((false, text), |(_, suffix)| (true, suffix));
        let whitespace = suffix
            .chars()
            .take_while(|character| character.is_whitespace())
            .count();
        width = if suffix.chars().count() == whitespace {
            width + whitespace
        } else {
            whitespace
        };
        if has_newline {
            break;
        }
        previous = token.prev_token();
    }
    " ".repeat(width + 4)
}
