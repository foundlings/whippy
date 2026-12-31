//! Standard Drop trait objects in borrowed parameters and boxed aliases.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasGenericArgs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, StandardTrait, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "dyn_drop",
    groups: &[],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    box_path: Option<TextRange>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::TypeBound::can_cast(node.kind()) {
            return None;
        }
        let bound = ast::TypeBound::cast(node.clone())?;
        let list = bound.syntax().parent()?;
        if !ast::TypeBoundList::can_cast(list.kind())
            || !list
                .parent()
                .is_some_and(|parent| ast::DynTraitType::can_cast(parent.kind()))
        {
            return None;
        }
        let ast::Type::PathType(path_type) = bound.ty()? else {
            return None;
        };
        if path_type.path()?.segment()?.name_ref()?.text() != "Drop" {
            return None;
        }

        let range = path_type.syntax().text_range();
        let object = bound
            .syntax()
            .ancestors()
            .find_map(ast::DynTraitType::cast)?;
        let parent = object.syntax().parent()?;
        if ast::RefType::can_cast(parent.kind()) {
            let borrowed_parameter = parent
                .ancestors()
                .find_map(ast::Param::cast)
                .is_some_and(|parameter| {
                    matches!(parameter.ty(), Some(ast::Type::RefType(reference))
                        if reference.syntax().text_range().contains_range(object.syntax().text_range()))
                });
            return borrowed_parameter.then_some(Self {
                range,
                box_path: None,
            });
        }
        let alias = object.syntax().ancestors().find_map(ast::TypeAlias::cast)?;
        let ast::Type::PathType(alias_type) = alias.ty()? else {
            return None;
        };
        let path = alias_type.path()?;
        let argument_contains_object = path
            .segment()?
            .generic_arg_list()?
            .generic_args()
            .any(|argument| {
                matches!(argument, ast::GenericArg::TypeArg(type_argument)
                    if type_argument.syntax().text_range().contains_range(object.syntax().text_range()))
            });
        argument_contains_object.then_some(Self {
            range,
            box_path: Some(path.syntax().text_range()),
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![crate::ask(
            self.range,
            Want::StandardTrait(StandardTrait::Drop),
        )];
        asks.extend(
            self.box_path
                .map(|range| crate::ask(range, Want::BuiltinTypePath)),
        );
        asks
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let drop = crate::ask(self.range, Want::StandardTrait(StandardTrait::Drop));
        if !facts.holds(drop.span, drop.want) {
            return None;
        }
        if let Some(range) = self.box_path
            && !matches!(
                facts.answer(crate::span(range), Want::BuiltinTypePath),
                Some(Answer::Listed(Some(path))) if path == "boxed::Box"
            )
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "trait objects of the form `dyn Drop` are useless",
        })
    }
}

#[cfg(test)]
#[path = "tests/dyn_drop.rs"]
mod tests;
