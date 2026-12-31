use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unit_return_expecting_ord",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

pub struct Site {
    pub range: TextRange,
    method: Method,
    output: TextRange,
}

enum Method {
    SortByKey,
    IsSortedByKey { call: TextRange },
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        let method = match call.name_ref()?.text() {
            "sort_by_key" => Method::SortByKey,
            "is_sorted_by_key" => Method::IsSortedByKey {
                call: call.syntax().text_range(),
            },
            _ => return None,
        };
        if call.arg_list()?.args().count() != 1 {
            return None;
        }
        let callback = call.arg_list()?.args().next()?;
        let ast::Expr::ClosureExpr(closure) = callback else {
            return None;
        };
        let output = closure.body()?.syntax().text_range();
        Some(Self {
            range: closure.syntax().text_range(),
            method,
            output,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let mut asks = Vec::with_capacity(2);
        match &self.method {
            Method::SortByKey => {},
            Method::IsSortedByKey { call } => asks.push(Ask {
                span: Span {
                    start: call.start().into(),
                    end: call.end().into(),
                },
                want: Want::StandardItem(StandardItem::SliceIsSortedByKey),
            }),
        }
        asks.push(Ask {
            span: Span {
                start: self.output.start().into(),
                end: self.output.end().into(),
            },
            want: Want::Unit,
        });
        asks
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let asks = self.asks();
        let output = asks.last()?;
        let standard = match &self.method {
            Method::SortByKey => true,
            Method::IsSortedByKey { .. } => asks
                .first()
                .is_some_and(|method| facts.holds(method.span, method.want)),
        };
        (standard && facts.answer(output.span, output.want) == Some(&Answer::Holds(true)))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: match &self.method {
                    Method::SortByKey => {
                        "this closure returns unit where an ordered key is expected"
                    },
                    Method::IsSortedByKey { .. } => {
                        "this closure returns the unit type which also implements PartialOrd"
                    },
                },
            })
    }
}

#[cfg(test)]
#[path = "tests/unit_return_expecting_ord.rs"]
mod tests;
