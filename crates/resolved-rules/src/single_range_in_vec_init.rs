use crate::{ask, code_range};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::RangeItem};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Definition, Facts, Origin, Want};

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
        if call.path()?.segment()?.name_ref()?.text() != "vec" {
            return None;
        }
        let tree = call.token_tree()?;
        let written = tree.syntax().text().to_string();
        let inner = written.trim().trim_start_matches('(').trim_end_matches(')');
        if !inner.contains("..") || inner.contains(',') || inner.contains(';') {
            return None;
        }
        Some(Self {
            range: code_range(node),
            macro_call: Some(node.text_range()),
        })
    }

    pub fn ask(&self, output: &mut Vec<whippy_evidence::Ask>) {
        if let Some(range) = self.macro_call {
            output.push(ask(range, Want::Definition));
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let standard_macro = self.macro_call.is_none_or(|range| {
            let ask = ask(range, Want::Definition);
            matches!(facts.answer(ask.span, ask.want),
                Some(Answer::Definition(Definition::Macro { origin: Origin::Builtin, path, .. }))
                    if path.ends_with("::vec"))
        });
        standard_macro.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "a `Vec` initialized with a single range",
        })
    }
}

fn is_range(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::RangeExpr(range)
        if range.start().is_some() && range.end().is_some())
}

#[cfg(test)]
#[path = "tests/single_range_in_vec_init.rs"]
mod tests;
