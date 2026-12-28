use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasName, HasTypeBounds, HasGenericArgs},
};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::implied_bounds_in_impls",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
}

fn trait_name(bound: &ast::TypeBound) -> Option<String> {
    if bound.for_binder().is_some() || bound.question_mark_token().is_some() {
        return None;
    }
    let ast::Type::PathType(path) = bound.ty()? else {
        return None;
    };
    let path = path.path()?;
    if path.qualifier().is_some() {
        return None;
    }
    let segment = path.segment()?;
    if segment.generic_arg_list().is_some() {
        return None;
    }
    Some(segment.name_ref()?.text().to_string())
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode, root: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let written = ast::ImplTraitType::cast(node.clone())?;
        let bounds = written.type_bound_list()?;
        let bound_nodes: Vec<_> = bounds
            .bounds()
            .filter_map(|bound| trait_name(&bound).map(|name| (name, bound.syntax().text_range())))
            .collect();
        if bound_nodes.len() < 2 {
            return None;
        }
        let mut traits = root.descendants().filter_map(ast::Trait::cast);
        let range = traits.find_map(|item| {
            let name = item.name()?;
            if !bound_nodes
                .iter()
                .any(|(written, _)| name.text() == written)
            {
                return None;
            }
            item.type_bound_list()?.bounds().find_map(|bound| {
                let parent = trait_name(&bound)?;
                bound_nodes
                    .iter()
                    .find_map(|(written, span)| (parent == *written).then_some(*span))
            })
        });
        range.map(|range| Self { range })
    }

    #[must_use]
    pub fn check(&self) -> Candidate {
        Candidate {
            lint: &LINT,
            range: self.range,
            message: "this bound is already implied by another trait bound",
        }
    }
}

#[cfg(test)]
#[path = "tests/implied_bounds_in_impls.rs"]
mod tests;
