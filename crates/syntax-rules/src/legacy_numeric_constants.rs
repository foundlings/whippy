use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::legacy_numeric_constants",
    groups: &[
        "clippy::all",
        "clippy::default",
        "clippy::style",
        "legacy_numeric_constants",
    ],
    default: whippy_levels::Level::Warn,
};

use crate::msrv::{self, Msrv};
use ra_ap_syntax::{
    Edition, TextRange, TextSize,
    ast::{HasArgList, HasName},
};
use whippy_evidence::{Answer, Ask, Facts, Span, Want};

enum Kind {
    Constant(String),
    Method(String),
    Import,
}

pub struct Site {
    pub range: TextRange,
    pub ask: Ask,
    kind: Kind,
    version: Msrv,
}

fn integer(name: &str) -> bool {
    matches!(
        name,
        "i8" | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
    )
}

fn constant(name: &str) -> bool {
    matches!(
        name,
        "MAX"
            | "MIN"
            | "NAN"
            | "INFINITY"
            | "NEG_INFINITY"
            | "MIN_POSITIVE"
            | "EPSILON"
            | "RADIX"
            | "MANTISSA_DIGITS"
            | "DIGITS"
            | "MIN_EXP"
            | "MAX_EXP"
            | "MIN_10_EXP"
            | "MAX_10_EXP"
    )
}

impl Site {
    fn new(range: TextRange, query: TextRange, kind: Kind, scope: &SyntaxNode) -> Option<Self> {
        Some(Self {
            range,
            ask: Ask {
                span: Span {
                    start: query.start().into(),
                    end: query.end().into(),
                },
                want: Want::LegacyNumeric,
            },
            kind,
            version: msrv::inherited(scope)?,
        })
    }

    fn expression(
        node: &SyntaxNode,
        offset: TextSize,
        scope: &SyntaxNode,
        alias: bool,
    ) -> Option<Self> {
        let (kind, query) = if let Some(expr) = ast::PathExpr::cast(node.clone()) {
            let path = expr.path()?;
            let last = path.segment()?.name_ref()?;
            if !alias && !constant(last.text()) {
                return None;
            }
            let written = path.syntax().text().to_string();
            if let Some((owner, _)) = written.split_once("::")
                && (integer(owner) || matches!(owner, "f32" | "f64"))
            {
                return None;
            }
            (Kind::Constant(written), node.text_range())
        } else {
            let call = ast::CallExpr::cast(node.clone())?;
            if call.arg_list()?.args().next().is_some() {
                return None;
            }
            let ast::Expr::PathExpr(callee) = crate::tail_position::unparenthesized(call.expr()?)?
            else {
                return None;
            };
            let path = callee.path()?;
            let bound = match path.segment()?.name_ref()?.text() {
                "min_value" => "MIN",
                "max_value" => "MAX",
                _ => return None,
            };
            let owner = path.qualifier()?.syntax().text().to_string();
            let owner = owner
                .strip_prefix('<')
                .and_then(|s| s.strip_suffix('>'))
                .unwrap_or(&owner);
            (
                Kind::Method(format!("{owner}::{bound}")),
                callee.syntax().text_range(),
            )
        };
        Self::new(
            crate::item_span(&crate::literal_spelling::grouped(node))?.checked_add(offset)?,
            query.checked_add(offset)?,
            kind,
            scope,
        )
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<(Candidate, Option<String>)> {
        let version = match self.version {
            Msrv::Explicit(a, b) => Some((u64::from(a), u64::from(b))),
            Msrv::Unspecified => {
                if let Some(text) = configured {
                    let (a, b) = msrv::parse(text)?;
                    Some((u64::from(a), u64::from(b)))
                } else {
                    manifest
                }
            },
        };
        if version.is_some_and(|v| v < (1, 43)) {
            return None;
        }
        let answer = facts.answer(self.ask.span, self.ask.want)?;
        let (message, edit) = match (&self.kind, answer) {
            (Kind::Method(text), Answer::Holds(true)) => {
                ("usage of a legacy numeric method", Some(text.clone()))
            },
            (Kind::Constant(written), Answer::Listed(Some(path)))
                if written != path && path.contains("::") =>
            {
                ("usage of a legacy numeric constant", Some(path.clone()))
            },
            (Kind::Import, Answer::Listed(Some(path))) => (
                if path.contains("::") {
                    "importing a legacy numeric constant"
                } else {
                    "importing legacy numeric constants"
                },
                None,
            ),
            _ => return None,
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message,
            },
            edit,
        ))
    }
}

#[derive(Default)]
pub struct Sites {
    sites: Vec<Site>,
    aliases: std::collections::HashSet<String>,
}

impl Sites {
    pub fn observe(&mut self, node: &SyntaxNode, edition: Edition) {
        if let Some(tree) = ast::UseTree::cast(node.clone()) {
            if tree.use_tree_list().is_some() {
                return;
            }
            let Some(path) = tree.path() else { return };
            let Some(last) = path.segment().and_then(|s| s.name_ref()) else {
                return;
            };
            if constant(last.text()) || integer(last.text()) {
                if let Some(alias) = tree.rename().and_then(|r| r.name()) {
                    self.aliases.insert(alias.text().to_owned());
                }
                self.sites.extend(Site::new(
                    path.syntax().text_range(),
                    node.text_range(),
                    Kind::Import,
                    node,
                ));
            }
        } else if ast::PathExpr::can_cast(node.kind()) || ast::CallExpr::can_cast(node.kind()) {
            self.sites
                .extend(Site::expression(node, TextSize::default(), node, false));
        } else if let Some(call) = ast::MacroCall::cast(node.clone()) {
            if call
                .path()
                .and_then(|p| p.segment()?.name_ref())
                .is_some_and(|name| {
                    matches!(
                        name.text(),
                        "assert"
                            | "assert_eq"
                            | "assert_ne"
                            | "debug_assert"
                            | "debug_assert_eq"
                            | "debug_assert_ne"
                    )
                })
                && let Some(tree) = call.token_tree()
            {
                let text = tree.syntax().text().to_string();
                if text.contains("::") {
                    let parsed = ast::Expr::parse(&text, edition);
                    if parsed.errors().is_empty() {
                        for part in parsed.tree().syntax().descendants().skip(1) {
                            self.sites.extend(Site::expression(
                                &part,
                                tree.syntax().text_range().start(),
                                node,
                                false,
                            ));
                        }
                    }
                }
            }
        } else if ast::MacroRules::can_cast(node.kind()) {
            self.template(node);
        }
    }

    fn template(&mut self, node: &SyntaxNode) {
        let tokens: Vec<_> = node
            .descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .filter(|t| !t.kind().is_trivia())
            .collect();
        // Token trees retain both punctuation tokens of each path separator.
        for window in tokens.windows(7) {
            let [root, a, b, ty, c, d, name] = window else {
                continue;
            };
            if matches!(root.text(), "std" | "core")
                && [a, b, c, d].iter().all(|token| token.text() == ":")
                && (integer(ty.text()) || matches!(ty.text(), "f32" | "f64"))
                && constant(name.text())
            {
                let range = TextRange::new(root.text_range().start(), name.text_range().end());
                let Some(relative) = range.checked_sub(node.text_range().start()) else {
                    continue;
                };
                self.sites.extend(Site::new(
                    range,
                    range,
                    Kind::Constant(node.text().slice(relative).to_string()),
                    node,
                ));
            }
        }
    }

    #[must_use]
    pub fn finish(mut self, root: &SyntaxNode) -> Vec<Site> {
        if !self.aliases.is_empty() {
            // Revisit only files containing an alias. Imports may follow their uses.
            for expr in root.descendants().filter_map(ast::PathExpr::cast) {
                if expr
                    .path()
                    .and_then(|p| p.as_single_name_ref())
                    .is_some_and(|n| !constant(n.text()) && self.aliases.contains(n.text()))
                {
                    self.sites.extend(Site::expression(
                        expr.syntax(),
                        TextSize::default(),
                        expr.syntax(),
                        true,
                    ));
                }
            }
        }
        self.sites
    }
}

#[cfg(test)]
#[path = "tests/legacy_numeric_constants.rs"]
mod tests;
