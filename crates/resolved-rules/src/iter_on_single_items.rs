//! Detect iterator calls on written single-item arrays and standard `Some` values.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_on_single_items",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    message: &'static str,
    replacement: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Vec<Self> {
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            return Self::method(&call).into_iter().collect();
        }
        let Some(macro_call) = ast::MacroCall::cast(node.clone()) else {
            return Vec::new();
        };
        let Some(name) = macro_call
            .path()
            .and_then(|path| path.segment())
            .and_then(|segment| segment.name_ref())
        else {
            return Vec::new();
        };
        if !matches!(name.text(), "assert_eq" | "debug_assert_eq") {
            return Vec::new();
        }
        let Some(tree) = macro_call.token_tree() else {
            return Vec::new();
        };
        let base = tree.syntax().text_range().start();
        if !tree.syntax().text().contains_char('.') {
            return Vec::new();
        }
        let parsed = ast::Expr::parse(
            &format!("f{}", tree.syntax().text()),
            ra_ap_syntax::Edition::CURRENT,
        );
        let Some(ast::Expr::CallExpr(wrapper)) = ast::Expr::cast(parsed.syntax_node()) else {
            return Vec::new();
        };
        wrapper
            .arg_list()
            .into_iter()
            .flat_map(|args| args.args())
            .flat_map(|argument| {
                argument
                    .syntax()
                    .descendants()
                    .filter_map(ast::MethodCallExpr::cast)
                    .filter_map(move |call| {
                        let site = Self::method(&call)?;
                        let range = call
                            .syntax()
                            .text_range()
                            .checked_sub(1.into())?
                            .checked_add(base)?;
                        Some(Self { range, ..site })
                    })
            })
            .collect()
    }

    fn method(call: &ast::MethodCallExpr) -> Option<Self> {
        let name = call.name_ref()?;
        let (message, prefix) = match name.text() {
            "iter" => ("`iter` call on a collection with only one item", "&"),
            "iter_mut" => ("`iter_mut` call on a collection with only one item", "&mut "),
            "into_iter" => ("`into_iter` call on a collection with only one item", ""),
            _ => return None,
        };
        if call.arg_list()?.args().next().is_some()
            || crate::iter_on_empty_collections::constrained(call.syntax())
        {
            return None;
        }
        let item = match call.receiver()? {
            ast::Expr::ArrayExpr(array) => {
                let ast::ArrayExprKind::ElementList(mut elements) = array.kind() else {
                    return None;
                };
                let item = elements.next()?;
                if elements.next().is_some() {
                    return None;
                }
                item.syntax().text().to_string()
            },
            ast::Expr::CallExpr(value) => {
                let args = value.arg_list()?;
                let mut arguments = args.args();
                let item = arguments.next()?;
                if arguments.next().is_some() {
                    return None;
                }
                let ast::Expr::PathExpr(path) = value.expr()? else {
                    return None;
                };
                if path.path()?.segment()?.name_ref()?.text() != "Some" {
                    return None;
                }
                item.syntax().text().to_string()
            },
            _ => return None,
        };
        Some(Self {
            range: call.syntax().text_range(),
            message,
            replacement: format!("std::iter::once({prefix}{item})"),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::SingleIterator)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !matches!(
            facts.answer(crate::span(self.range), Want::SingleIterator)?,
            Answer::Holds(true)
        ) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: self.message,
            },
            crate::SourceEdit {
                range: self.range,
                replacement: self.replacement.clone(),
            },
        ))
    }
}

