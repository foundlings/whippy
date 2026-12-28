use crate::declare_interior_mutable_const::Site as Declaration;
use ra_ap_syntax::{AstNode, TextRange, ast};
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
        let reference = ast::RefExpr::cast(node.clone())?;
        let ast::Expr::PathExpr(path) = reference.expr()? else {
            return None;
        };
        let name = path.path()?.segment()?.name_ref()?.text().to_string();
        Some(Self {
            range: path.syntax().text_range(),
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
