use ra_ap_syntax::{AstNode, TextRange, SyntaxNode, ast};
use ra_ap_syntax::ast::HasName;
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::expl_impl_clone_on_copy",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Implementation {
    pub range: TextRange,
    asked: TextRange,
}

impl Implementation {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let implementation = ast::Impl::cast(node.clone())?;
        implementation.trait_()?;
        let has_clone_method = implementation.assoc_item_list()?.assoc_items().any(|item| {
            matches!(item, ast::AssocItem::Fn(method)
                if method.name().is_some_and(|name| name.text() == "clone"))
        });
        if !has_clone_method {
            return None;
        }
        Some(Self {
            range: crate::code_range(implementation.syntax()),
            asked: implementation.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.asked.start().into(),
                end: self.asked.end().into(),
            },
            want: Want::ExplImplCloneOnCopy,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Finding> {
        let question = self.ask();
        let Answer::Spans(spans) = facts.answer(question.span, question.want)? else {
            return None;
        };
        let declaration = spans.first()?;
        let companion = (declaration.start < declaration.end)
            .then(|| TextRange::new(declaration.start.into(), declaration.end.into()))?;
        Some(Finding {
            candidate: Candidate {
                lint: &LINT,
                range: self.range,
                message: "you are implementing `Clone` explicitly on a `Copy` type",
            },
            declaration: companion,
        })
    }
}

pub struct Finding {
    pub candidate: Candidate,
    /// The same-file type declaration used for type-level lint expectations.
    pub declaration: TextRange,
}

#[cfg(test)]
#[path = "tests/expl_impl_clone_on_copy.rs"]
mod tests;
