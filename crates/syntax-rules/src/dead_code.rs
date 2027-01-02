//! An unused parent can suppress diagnostics on its children. Limit nested
//! candidates to direct statements in entry points or exported root functions.
use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasAttrs, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};
use crate::spellings::Spellings;

pub static LINT: Lint<'static> = Lint {
    name: "dead_code",
    groups: &["unused"],
    default: Level::Warn,
};

fn reachable_owner(node: &SyntaxNode) -> bool {
    if ast::SourceFile::can_cast(node.kind()) {
        return true;
    }
    if !ast::StmtList::can_cast(node.kind()) {
        return false;
    }
    let Some(parent) = node
        .parent()
        .and_then(ast::BlockExpr::cast)
        .and_then(|body| body.syntax().parent())
        .and_then(ast::Fn::cast)
    else {
        return false;
    };
    parent
        .syntax()
        .parent()
        .is_some_and(|node| ast::SourceFile::can_cast(node.kind()))
        && (parent.name().is_some_and(|name| name.text() == "main")
            || parent
                .visibility()
                .is_some_and(|visibility| crate::spelling(visibility.syntax(), &["pub"])))
}

fn candidate(node: &SyntaxNode) -> Option<TextRange> {
    let function = ast::Fn::cast(node.clone())?;
    if function.visibility().is_some()
        || function.abi().is_some()
        || function.body().is_none()
        || !reachable_owner(&node.parent()?)
        || !function.attrs().all(|attr| {
            matches!(
                attr.simple_name().as_deref(),
                Some(
                    "allow"
                        | "warn"
                        | "deny"
                        | "forbid"
                        | "expect"
                        | "cfg"
                        | "doc"
                        | "inline"
                        | "must_use"
                )
            )
        })
    {
        return None;
    }
    Some(function.name()?.syntax().text_range())
}

#[derive(Default)]
pub enum Functions {
    #[default]
    Empty,
    Local {
        candidates: Vec<TextRange>,
        methods: Vec<TextRange>,
    },
    Open,
}

impl Functions {
    pub fn observe(&mut self, node: &SyntaxNode) {
        if matches!(self, Self::Open) {
            return;
        }
        if matches!(
            node.kind(),
            SyntaxKind::MACRO_DEF | SyntaxKind::MACRO_RULES | SyntaxKind::CFG_ATTR_META
        ) || (ast::Module::can_cast(node.kind())
            && ast::Module::cast(node.clone()).is_some_and(|m| m.semicolon_token().is_some()))
            || (ast::MacroCall::can_cast(node.kind())
                && node
                    .children()
                    .filter_map(ast::TokenTree::cast)
                    .any(|tokens| {
                        tokens
                            .syntax()
                            .descendants_with_tokens()
                            .filter_map(NodeOrToken::into_token)
                            .any(|token| token.kind() == SyntaxKind::BANG)
                    }))
        {
            *self = Self::Open;
        } else if ast::MethodCallExpr::can_cast(node.kind()) {
            let Some(name) = ast::MethodCallExpr::cast(node.clone())
                .and_then(|call| call.name_ref())
            else {
                return;
            };
            match self {
                Self::Empty => {
                    *self = Self::Local {
                        candidates: Vec::new(),
                        methods: vec![name.syntax().text_range()],
                    }
                }
                Self::Local { methods, .. } => methods.push(name.syntax().text_range()),
                Self::Open => {},
            }
        } else if ast::Fn::can_cast(node.kind())
            && let Some(range) = candidate(node)
        {
            match self {
                Self::Empty => {
                    *self = Self::Local {
                        candidates: vec![range],
                        methods: Vec::new(),
                    }
                }
                Self::Local { candidates, .. } => candidates.push(range),
                Self::Open => {},
            }
        }
    }

    #[must_use]
    pub fn finish(self, words: &Spellings<'_>) -> Vec<TextRange> {
        let Self::Local {
            mut candidates,
            methods,
        } = self
        else {
            return Vec::new();
        };
        // Unicode normalization could make two different spellings the same identifier.
        if !words.ascii() {
            return Vec::new();
        }
        let method_counts = methods.into_iter().fold(
            std::collections::HashMap::new(),
            |mut counts, range| {
                if let Some(name) = words.identifier(range) {
                    *counts.entry(name).or_insert(0) += 1;
                }
                counts
            },
        );
        candidates.retain(|range| {
            words
                .identifier(*range)
                .is_some_and(|name| {
                    name != "main"
                        && !name.starts_with('_')
                        && words.unique_after(name, method_counts.get(name).copied().unwrap_or(0))
                })
        });
        candidates
    }
}

#[must_use]
pub fn unused(range: TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "function is never used",
    }
}

#[cfg(test)]
#[path = "tests/dead_code.rs"]
mod tests;
