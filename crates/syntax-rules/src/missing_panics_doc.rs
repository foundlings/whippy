use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_panics_doc",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub const MACROS: &[&str] = &[
    "panic",
    "panic_2015",
    "panic_2021",
    "assert",
    "assert_eq",
    "assert_ne",
];

pub enum Trigger {
    Macro(TextRange),
    Method {
        call: TextRange,
        receiver: TextRange,
    },
}

impl Trigger {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(call) = ast::MacroCall::cast(node.clone()) {
            MACROS
                .contains(&call.path()?.segment()?.name_ref()?.text())
                .then_some(Self::Macro(node.text_range()))
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            if !matches!(call.name_ref()?.text(), "unwrap" | "expect") {
                return None;
            }
            Some(Self::Method {
                call: node.text_range(),
                receiver: call.receiver()?.syntax().text_range(),
            })
        } else {
            None
        }
    }

    #[must_use]
    pub fn range(&self) -> TextRange {
        match *self {
            Self::Macro(range) | Self::Method { call: range, .. } => range,
        }
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        let (range, want) = match *self {
            Self::Macro(range) => (range, Want::Definition),
            Self::Method { receiver, .. } => (receiver, Want::Type),
        };
        Ask {
            span: Span {
                start: range.start().into(),
                end: range.end().into(),
            },
            want,
        }
    }

    #[must_use]
    pub fn proved(&self, facts: &Facts) -> bool {
        let question = self.question();
        match self {
            Self::Macro(_) => {
                matches!(facts.definition(question.span),
                Some(Definition::Macro { origin: Origin::Builtin, path, .. })
                    if path.split_once("::").is_some_and(|(library, rest)| {
                        matches!(library, "std" | "core")
                            && rest.rsplit("::").next().is_some_and(|name| MACROS.contains(&name))
                    }))
            },
            Self::Method { .. } => {
                let Some(mut ty) = facts.type_of(question.span) else {
                    return false;
                };
                while let Type::Reference(inner) = ty {
                    ty = inner;
                }
                matches!(ty, Type::Adt { origin: Origin::Builtin, path, .. }
                    if matches!(path.as_str(), "option::Option" | "result::Result"))
            },
        }
    }
}

#[must_use]
pub fn candidate(function: TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range: function,
        message: "docs for function which may panic missing `# Panics` section",
    }
}

#[cfg(test)]
#[path = "tests/missing_panics_doc.rs"]
mod tests;
