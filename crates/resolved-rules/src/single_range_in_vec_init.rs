use crate::{ask, code_range};
use ra_ap_syntax::{AstNode, Edition, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Definition, Facts, Origin, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::single_range_in_vec_init",
    groups: &["clippy::suspicious", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    macro_call: Option<TextRange>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(array) = ast::ArrayExpr::cast(node.clone()) {
            return single_range(&array).then_some(Self {
                range: code_range(node),
                macro_call: None,
            });
        }
        let call = ast::MacroCall::cast(node.clone())?;
        if call.path()?.as_single_name_ref()?.text() != "vec" {
            return None;
        }
        let tree = call.token_tree()?;
        let syntax = tree.syntax();
        let start = syntax
            .first_token()?
            .text_range()
            .end()
            .checked_sub(syntax.text_range().start())?;
        let end = syntax
            .last_token()?
            .text_range()
            .start()
            .checked_sub(syntax.text_range().start())?;
        if end <= start || !syntax.text().contains_char('.') {
            return None;
        }
        // Inside a token tree, the two dots in a range can be separate tokens.
        // Parse a list so repetitions, nested calls and trailing commas stay distinct.
        let contents = syntax.text().slice(TextRange::new(start, end));
        let parsed = ast::Expr::parse(&format!("[{contents}]"), Edition::CURRENT);
        if !parsed.errors().is_empty() {
            return None;
        }
        let ast::Expr::ArrayExpr(array) = parsed.tree() else {
            return None;
        };
        single_range(&array).then_some(Self {
            range: code_range(node),
            macro_call: Some(call.syntax().text_range()),
        })
    }

    #[must_use]
    pub fn macro_name(&self) -> Option<&'static str> {
        self.macro_call.map(|_| "vec")
    }

    pub fn ask(&self, output: &mut Vec<whippy_evidence::Ask>) {
        if let Some(range) = self.macro_call {
            output.push(ask(range, Want::Definition));
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let standard_macro = self.macro_call.is_none_or(|range| {
            matches!(
                facts.definition(ask(range, Want::Definition).span),
                Some(Definition::Macro { origin: Origin::Builtin, path, .. }) if path.ends_with("::vec")
            )
        });
        standard_macro.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "a `Vec` initialized with a single range",
        })
    }
}

fn single_range(array: &ast::ArrayExpr) -> bool {
    let ast::ArrayExprKind::ElementList(mut elements) = array.kind() else {
        return false;
    };
    let Some(ast::Expr::RangeExpr(range)) = elements.next() else {
        return false;
    };
    elements.next().is_none()
        && !range
            .syntax()
            .children()
            .filter_map(ast::Literal::cast)
            .any(|literal| matches!(literal.kind(), ast::LiteralKind::FloatNumber(_)))
}

#[cfg(test)]
#[path = "tests/single_range_in_vec_init.rs"]
mod tests;
