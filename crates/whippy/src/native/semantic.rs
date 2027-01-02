//! Only the requested answers cross the plugin boundary.
use super::{Error, Native, syntax};
use crate::source_policy::{Active, Checked};
use whippy_evidence::{Answer, Ask, Facts, Type, Want};

#[derive(Default)]
pub(crate) struct Plans(std::collections::BTreeMap<usize, Vec<Ask>>);

impl Plans {
    pub(super) fn contains(&self, index: usize) -> bool {
        self.0.contains_key(&index)
    }

    pub(crate) fn requests(&self) -> impl Iterator<Item = Ask> + '_ {
        self.0.values().flatten().copied()
    }

    pub(super) fn encode(&self, index: usize, facts: Option<&Facts>) -> Result<String, Error> {
        #[derive(serde::Serialize)]
        struct Row<'a> {
            ask: Ask,
            answer: &'a Answer,
        }
        let mut rows = Vec::new();
        for &ask in self.0.get(&index).ok_or(Error::MissingEvidence)? {
            let answer = facts
                .and_then(|f| f.answer(ask.span, ask.want))
                .ok_or(Error::MissingEvidence)?;
            match (ask.want, answer) {
                (Want::Type, Answer::Type(Type::Unknown)) => return Err(Error::MissingEvidence),
                (Want::Type, Answer::Type(_)) | (Want::Definition, Answer::Definition(_)) => {
                    rows.push(Row { ask, answer })
                },
                _ => return Err(Error::MissingEvidence),
            }
        }
        serde_json::to_string(&rows).map_err(Error::Encoding)
    }
}

impl Native {
    pub(crate) fn prepare_semantics(&self, item: &mut Active<'_>) -> Result<(), Error> {
        if !matches!(item.checked, Checked::Whole)
            || item.source.activation != whippy_modules::Activation::Active
        {
            return Ok(());
        }
        for (index, (rule, _)) in self.rules.iter().enumerate() {
            if rule.needs_semantics() {
                let snapshot = item.source.facts.snapshot.as_ref().ok_or(Error::Snapshot)?;
                let requests = syntax::plan(&snapshot.tree, |access| rule.plan(access))?;
                item.plans.0.insert(index, requests);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use whippy_evidence::Span;

    fn key(content: &[u8]) -> SyntaxKey {
        SyntaxKey {
            content: blake3::hash(content),
            edition: ra_ap_syntax::Edition::Edition2024,
        }
    }

    #[test]
    fn plans_separate_rules_and_editions_and_recompute_after_eviction() -> Result<(), Error> {
        let mut cache = PlanCache::default();
        let source = key(b"fn f() {}");
        let previous = SyntaxKey {
            edition: ra_ap_syntax::Edition::Edition2021,
            ..source
        };
        let query = Ask {
            span: Span { start: 3, end: 4 },
            want: Want::Type,
        };
        let request = || Ok(vec![query]);
        let first = cache.get_or_plan(0, source, request)?;
        let hit = cache.get_or_plan(0, source, || Err(Error::Snapshot))?;
        assert!(Rc::ptr_eq(&first, &hit));
        for (index, input) in [(1, source), (0, previous)] {
            let different = cache.get_or_plan(index, input, || Ok(Vec::new()))?;
            assert!(different.is_empty());
        }
        let mut bounded = PlanCache::default();
        for n in 0..=MAX_PLANS {
            bounded.get_or_plan(n, source, request)?;
        }
        assert!(bounded.entries.len() <= MAX_PLANS);
        assert_eq!(&*bounded.get_or_plan(0, source, request)?, &[query]);
        assert_eq!(bounded.callbacks, MAX_PLANS + 2);
        Ok(())
    }

    #[test]
    fn rejected_requests_never_populate_the_plan_cache() {
        let mut cache = PlanCache::default();
        for _ in 0..2 {
            assert!(matches!(
                cache.get_or_plan(0, key(b"bad"), || Err(Error::MissingEvidence)),
                Err(Error::MissingEvidence)
            ));
        }
        assert_eq!(cache.callbacks, 2);
        assert!(cache.entries.is_empty());
    }
}
