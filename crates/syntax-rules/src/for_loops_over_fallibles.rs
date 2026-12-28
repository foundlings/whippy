//! A direct loop over Option or Result visits at most one value.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasLoopBody};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Origin, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "for_loops_over_fallibles",
    groups: &[],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    ask: Ask,
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::ForExpr::cast(node.clone())?;
        let body = expression.loop_body()?;
        let iterable = node
            .children()
            .filter_map(ast::Expr::cast)
            .find(|child| child.syntax() != body.syntax())?;
        let range = iterable.syntax().text_range();
        Some(Self {
            range,
            ask: Ask {
                span: Span {
                    start: range.start().into(),
                    end: range.end().into(),
                },
                want: Want::Type,
            },
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.ask
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let mut ty = facts.type_of(self.ask.span)?;
        if let Type::Reference(inner) = ty {
            ty = inner
        }
        let Type::Adt {
            origin: Origin::Builtin,
            path,
            ..
        } = ty
        else {
            return None;
        };
        if !matches!(path.as_str(), "option::Option" | "result::Result") {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "for-looping over an `Option` or a `Result`, which is more clearly expressed as an `if let`",
        })
    }
}

#[cfg(test)]
#[path = "tests/for_loops_over_fallibles.rs"]
mod tests;
