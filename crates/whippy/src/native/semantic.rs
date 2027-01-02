//! Only the requested answers cross the plugin boundary.
use super::{Error, Native, syntax};
use crate::source_policy::{Active, Checked};
use std::{collections::HashMap, rc::Rc};
use whippy_source::SyntaxKey;
use whippy_evidence::{Answer, Ask, Facts, Type, Want};

// A plan sees only syntax and its rule index. The process pins the library
// and its options. Never retain syntax handles or worker answers here.
const MAX_PLANS: usize = 8192;
const MAX_PLAN_BYTES: usize = 8 * 1024 * 1024;

#[derive(Default)]
pub(super) struct PlanCache {
    entries: HashMap<(usize, SyntaxKey), Rc<[Ask]>>,
    bytes: usize,
    pub(super) callbacks: usize,
}

impl PlanCache {
    fn get_or_plan(
        &mut self,
        index: usize,
        key: SyntaxKey,
        build: impl FnOnce() -> Result<Vec<Ask>, Error>,
    ) -> Result<Rc<[Ask]>, Error> {
        if let Some(asks) = self.entries.get(&(index, key)) {
            return Ok(Rc::clone(asks));
        }
        self.callbacks = self.callbacks.saturating_add(1);
        let asks: Rc<[Ask]> = build()?.into();
        let size = std::mem::size_of_val(asks.as_ref());
        if size <= MAX_PLAN_BYTES {
            if self.entries.len() >= MAX_PLANS || self.bytes.saturating_add(size) > MAX_PLAN_BYTES {
                self.entries.clear();
                self.bytes = 0;
            }
            self.entries.insert((index, key), Rc::clone(&asks));
            self.bytes += size;
        }
        Ok(asks)
    }
}

#[derive(Default)]
pub(crate) struct Plans(std::collections::BTreeMap<usize, Rc<[Ask]>>);

impl Plans {
    pub(super) fn contains(&self, index: usize) -> bool {
        self.0.contains_key(&index)
    }

    pub(crate) fn requests(&self) -> impl Iterator<Item = Ask> + '_ {
        self.0.values().flat_map(|asks| asks.iter().copied())
    }

    pub(super) fn encode(&self, index: usize, facts: Option<&Facts>) -> Result<String, Error> {
        #[derive(serde::Serialize)]
        struct Row<'a> {
            ask: Ask,
            answer: &'a Answer,
        }
        let mut rows = Vec::new();
        for &ask in self.0.get(&index).ok_or(Error::MissingEvidence)?.iter() {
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
    pub(crate) fn prepare_semantics(&mut self, item: &mut Active<'_>) -> Result<(), Error> {
        if !matches!(item.checked, Checked::Whole)
            || item.source.activation != whippy_modules::Activation::Active
        {
            return Ok(());
        }
        for (index, (rule, _)) in self.rules.iter().enumerate() {
            if rule.needs_semantics() {
                let snapshot = item.source.facts.snapshot.as_ref().ok_or(Error::Snapshot)?;
                let requests = self.plans.get_or_plan(index, item.source.key, || {
                    syntax::plan(&snapshot.tree, |access| rule.plan(access)).map_err(Error::Library)
                })?;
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
