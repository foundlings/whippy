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
