use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxToken, TextRange, ast};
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
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Vec<Self> {
        let Some(call) = ast::MacroCall::cast(node.clone()) else {
            return Vec::new();
        };
        let Some(path) = call.path().and_then(|path| path.segment()) else {
            return Vec::new();
        };
        if path.name_ref().is_none_or(|name| name.text() != "thread_local") {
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
        let mut in_static = false;
        let mut initializer = false;
        for token in tokens {
            if token.text() == "static" {
                in_static = true;
                initializer = false;
                continue;
            }
            if !in_static {
                continue;
            }
            if !initializer {
                if token.text() == "=" {
                    initializer = true;
                } else if token.text() == ";" {
                    in_static = false;
                }
                continue;
            }
            if token.text() == ";" {
                in_static = false;
                initializer = false;
                continue;
            }
            if matches!(
                token.kind(),
                SyntaxKind::INT_NUMBER
                    | SyntaxKind::STRING
                    | SyntaxKind::BYTE_STRING
                    | SyntaxKind::TRUE_KW
                    | SyntaxKind::FALSE_KW
            ) {
                sites.push(Self {
                    range: token.text_range(),
                    macro_range: node.text_range(),
                });
            }
            in_static = false;
            initializer = false;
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

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        let Some(Answer::Definition(Definition::Macro { origin, path, .. })) =
            facts.answer(question.span, question.want)
        else {
            return None;
        };
        (*origin == Origin::Builtin && path.ends_with("::thread_local")).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "initializer for `thread_local` value can be made `const`",
        })
    }
}

#[cfg(test)]
#[path = "tests/missing_const_for_thread_local.rs"]
mod tests;
