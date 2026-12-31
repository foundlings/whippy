//! Shared source ranges and semantic requests for written map calls.
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, IteratorMap, Want};
use whippy_levels::Lint;

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    pub lint: &'static Lint<'static>,
    expression: TextRange,
    kind: IteratorMap,
    message: &'static str,
}

impl Site {
    pub(crate) fn new(
        expression: TextRange,
        range: TextRange,
        kind: IteratorMap,
        lint: &'static Lint<'static>,
        message: &'static str,
    ) -> Self {
        Self {
            range,
            lint,
            expression,
            kind,
            message,
        }
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.expression, Want::IteratorMap(self.kind))
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only a proven shape or verified range produces a candidate"
        )]
        let range = match facts.answer(question.span, question.want)? {
            Answer::Holds(true) => self.range,
            Answer::Spans(spans) => {
                let [span] = spans.as_slice() else {
                    return None;
                };
                TextRange::new(span.start.into(), span.end.into())
            },
            _ => return None,
        };
        Some(Candidate {
            range,
            lint: self.lint,
            message: self.message,
        })
    }
}

pub(crate) struct Method<'a> {
    call: &'a ast::MethodCallExpr,
    range: TextRange,
}

impl<'a> Method<'a> {
    pub(crate) fn named(call: &'a ast::MethodCallExpr, name: &str) -> Option<Self> {
        Self::one_of(call, &[name])
    }

    pub(crate) fn one_of(call: &'a ast::MethodCallExpr, names: &[&str]) -> Option<Self> {
        let name = call.name_ref()?;
        names
            .iter()
            .any(|wanted| name.text() == *wanted)
            .then_some(Self {
                call,
                range: TextRange::new(
                    name.syntax().text_range().start(),
                    call.syntax().text_range().end(),
                ),
            })
    }

    pub(crate) fn expression(&self) -> TextRange {
        self.call.syntax().text_range()
    }

    pub(crate) fn range(&self) -> TextRange {
        self.range
    }

    pub(crate) fn argument(&self) -> Option<ast::Expr> {
        let mut args = self.call.arg_list()?.args();
        let argument = args.next()?;
        args.next().is_none().then_some(argument)
    }

    pub(crate) fn mapped_receiver(&self) -> Option<ast::MethodCallExpr> {
        let ast::Expr::MethodCallExpr(map) = bare(self.call.receiver()?)? else {
            return None;
        };
        Method::named(&map, "map")?.argument()?;
        Some(map)
    }
}

/// Reject unrelated chains before requesting any callback or iterator resolution.
pub(crate) fn predicate_map(
    call: &ast::MethodCallExpr,
    selector: &str,
    lint: &'static Lint<'static>,
    message: &'static str,
) -> Option<Site> {
    let method = Method::named(call, "map")?;
    let ast::Expr::MethodCallExpr(search) = bare(call.receiver()?)? else {
        return None;
    };
    let selected = Method::named(&search, selector)?;
    let ast::Expr::MethodCallExpr(test) = tail(closure(selected.argument()?)?.body()?)? else {
        return None;
    };
    let ast::Expr::MethodCallExpr(get) = tail(closure(method.argument()?)?.body()?)? else {
        return None;
    };
    if !matches!(test.name_ref()?.text(), "is_some" | "is_ok")
        || !matches!(get.name_ref()?.text(), "unwrap" | "expect" | "unwrap_or")
    {
        return None;
    }
    // Direct unwrap chains belong to option_filter_map or result_filter_map.
    if selector == "filter"
        && get.name_ref()?.text() == "unwrap"
        && matches!(bare(test.receiver()?)?, ast::Expr::PathExpr(_))
        && matches!(bare(get.receiver()?)?, ast::Expr::PathExpr(_))
    {
        return None;
    }
    if let (ast::Expr::CallExpr(a), ast::Expr::CallExpr(b)) = (test.receiver()?, get.receiver()?)
        && a.expr()?.syntax().text() != b.expr()?.syntax().text()
    {
        return None;
    }
    Some(Site::new(
        method.expression(),
        TextRange::new(selected.range().start(), call.syntax().text_range().end()),
        IteratorMap::PredicateMap,
        lint,
        message,
    ))
}

pub(crate) fn bare(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    Some(expr)
}

pub(crate) fn closure(expr: ast::Expr) -> Option<ast::ClosureExpr> {
    let ast::Expr::ClosureExpr(closure) = bare(expr)? else {
        return None;
    };
    (closure.async_token().is_none() && closure.gen_token().is_none()).then_some(closure)
}

pub(crate) fn identity_input(expr: ast::Expr) -> Option<()> {
    identity_input_for_shapes(expr, false)
}

pub(crate) fn identity_input_with_struct_reconstruction(expr: ast::Expr) -> Option<()> {
    identity_input_for_shapes(expr, true)
}

fn identity_input_for_shapes(expr: ast::Expr, structs: bool) -> Option<()> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only direct callbacks can establish identity"
    )]
    match bare(expr)? {
        ast::Expr::PathExpr(_) => Some(()),
        written @ ast::Expr::ClosureExpr(_) => {
            let body = tail(closure(written)?.body()?)?;
            let accepted = match body {
                ast::Expr::PathExpr(_)
                | ast::Expr::BlockExpr(_)
                | ast::Expr::ReturnExpr(_)
                | ast::Expr::TupleExpr(_)
                | ast::Expr::ArrayExpr(_) => true,
                ast::Expr::RecordExpr(_) | ast::Expr::CallExpr(_) => structs,
                _ => false,
            };
            accepted.then_some(())
        },
        _ => None,
    }
}

pub(crate) fn tail(mut expr: ast::Expr) -> Option<ast::Expr> {
    loop {
        expr = bare(expr)?;
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only plain blocks are peeled"
        )]
        match expr {
            ast::Expr::BlockExpr(block)
                if block.modifier().is_none() && block.statements().next().is_none() =>
            {
                expr = block.tail_expr()?
            },
            _ => return Some(expr),
        }
    }
}

#[cfg(test)]
pub(crate) fn method_control(
    lower: impl Fn(&ast::MethodCallExpr) -> Option<Site>,
    snippet: &str,
    primary: Option<&str>,
) {
    use ra_ap_syntax::{Edition, SourceFile};
    use whippy_evidence::{Answer, Fact, Facts, Provenance};

    let wrapped = format!("fn main() {{ {snippet} }}");
    let tree = SourceFile::parse(&wrapped, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| ast::MethodCallExpr::cast(node).and_then(|call| lower(&call)))
        .collect();
    if let Some(primary) = primary {
        assert_eq!(sites.len(), 1);
        for site in sites {
            assert_eq!(Some(usize::from(site.range.start())), wrapped.find(primary));
            assert!(site.check(&Facts::default()).is_none());
            let facts = std::iter::once(Fact {
                ask: site.question(),
                provenance: Provenance::Source,
                answer: Answer::Holds(true),
            })
            .collect();
            assert!(site.check(&facts).is_some());
        }
    } else {
        assert!(sites.is_empty());
    }
}
