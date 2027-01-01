//! Boxed returns whose known payload is small enough to return directly.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasName, HasVisibility, HasGenericArgs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_box_returns",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        if function.name()?.text().contains("box") || function.visibility().is_some() {
            return None;
        }
        if let Some(items) = function
            .syntax()
            .parent()
            .and_then(ast::AssocItemList::cast)
            && items
                .syntax()
                .parent()
                .and_then(ast::Impl::cast)
                .is_some_and(|implementation| implementation.trait_().is_some())
        {
            return None;
        }
        let return_type = function.ret_type()?.ty()?;
        if function
            .syntax()
            .parent()
            .and_then(|items| items.parent())
            .and_then(ast::Trait::cast)
            .is_some_and(|owner| owner.visibility().is_some())
        {
            return None;
        }
        let ast::Type::PathType(path) = &return_type else {
            return None;
        };
        path.path()?.segment()?.generic_arg_list()?;
        Some(Self {
            range: return_type.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::SmallBoxReturn)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String, crate::SourceEdit)> {
        let Answer::Listed(Some(payload)) = facts.answer(self.ask().span, Want::SmallBoxReturn)?
        else {
            return None;
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "boxed return of a small sized type",
            },
            format!("boxed return of the sized type `{payload}`"),
            crate::SourceEdit {
                range: self.range,
                replacement: payload.clone(),
            },
        ))
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_box_returns.rs"]
mod tests;
