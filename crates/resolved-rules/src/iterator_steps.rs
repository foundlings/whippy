use crate::{ask, code_range};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, IteratorCheck, Want};
use whippy_levels::Lint;

/// A written iterator diagnostic and the single proof required to emit it.
pub struct Site {
    asked: TextRange,
    pub range: TextRange,
    pub lint: &'static Lint<'static>,
    proof: IteratorCheck,
    message: &'static str,
}

impl Site {
    pub(crate) fn new(
        node: &SyntaxNode,
        range: TextRange,
        lint: &'static Lint<'static>,
        proof: IteratorCheck,
        message: &'static str,
    ) -> Self {
        Self {
            asked: node.text_range(),
            range,
            lint,
            proof,
            message,
        }
    }

    pub(crate) fn on_call(
        call: &ast::MethodCallExpr,
        lint: &'static Lint<'static>,
        proof: IteratorCheck,
        message: &'static str,
    ) -> Self {
        Self::new(
            call.syntax(),
            code_range(call.syntax()),
            lint,
            proof,
            message,
        )
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.asked, Want::IteratorCheck(self.proof))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        facts
            .holds(question.span, question.want)
            .then_some(Candidate {
                lint: self.lint,
                range: self.range,
                message: self.message,
            })
    }
}

pub(crate) fn argument(call: &ast::MethodCallExpr, method: &str) -> Option<ast::Expr> {
    if call.name_ref()?.text() != method {
        return None;
    }
    let mut arguments = call.arg_list()?.args();
    let argument = arguments.next()?;
    arguments.next().is_none().then_some(argument)
}

pub(crate) fn no_arguments(call: &ast::MethodCallExpr, method: &str) -> bool {
    call.name_ref().is_some_and(|name| name.text() == method)
        && call
            .arg_list()
            .is_some_and(|args| args.args().next().is_none())
}

pub(crate) fn inner(call: &ast::MethodCallExpr) -> Option<ast::MethodCallExpr> {
    let ast::Expr::MethodCallExpr(inner) = crate::extraction::ungroup(call.receiver()?)? else {
        return None;
    };
    Some(inner)
}

#[cfg(test)]
pub(crate) fn rejected_method(
    lower: impl Fn(&SyntaxNode) -> Option<Site>,
    snippet: &str,
    expression: &str,
) {
    use ra_ap_syntax::{Edition, SourceFile};
    use whippy_evidence::{Answer, Fact, Provenance};
    let tree = SourceFile::parse(snippet, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
    for site in sites {
        assert_eq!(
            Some(usize::from(site.range.start())),
            snippet.rfind(expression)
        );
        let facts = std::iter::once(Fact {
            ask: site.question(),
            provenance: Provenance::Source,
            answer: Answer::Holds(false),
        })
        .collect();
        assert!(site.check(&facts).is_none());
        assert!(site.check(&Facts::default()).is_none());
    }
}

#[cfg(test)]
pub(crate) fn control(
    lower: impl Fn(&SyntaxNode) -> Option<Site>,
    snippet: &str,
    primary: Option<&str>,
) {
    use ra_ap_syntax::{Edition, SourceFile};
    use whippy_evidence::{Answer, Fact, Provenance};
    let tree = SourceFile::parse(snippet, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node))
        .collect();
    if let Some(primary) = primary {
        assert_eq!(sites.len(), 1);
        for site in sites {
            assert_eq!(
                Some(usize::from(site.range.start())),
                snippet.rfind(primary)
            );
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
