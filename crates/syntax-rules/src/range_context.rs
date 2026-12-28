use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, Ask, Facts, IndexedCollection, Indexing, Span, Want};

#[derive(Clone, Copy)]
pub(crate) enum Context {
    For,
    RangeMethod,
    Index(TextRange),
    Other,
}

impl Context {
    pub(crate) fn of(node: &SyntaxNode) -> Self {
        let mut inner = node.clone();
        while let Some(outer) = inner.parent() {
            if ast::ParenExpr::can_cast(outer.kind()) {
                inner = outer;
                continue;
            }
            if let Some(index) = ast::IndexExpr::cast(outer.clone())
                && index.index().is_some_and(|expr| expr.syntax() == &inner)
            {
                return Self::Index(outer.text_range());
            }
            if let Some(iteration) = ast::ForExpr::cast(outer.clone())
                && iteration
                    .iterable()
                    .is_some_and(|expr| expr.syntax() == &inner)
            {
                return Self::For;
            }
            if let Some(call) = ast::MethodCallExpr::cast(outer)
                && call.receiver().is_some_and(|expr| expr.syntax() == &inner)
                && call.arg_list().is_some()
                && call.name_ref().is_some_and(|name| {
                    matches!(
                        name.text(),
                        "all"
                            | "any"
                            | "by_ref"
                            | "collect"
                            | "count"
                            | "end_bound"
                            | "enumerate"
                            | "filter"
                            | "filter_map"
                            | "find"
                            | "find_map"
                            | "flat_map"
                            | "fold"
                            | "for_each"
                            | "fuse"
                            | "into_iter"
                            | "last"
                            | "map"
                            | "max"
                            | "min"
                            | "next"
                            | "nth"
                            | "peekable"
                            | "position"
                            | "product"
                            | "reduce"
                            | "rev"
                            | "skip"
                            | "start_bound"
                            | "step_by"
                            | "sum"
                            | "take"
                            | "zip"
                    )
                })
            {
                return Self::RangeMethod;
            }
            break;
        }
        Self::Other
    }

    pub(crate) fn index_question(self) -> Option<Ask> {
        match self {
            Self::Index(range) => Some(ask(range, Want::Indexing)),
            Self::For | Self::RangeMethod | Self::Other => None,
        }
    }

    pub(crate) fn is_builtin_index(self, facts: &Facts) -> bool {
        self.index_question().is_some_and(|question| {
            matches!(
                facts.answer(question.span, question.want),
                Some(Answer::Indexing(Some(Indexing {
                    collection: IndexedCollection::Array { .. }
                        | IndexedCollection::SliceOrVec
                        | IndexedCollection::StringLike,
                    ..
                })))
            )
        })
    }
}

pub(crate) fn ask(range: TextRange, want: Want) -> Ask {
    Ask {
        span: Span {
            start: range.start().into(),
            end: range.end().into(),
        },
        want,
    }
}
