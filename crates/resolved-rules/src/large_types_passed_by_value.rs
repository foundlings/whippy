use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use ra_ap_syntax::ast::{HasAttrs, HasVisibility};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::large_types_passed_by_value",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,

    type_text: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let parameter = ast::Param::cast(node.clone())?;
        let function = parameter
            .syntax()
            .parent()?
            .parent()
            .and_then(ast::Fn::cast)?;
        if function.visibility().is_some()
            || function.abi().is_some()
            || function.attrs().any(|attr| {
                attr.syntax()
                    .text()
                    .to_string()
                    .split_whitespace()
                    .collect::<String>()
                    == "#[inline(always)]"
            })
        {
            return None;
        }
        if let Some(owner) = function.syntax().parent().and_then(|list| list.parent())
            && (ast::Impl::cast(owner.clone()).is_some_and(|imp| imp.trait_().is_some())
                || ast::Trait::cast(owner).is_some_and(|t| t.visibility().is_some()))
        {
            return None;
        }
        if !matches!(parameter.pat()?,ast::Pat::IdentPat(p) if p.mut_token().is_none() && p.ref_token().is_none() && p.pat().is_none())
        {
            return None;
        }
        let ty = parameter.ty()?;
        if matches!(ty, ast::Type::RefType(_)) {
            return None;
        }
        Some(Self {
            range: ty.syntax().text_range(),
            type_text: ty.syntax().text().to_string(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::CopyArgumentSize)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String, crate::SourceEdit)> {
        let Answer::Sizes(sizes) = facts.answer(self.ask().span, Want::CopyArgumentSize)? else {
            return None;
        };
        let &[size] = sizes.as_slice() else {
            return None;
        };
        const LIMIT: u64 = 256;
        if size <= LIMIT {
            return None;
        }
        let candidate = Candidate {
            lint: &LINT,
            range: self.range,
            message: "large Copy argument passed by value",
        };
        let message = format!(
            "this argument ({size} byte) is passed by value, but might be more efficient if passed by reference (limit: {LIMIT} byte)"
        );
        let edit = crate::SourceEdit {
            range: self.range,
            replacement: format!("&{}", self.type_text),
        };
        Some((candidate, message, edit))
    }
}

#[cfg(test)]
#[path = "tests/large_types_passed_by_value.rs"]
mod tests;
