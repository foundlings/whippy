//! Match disk records to the current request. A submission index is only
//! transport ordering, never part of a semantic question's identity.
use blake3::Hash;
use rustc_hash::FxHashMap;
use std::collections::VecDeque;
use whippy_evidence::{Query, Response};
use crate::{
    inputs::Inputs,
    reuse::{Batch, WriteOutcome},
    view::View,
};

pub struct Plan {
    store: Batch,
    slots: Vec<(usize, Hash)>,
}

pub enum Lookup {
    Disabled,
    Miss,
    ReadError,
    Partial(Vec<(usize, Response)>),
    Hit(Vec<(usize, Response)>),
}

impl Plan {
    pub fn new<'a>(
        store: Batch,
        view: View<'_>,
        inputs: &Inputs,
        group: impl Iterator<Item = (usize, &'a Query)>,
    ) -> anyhow::Result<Self> {
        let mut slots = Vec::new();
        for (index, query) in group {
            // Preserve the unit, mode, paths, byte positions, digest, targets and
            // order of the questions. Source-relative offsets cannot be relocated.
            let mut hash = blake3::Hasher::new_keyed(inputs.key(view, query).as_bytes());
            serde_json::to_writer(&mut hash, query)?;
            slots.push((index, hash.finalize()));
        }
        Ok(Self { store, slots })
    }

    pub fn read(&self) -> anyhow::Result<Lookup> {
        let Some(records) = self.store.read(self.slots.iter().map(|(_, key)| *key))? else {
            return Ok(Lookup::Miss);
        };
        let mut counts = FxHashMap::<Hash, usize>::default();
        for (_, key) in &self.slots {
            let count = counts.entry(*key).or_default();
            *count = count.saturating_add(1);
        }
        let mut by_key = FxHashMap::<Hash, VecDeque<Response>>::default();
        for (key, answer) in records {
            by_key.entry(key).or_default().push_back(answer);
        }
        // A partial key group carries no occurrence index, so its replies
        // cannot be assigned safely. Disjoint complete groups still hit.
        by_key.retain(|key, answers| counts.get(key) == Some(&answers.len()));
        let replies = self
            .slots
            .iter()
            .filter_map(|(index, key)| Some((*index, by_key.get_mut(key)?.pop_front()?)))
            .collect::<Vec<_>>();
        Ok(if replies.is_empty() {
            Lookup::Miss
        } else if replies.len() == self.slots.len() {
            Lookup::Hit(replies)
        } else {
            Lookup::Partial(replies)
        })
    }

    /// Retain successful replies even when a thread could not finish its work.
    pub fn write(&self, replies: &[Option<Response>]) -> anyhow::Result<WriteOutcome> {
        let records = self
            .slots
            .iter()
            .filter_map(|(index, key)| Some((*key, replies.get(*index)?.as_ref()?)))
            .collect::<Vec<_>>();
        if records.is_empty() {
            return Ok(WriteOutcome::Incomplete);
        }
        let outcome = self.store.write(&records)?;
        if outcome == WriteOutcome::Written && records.len() < self.slots.len() {
            Ok(WriteOutcome::Partial)
        } else {
            Ok(outcome)
        }
    }
}

impl Lookup {
    pub fn restore(self, replies: &mut [Option<Response>]) {
        match self {
            Self::Hit(answers) | Self::Partial(answers) => {
                for (index, response) in answers {
                    if let Some(slot) = replies.get_mut(index) {
                        *slot = Some(response);
                    }
                }
            },
            Self::Disabled | Self::Miss | Self::ReadError => {},
        }
    }
}

#[cfg(test)]
#[path = "tests/reply_cache.rs"]
mod tests;
