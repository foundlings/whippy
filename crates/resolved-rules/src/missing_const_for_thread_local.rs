use ra_ap_syntax::{AstNode, SyntaxToken, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Definition, Facts, Origin, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_const_for_thread_local",
    groups: &["clippy::default", "clippy::perf"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    macro_range: TextRange,
    requires_call_proof: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Vec<Self> {
        if !crate::written_msrv::supports_at(node, (1, 59)) {
            return Vec::new();
        }
        let Some(call) = ast::MacroCall::cast(node.clone()) else {
            return Vec::new();
        };
        let Some(path) = call.path().and_then(|path| path.segment()) else {
            return Vec::new();
        };
        if path
            .name_ref()
            .is_none_or(|name| name.text() != "thread_local")
        {
            return Vec::new();
        }
        let Some(tree) = call.token_tree() else {
            return Vec::new();
        };
        let tokens: Vec<SyntaxToken> = tree
            .syntax()
            .descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .filter(|token| !token.kind().is_trivia())
            .collect();
        let mut sites = Vec::new();
        for (index, token) in tokens.iter().enumerate() {
            if token.text() != "static" {
                continue;
            }
            let Some((equals, _)) = tokens
                .iter()
                .enumerate()
                .skip(index.saturating_add(1))
                .take_while(|(_, candidate)| candidate.text() != ";")
                .find(|(_, candidate)| candidate.text() == "=")
            else {
                continue;
            };
            let initializer_start = equals.saturating_add(1);
            let Some(first) = tokens.get(initializer_start) else {
                continue;
            };
            if first.text() == "const" {
                continue;
            }
            let Some(end) = initializer_end(&tokens, initializer_start) else {
                continue;
            };
            if tokens
                .iter()
                .skip(initializer_start)
                .take(end.saturating_sub(initializer_start))
                .any(|part| part.text() == "!")
            {
                continue;
            }
            let Some(last_index) = end.checked_sub(1) else {
                continue;
            };
            let Some(last) = tokens.get(last_index) else {
                continue;
            };
            sites.push(Self {
                range: TextRange::new(first.text_range().start(), last.text_range().end()),
                macro_range: node.text_range(),
                requires_call_proof: tokens
                    .iter()
                    .skip(initializer_start)
                    .take(end.saturating_sub(initializer_start))
                    .any(|t| t.text() == "("),
            });
        }
        sites
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.macro_range.start().into(),
                end: self.macro_range.end().into(),
            },
            want: Want::Definition,
        }
    }

    fn call_question(&self) -> Option<Ask> {
        self.requires_call_proof.then(|| Ask {
            span: self.question().span,
            want: Want::ThreadLocalConstCalls(crate::span(self.range)),
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        std::iter::once(self.question()).chain(self.call_question())
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        let Some(Answer::Definition(Definition::Macro { origin, path, .. })) =
            facts.answer(question.span, question.want)
        else {
            return None;
        };
        (*origin == Origin::Builtin
            && path.ends_with("::thread_local")
            && self
                .call_question()
                .is_none_or(|proof| facts.holds(proof.span, proof.want)))
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "initializer for `thread_local` value can be made `const`",
        })
    }
}

fn initializer_end(tokens: &[SyntaxToken], start: usize) -> Option<usize> {
    let mut delimiters = Vec::new();
    for (index, token) in tokens.iter().enumerate().skip(start) {
        match token.text() {
            "{" | "(" | "[" => delimiters.push(token.text()),
            "}" | ")" | "]" => {
                let _ = delimiters.pop();
            },
            ";" if delimiters.is_empty() => return Some(index),
            _ => {},
        }
    }
    None
}

#[cfg(test)]
#[path = "tests/missing_const_for_thread_local.rs"]
mod tests;
