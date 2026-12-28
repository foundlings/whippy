use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::useless_nonzero_new_unchecked", groups: &["clippy::complexity", "clippy::default"], default: Level::Warn };

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    definition: Ask,
}

impl Site {
pub fn lower(node: &SyntaxNode) -> Option<Self> {
    let call = ast::CallExpr::cast(node.clone())?;
    let function = call.expr()?.syntax().text().to_string().replace(' ', "");
    let arguments = call.arg_list()?.args().collect::<Vec<_>>();
    if !function.contains("NonZero") || !function.ends_with("::new_unchecked") || arguments.len() != 1 { return None; }
    if !crate::constant_context::contains(node) || !crate::msrv::supports_at(node, (1, 83)) { return None; }
    let value = arguments.first()?.syntax().text().to_string();
    if value.parse::<u128>().is_err() || value == "0" { return None; }
    let const_block = node.ancestors().filter_map(ast::BlockExpr::cast)
        .find(|block| block.const_token().is_some());
    let unsafe_block = node.ancestors().find_map(ast::BlockExpr::cast)
        .filter(|block| block.unsafe_token().is_some()
            && block.stmt_list().is_none_or(|list| list.statements().next().is_none())
            && block.stmt_list().and_then(|list| list.tail_expr()).is_some_and(|tail| tail.syntax().text_range() == node.text_range()))
        .map(|block| block.syntax().text_range());
    let range = const_block.map(|block| block.syntax().text_range())
        .or(unsafe_block)
        .unwrap_or(node.text_range());
    Some(Self {
        range,
        definition: crate::range_context::ask(node.text_range(), Want::Definition),
    })
}

pub fn ask(self) -> Ask { self.definition }

pub fn check(self, facts: &Facts) -> Option<Candidate> {
    let standard = matches!(facts.definition(self.definition.span), Some(Definition::Method {
        owner: Owner::Inherent { origin: Origin::Builtin, path }, name
    }) if name == "new_unchecked" && (path.ends_with("num::nonzero::NonZero") || path.ends_with("num::NonZero")));
    standard.then_some(Candidate {
        lint: &LINT,
        range: self.range,
        message: "use `NonZero::new` and `unwrap` in this const context",
    })
}
}

#[cfg(test)]
#[path = "tests/useless_nonzero_new_unchecked.rs"]
mod tests;
