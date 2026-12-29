//! Written test functions with a redundant name prefix.
use ra_ap_syntax::{
    AstNode, Edition, SourceFile,
    ast::{self, HasAttrs, HasModuleItem, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_test_prefix",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(function: &ast::Fn) -> Option<Candidate> {
    let name = function.name()?;
    if !name.text().trim_start_matches("r#").starts_with("test_")
        || function
            .syntax()
            .parent()
            .is_some_and(|parent| ast::AssocItemList::can_cast(parent.kind()))
        || !function
            .attrs()
            .any(|attr| attr.simple_name().as_deref() == Some("test"))
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: name.syntax().text_range(),
        message: "redundant `test_` prefix in test function name",
    })
}

/// Suggest a written rename. Written collisions are conservative because
/// cfg selection and semantic name resolution can change the binding.
#[must_use]
pub fn replacement(function: &ast::Fn) -> Option<String> {
    let name = function.name()?;
    let name = name.text();
    let suffix = name.trim_start_matches("r#").trim_start_matches("test_");
    if suffix.is_empty() || suffix == "_" {
        return None;
    }
    let declaration = format!("fn {suffix}() {{}}");
    if !SourceFile::parse(&declaration, Edition::LATEST)
        .errors()
        .is_empty()
    {
        return None;
    }

    let same_name = |name: Option<ast::Name>| {
        name.is_some_and(|name| name.text().trim_start_matches("r#") == suffix)
    };
    let module_collision = function
        .syntax()
        .ancestors()
        .skip(1)
        .find_map(|node| {
            if let Some(items) = ast::ItemList::cast(node.clone()) {
                Some(items.items().any(
                    |item| matches!(item, ast::Item::Fn(sibling) if same_name(sibling.name())),
                ))
            } else {
                let file = SourceFile::cast(node)?;
                Some(file.items().any(
                    |item| matches!(item, ast::Item::Fn(sibling) if same_name(sibling.name())),
                ))
            }
        })
        .unwrap_or_default();

    let body_reference = function.body().is_some_and(|body| {
        body.syntax()
            .descendants()
            .filter_map(ast::PathExpr::cast)
            .any(|expr| {
                expr.path()
                    .and_then(|path| path.segment())
                    .and_then(|segment| segment.name_ref())
                    .is_some_and(|reference| reference.text().trim_start_matches("r#") == suffix)
            })
    });
    Some(if module_collision || body_reference {
        format!("{suffix}_works")
    } else {
        suffix.to_owned()
    })
}
