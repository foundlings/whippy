use ra_ap_syntax::{AstNode, HasName, HasTypeBounds, TextRange, ast};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::implied_bounds_in_impls",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site { pub range: TextRange }

fn trait_name(bound: &ast::TypeBound) -> Option<String> {
    if bound.for_binder().is_some() || bound.question_mark_token().is_some() { return None; }
    let ast::Type::PathType(path) = bound.ty()? else { return None; };
    let path = path.path()?;
    if path.qualifier().is_some() { return None; }
    let segment = path.segment()?;
    if segment.generic_arg_list().is_some() { return None; }
    Some(segment.name_ref()?.text().to_string())
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode, root: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let written = ast::ImplTraitType::cast(node.clone())?;
        let bounds = written.type_bound_list()?;
        let bound_nodes: Vec<_> = bounds.bounds().filter_map(|bound| {
            trait_name(&bound).map(|name| (name, bound.syntax().text_range()))
        }).collect();
        let names: Vec<_> = bound_nodes.iter().map(|(name, _)| name.clone()).collect();
        if names.len() < 2 { return None; }
        let implied = root.descendants().filter_map(ast::Trait::cast).flat_map(|item| {
            let name = item.name().map(|name| name.text().to_string());
            let supers: Vec<_> = item.type_bound_list().into_iter().flat_map(|list| list.bounds())
                .filter_map(|bound| trait_name(&bound)).collect();
            name.into_iter().flat_map(move |name| supers.iter().cloned().map(move |parent| (name.clone(), parent)))
        });
        let implied: std::collections::HashSet<_> = implied.collect();
        let range = names.iter().enumerate().find_map(|(index, child)| {
            names.iter().enumerate().skip(index + 1).find_map(|(parent_index, parent)| {
                implied.contains(&(child.clone(), parent.clone()))
                    .then(|| bound_nodes.get(parent_index).map(|(_, range)| *range))
                    .flatten()
            })
        });
        range.map(|range| Self { range })
    }

    #[must_use]
    pub fn check(&self) -> Candidate {
        Candidate { lint: &LINT, range: self.range, message: "this bound is already implied by another trait bound" }
    }
}

#[cfg(test)]
#[path = "tests/implied_bounds_in_impls.rs"]
mod tests;
