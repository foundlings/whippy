//! Reserved root module names used by Cargo targets.
use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "special_module_name",
    groups: &[],
    default: Level::Warn,
};

pub struct Site {
    pub candidate: Candidate,
    pub attributes: Vec<ast::Attr>,
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let module = ast::Module::cast(node.clone())?;
    let name = module.name()?;
    let source = module.syntax().parent().and_then(ast::SourceFile::cast)?;
    if !matches!(name.text(), "lib" | "main")
        || module.item_list().is_some()
        || module.semicolon_token().is_none()
        || module
            .attrs()
            .any(|attr| attr.simple_name().as_deref() == Some("path"))
    {
        return None;
    }
    let range = module.mod_token()?.text_range();
    Some(Site {
        candidate: Candidate {
            lint: &LINT,
            range,
            message: "module declaration uses a special name",
        },
        attributes: source.attrs().chain(module.attrs()).collect(),
    })
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    lower(node).map(|site| site.candidate)
}

#[cfg(test)]
#[path = "tests/special_module_name.rs"]
mod tests;
