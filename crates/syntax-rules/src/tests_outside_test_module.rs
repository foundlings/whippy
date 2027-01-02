//! Test functions written outside a `#[cfg(test)]` module.
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::tests_outside_test_module",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(function: &ast::Fn) -> Option<Candidate> {
    if !function
        .attrs()
        .any(|attr| attr.simple_name().as_deref() == Some("test"))
        || function.attrs().any(is_cfg_test)
        || function
            .syntax()
            .ancestors()
            .filter_map(ast::Module::cast)
            .any(|module| module.attrs().any(is_cfg_test))
    {
        return None;
    }

    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(
            function.fn_token()?.text_range().start(),
            function.syntax().text_range().end(),
        ),
        message: "this function marked with `#[test]` is outside a `#[cfg(test)]` module",
    })
}

fn is_cfg_test(attr: ast::Attr) -> bool {
    let Some(ast::Meta::CfgMeta(cfg)) = attr.meta() else {
        return false;
    };
    cfg.cfg_predicate().is_some_and(|predicate| {
        matches!(predicate, ast::CfgPredicate::CfgAtom(atom)
            if atom.eq_token().is_none()
                && atom.ident_token().is_some_and(|ident| ident.text() == "test"))
    })
}

#[cfg(test)]
#[path = "tests/tests_outside_test_module.rs"]
mod tests;
