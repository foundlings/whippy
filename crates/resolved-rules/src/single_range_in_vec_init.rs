use crate::{ask, code_range, container_type};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};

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
            let elements = array.exprs().collect::<Vec<_>>();
            let [element] = elements.as_slice() else {
                return None;
            };
            return is_range(element).then_some(Self {
                range: code_range(node),
                macro_call: None,
            });
        }
        let call = ast::MacroCall::cast(node.clone())?;
        let path = call.path()?.syntax().text().to_string();
        if path.rsplit("::").next().is_none_or(|segment| segment.trim() != "vec") {
            return None;
        }
        let tree = call.token_tree()?;
        let mut range_operators = 0;
        let mut has_separator = false;
        for token in tree
            .syntax()
            .descendants_with_tokens()
            .filter_map(|element| element.into_token())
        {
            match token.text() {
                ".." | "..=" => range_operators += 1,
                "," | ";" => has_separator = true,
                _ => {},
            }
        }
        if range_operators != 1 || has_separator {
            return None;
        }
        let macro_type = call
            .syntax()
            .parent()
            .and_then(ast::MacroExpr::cast)?
            .syntax()
            .text_range();
        Some(Self {
            range: code_range(node),
            macro_call: Some(macro_type),
        })
    }

    pub fn ask(&self, output: &mut Vec<whippy_evidence::Ask>) {
        if let Some(range) = self.macro_call {
            output.push(ask(range, Want::Type));
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let standard_macro = self.macro_call.is_none_or(|range| {
            let ask = ask(range, Want::Type);
            container_type::is_vector(facts.answer(ask.span, ask.want))
        });
        standard_macro.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "a `Vec` initialized with a single range",
        })
    }
}

fn is_range(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::RangeExpr(_))
}

#[cfg(test)]
#[path = "tests/single_range_in_vec_init.rs"]
mod tests;
