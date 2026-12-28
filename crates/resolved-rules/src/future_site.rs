//! A written future or waker site with exactly one semantic obligation.
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, FutureCheck, Want};
use whippy_levels::Lint;

pub struct Site {
    pub range: TextRange,
    pub lint: &'static Lint<'static>,
    pub(crate) queried: TextRange,
    pub(crate) proof: FutureCheck,
    pub(crate) message: &'static str,
}

impl Site {
    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.queried, Want::FutureCheck(self.proof))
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

#[cfg(test)]
pub(crate) fn check_site<N: ra_ap_syntax::AstNode>(
    source: &str,
    lower: fn(&N) -> Option<Site>,
    expected: FutureCheck,
    snippet: &str,
) {
    use ra_ap_syntax::{AstNode, Edition, SourceFile};
    use whippy_evidence::{Answer, Fact, Provenance};

    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(N::cast)
        .filter_map(|node| lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
    for site in sites {
        let question = site.question();
        assert_eq!(question.want, Want::FutureCheck(expected));
        assert_eq!(
            source.get(usize::from(site.range.start())..usize::from(site.range.end())),
            Some(snippet)
        );
        assert!(site.check(&Facts::default()).is_none());
        for holds in [false, true] {
            let facts = std::iter::once(Fact {
                ask: question,
                provenance: Provenance::Source,
                answer: Answer::Holds(holds),
            })
            .collect();
            assert_eq!(site.check(&facts).is_some(), holds);
        }
    }
}
