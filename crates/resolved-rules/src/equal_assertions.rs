//! Candidate operands in direct assertions and fixed local macro templates.
use super::{Operation, Proof, in_test_function, plausible};
use ra_ap_syntax::{
    AstNode, Direction, Edition, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasName, HasArgList},
};
use whippy_evidence::Span;

#[derive(Clone, Copy)]
pub(super) struct Assertion {
    pub bang: Span,
    pub message: &'static str,
    range: TextRange,
}

impl Assertion {
    fn lower(name: &str, bang: TextRange, tree: &ast::TokenTree, edition: Edition) -> Option<Self> {
        let message = match name {
            "assert_eq" => "identical args used in this `assert_eq!` macro call",
            "assert_ne" => "identical args used in this `assert_ne!` macro call",
            "debug_assert_eq" => "identical args used in this `debug_assert_eq!` macro call",
            "debug_assert_ne" => "identical args used in this `debug_assert_ne!` macro call",
            _ => return None,
        };
        let input = tree.to_string();
        let inner = input.get(1..input.len().checked_sub(1)?)?;
        let parsed = ast::Expr::parse(&format!("f({inner})"), edition);
        if !parsed.errors().is_empty() {
            return None;
        }
        let ast::Expr::CallExpr(call) = parsed.tree() else {
            return None;
        };
        let args = call.arg_list()?;
        let mut parts = args.args();
        let first = parts.next()?;
        let second = parts.next()?;
        if !plausible(&first, &second, 8)
            && !matches!(
                (&first, &second),
                (ast::Expr::Literal(_), ast::Expr::Literal(_))
            )
        {
            return None;
        }
        let offset = tree.syntax().text_range().start().checked_sub(1.into())?;
        let range = first
            .syntax()
            .text_range()
            .cover(second.syntax().text_range())
            .checked_add(offset)?;
        Some(Self {
            message,
            bang: crate::span(bang),
            range,
        })
    }

    fn operation(self, call: TextRange) -> Operation {
        Operation {
            range: self.range,
            proof: Proof::Assertion(call, self),
        }
    }
}

#[derive(Default)]
pub struct Assertions {
    templates: std::collections::HashMap<String, Vec<Assertion>>,
}

impl Assertions {
    pub fn collect(&mut self, node: &SyntaxNode, edition: Edition, out: &mut Vec<Operation>) {
        if let Some(call) = ast::MacroCall::cast(node.clone()) {
            if let Some(name) = call.path().and_then(|p| p.segment()?.name_ref())
                && let Some(bang) = call.excl_token()
                && let Some(tree) = call.token_tree()
                && let Some(site) = Assertion::lower(name.text(), bang.text_range(), &tree, edition)
                && !in_test_function(node)
            {
                out.push(site.operation(node.text_range()));
            }
            return;
        }
        let Some(name) = ast::MacroRules::cast(node.clone()).and_then(|def| def.name()) else {
            return;
        };
        for tree in node.descendants().filter_map(ast::TokenTree::cast) {
            let mut before = tree
                .syntax()
                .siblings_with_tokens(Direction::Prev)
                .skip(1)
                .filter(|e| !e.kind().is_trivia());
            if let Some(bang) = before.next().filter(|t| t.kind() == SyntaxKind::BANG)
                && let Some(label) = before
                    .next()
                    .and_then(ra_ap_syntax::NodeOrToken::into_token)
                && let Some(site) =
                    Assertion::lower(label.text(), bang.text_range(), &tree, edition)
            {
                self.templates
                    .entry(name.to_string())
                    .or_default()
                    .push(site);
            }
        }
    }

    pub fn finish(self, root: &SyntaxNode, out: &mut Vec<Operation>) {
        if self.templates.is_empty() {
            return;
        }
        for call in root.descendants().filter_map(ast::MacroCall::cast) {
            if let Some(name) = call.path().and_then(|p| p.segment()?.name_ref())
                && let Some(sites) = self.templates.get(name.text())
                && !in_test_function(call.syntax())
            {
                out.extend(
                    sites
                        .iter()
                        .map(|site| site.operation(call.syntax().text_range())),
                );
            }
        }
    }
}
