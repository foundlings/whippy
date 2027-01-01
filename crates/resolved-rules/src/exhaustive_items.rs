use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasAttrs, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::Lint;

pub struct Site {
    pub range: TextRange,
    pub lint: &'static Lint<'static>,
    name: TextRange,
    message: &'static str,
    indentation: usize,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        crate::exhaustive_enums::lower(node).or_else(|| crate::exhaustive_structs::lower(node))
    }

    pub(crate) fn exported_candidate(
        item: &(impl HasName + HasAttrs + HasVisibility),
        lint: &'static Lint<'static>,
        message: &'static str,
    ) -> Option<Self> {
        if !public_unconditional(item)
            || item
                .attrs()
                .any(|a| a.simple_name().as_deref() == Some("non_exhaustive"))
        {
            return None;
        }
        let visibility = item.visibility()?;
        let indentation = visibility
            .syntax()
            .first_token()?
            .prev_token()
            .map_or(0, |t| {
                t.text().rsplit('\n').next().map_or(0, |line| {
                    line.chars().take_while(|c| c.is_whitespace()).count()
                })
            });
        Some(Self {
            range: crate::code_range(item.syntax()),
            lint,
            name: item.name()?.syntax().text_range(),
            message,
            indentation,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.name, Want::ExportedAdt)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let q = self.question();
        facts.holds(q.span, q.want).then_some(Candidate {
            lint: self.lint,
            range: self.range,
            message: self.message,
        })
    }

    #[must_use]
    pub fn edit(&self) -> crate::SourceEdit {
        crate::SourceEdit {
            range: TextRange::empty(self.range.start()),
            replacement: format!("#[non_exhaustive]\n{}", " ".repeat(self.indentation)),
        }
    }
}

pub(crate) fn public_unconditional(item: &(impl HasVisibility + HasAttrs)) -> bool {
    item.visibility()
        .is_some_and(|v| matches!(v.kind(), ast::VisibilityKind::Pub))
        && !item.attrs().any(|a| {
            matches!(
                a.meta(),
                Some(ast::Meta::CfgMeta(_) | ast::Meta::CfgAttrMeta(_))
            )
        })
}
