use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_type_annotations",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::LetStmt::can_cast(node.kind()) {
            return None;
        }
        let local = ast::LetStmt::cast(node.clone())?;
        (local.ty().is_some() && local.initializer().is_some()).then_some(Self {
            range: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::RedundantTypeAnnotation,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.question().span, Want::RedundantTypeAnnotation)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "redundant type annotation",
            })
    }
}
