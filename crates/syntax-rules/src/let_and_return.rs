//! A block's only use of its final untyped binding is its immediate tail.
use crate::tail_position::unparenthesized;
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, ast, ast::HasAttrs, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::let_and_return",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

pub enum Site {
    Immediate(ra_ap_syntax::TextRange),
    RequiresOutputEvidence {
        range: ra_ap_syntax::TextRange,
        initializer: Span,
    },
}

impl Site {
    #[must_use]
    pub fn question(&self) -> Option<Ask> {
        match self {
            Self::Immediate(_) => None,
            Self::RequiresOutputEvidence { initializer, .. } => Some(Ask {
                span: *initializer,
                want: Want::NonBorrowingCallOutputs,
            }),
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if let Some(Ask { span, want }) = self.question()
            && !matches!(facts.answer(span, want), Some(Answer::Holds(true)))
        {
            return None;
        }
        Some(candidate(self.range()))
    }

    #[must_use]
    pub fn range(&self) -> ra_ap_syntax::TextRange {
        match self {
            Self::Immediate(range) | Self::RequiresOutputEvidence { range, .. } => *range,
        }
    }
}

#[must_use]
pub fn lower(node: &SyntaxNode, edition_2024: bool) -> Option<Site> {
    let list = ast::StmtList::cast(node.clone())?;
    let tail = list.tail_expr()?;
    let ast::Expr::PathExpr(local) = unparenthesized(tail.clone())? else {
        return None;
    };
    let path = local.path()?;
    if path.qualifier().is_some() || tail.attrs().next().is_some() {
        return None;
    }
    let name = path.segment()?.name_ref()?;
    let ast::Stmt::LetStmt(statement) = list.statements().last()? else {
        return None;
    };
    if statement.ty().is_some()
        || statement.let_else().is_some()
        || statement.attrs().next().is_some()
        || statement
            .syntax()
            .siblings_with_tokens(ra_ap_syntax::Direction::Next)
            .skip(1)
            .take_while(|part| part.as_token().is_some())
            .any(|part| part.kind() != SyntaxKind::WHITESPACE)
    {
        return None;
    }
    let mut pattern = statement.pat()?;
    while let ast::Pat::ParenPat(group) = pattern {
        pattern = group.pat()?;
    }
    let ast::Pat::IdentPat(binding) = pattern else {
        return None;
    };
    if binding.ref_token().is_some()
        || binding.pat().is_some()
        || binding.name()?.text() != name.text()
    {
        return None;
    }
    let input = statement.initializer()?;
    // Expansion provenance determines whether the initializer may move.
    if matches!(unparenthesized(input.clone())?, ast::Expr::MacroExpr(_)) {
        return None;
    }
    if !edition_2024
        && input
            .syntax()
            .descendants()
            .any(|child| matches!(child.kind(), SyntaxKind::REF_EXPR | SyntaxKind::INDEX_EXPR))
    {
        return None;
    }
    let range = tail.syntax().text_range();
    if !edition_2024
        && input.syntax().descendants().any(|child| {
            matches!(
                child.kind(),
                SyntaxKind::CALL_EXPR | SyntaxKind::METHOD_CALL_EXPR
            )
        })
    {
        let initializer = input.syntax().text_range();
        Some(Site::RequiresOutputEvidence {
            range,
            initializer: Span {
                start: initializer.start().into(),
                end: initializer.end().into(),
            },
        })
    } else {
        Some(Site::Immediate(range))
    }
}

#[must_use]
pub fn candidate(range: ra_ap_syntax::TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "returning the result of a `let` binding from a block",
    }
}

#[cfg(test)]
#[path = "tests/let_and_return.rs"]
mod tests;
