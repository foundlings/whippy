use crate::declare_interior_mutable_const::Site as Declaration;
use ra_ap_syntax::{AstNode, TextRange, ast::{self, HasGenericParams, HasName}};
use whippy_candidate::Candidate;
use whippy_evidence::Facts;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::borrow_interior_mutable_const",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    name: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let (expression, range) = if let Some(reference) = ast::RefExpr::cast(node.clone()) {
            (reference.expr()?, reference.syntax().text_range())
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            let name = call.name_ref()?.text();
            if !matches!(name, "get" | "set" | "swap") {
                return None;
            }
            let receiver = call.receiver()?;
            let range = receiver.syntax().text_range();
            (receiver, range)
        } else {
            return None;
        };
        let path = expression
            .syntax()
            .descendants()
            .filter_map(ast::PathExpr::cast)
            .find_map(|path| path.path())?;
        if let Some(qualifier) = path.qualifier()
            && let Some(name) = qualifier.segment()?.name_ref()
            && node.ancestors().any(|ancestor| {
                let parameters = ast::Fn::cast(ancestor.clone())
                    .and_then(|item| item.generic_param_list())
                    .or_else(|| {
                        ast::Impl::cast(ancestor.clone())
                            .and_then(|item| item.generic_param_list())
                    })
                    .or_else(|| {
                        ast::Trait::cast(ancestor).and_then(|item| item.generic_param_list())
                    });
                parameters.is_some_and(|parameters| {
                    parameters.generic_params().any(|parameter| {
                        matches!(parameter, ast::GenericParam::TypeParam(item)
                            if item.name().is_some_and(|item| item.text() == name.text()))
                    })
                })
            })
        {
            return None;
        }
        let name = path.segment()?.name_ref()?.text().to_string();
        Some(Self {
            range,
            name,
        })
    }
    #[must_use]
    pub fn names_constant(&self, name: &str) -> bool {
        self.name == name
    }
    #[must_use]
    pub fn check(&self, declarations: &[Declaration], facts: &Facts) -> Option<Candidate> {
        let mut matching = declarations.iter().filter(|item| item.name == self.name);
        let declaration = matching.next()?;
        (matching.next().is_none() && declaration.path_resolves(facts)).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this borrows a copy of a constant with interior mutability",
        })
    }
}

#[cfg(test)]
#[path = "tests/borrow_interior_mutable_const.rs"]
mod tests;
