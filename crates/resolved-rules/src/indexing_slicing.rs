use crate::{ask, code_range, evaluation::Evaluation};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, RangeItem},
};
use whippy_candidate::Candidate;
use whippy_evidence::{
    Answer, Ask, Constant, Facts, IndexArgument, IndexedCollection, Indexing, RangeEnd, Want,
};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::indexing_slicing",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub struct Access {
    pub range: TextRange,
    expression: TextRange,
    evaluation: Evaluation,
    pub(super) range_start: Option<TextRange>,
    pub(super) range_end: Option<TextRange>,
    map_string_key: bool,
}

impl Access {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let index = ast::IndexExpr::cast(node.clone())?;
        let (range_start, range_end) = if let ast::Expr::RangeExpr(range) = index.index()? {
            (
                range.start().map(|start| start.syntax().text_range()),
                range.end().map(|end| end.syntax().text_range()),
            )
        } else {
            (None, None)
        };
        let map_string_key = matches!(index.base(), Some(ast::Expr::PathExpr(_)))
            && index.index().is_some_and(|key| {
                let text = key.syntax().text().to_string();
                text.starts_with('"') || text.starts_with("r\"") || text.starts_with("r#")
            });
        Some(Self {
            range: code_range(node),
            expression: node.text_range(),
            evaluation: Evaluation::of(node),
            range_start,
            range_end,
            map_string_key,
        })
    }

    #[must_use]
    pub fn in_constant_context(&self) -> bool {
        self.evaluation == Evaluation::Constant
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        ask(self.expression, Want::Indexing)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let asked = self.ask();
        let Answer::Indexing(Some(Indexing {
            collection,
            argument,
        })) = facts.answer(asked.span, asked.want)?
        else {
            return None;
        };
        let message = match (collection, argument) {
            (IndexedCollection::HashMapStringUsizeParameter, IndexArgument::Element(_))
                if self.map_string_key => "indexing may panic",
            (IndexedCollection::HashMapStringUsizeParameter, _) => return None,
            (
                IndexedCollection::SliceOrVec | IndexedCollection::LocalWithGet,
                IndexArgument::Element(_),
            )
            | (IndexedCollection::Array { .. }, IndexArgument::Element(Constant::Runtime)) => {
                "indexing may panic"
            },
            (
                _,
                IndexArgument::Range {
                    start: None,
                    end: RangeEnd::Unbounded,
                },
            )
            | (IndexedCollection::StringLike, _)
            | (IndexedCollection::Array { .. }, IndexArgument::Element(_)) => return None,
            (
                IndexedCollection::SliceOrVec | IndexedCollection::LocalWithGet,
                IndexArgument::Range { .. },
            ) => "slicing may panic",
            (IndexedCollection::Array { length }, IndexArgument::Range { start, end }) => {
                if !runtime_range(*length, *start, end) {
                    return None;
                }
                "slicing may panic"
            },
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

fn runtime_range(length: Option<usize>, start: Option<Constant>, end: &RangeEnd) -> bool {
    let (end, inclusive) = match end {
        RangeEnd::Unbounded => (None, false),
        RangeEnd::Exclusive(bound) => (Some(*bound), false),
        RangeEnd::Inclusive(bound) => (Some(*bound), true),
    };
    // Array ranges with a provably bad endpoint belong to out_of_bounds_indexing.
    (start == Some(Constant::Runtime) || end == Some(Constant::Runtime))
        && bound_allows_runtime(length, start, false)
        && bound_allows_runtime(length, end, inclusive)
}

fn bound_allows_runtime(length: Option<usize>, bound: Option<Constant>, inclusive: bool) -> bool {
    match bound {
        None | Some(Constant::Runtime) => true,
        Some(Constant::Integer(bound)) => usize::try_from(bound)
            .ok()
            .zip(length)
            .is_some_and(|(bound, length)| bound < length || (!inclusive && bound == length)),
        Some(Constant::Unknown) => false,
    }
}

#[cfg(test)]
#[path = "tests/indexing_slicing.rs"]
mod tests;
