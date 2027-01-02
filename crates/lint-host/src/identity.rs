//! Optional baseline comparison. No storage format or automatic suppression.
use crate::{Baseline, Rule};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

#[cfg(test)]
mod tests;

const VERSION: u32 = 1;

/// The caller supplies a stable logical owner and the exact construct, without
/// checkout paths, line numbers or unrelated leading trivia.
pub enum Subject<'a> {
    Source(&'a str),
    Whole(&'a str),
    Virtual(&'a str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub version: u32,
    pub digest: [u8; 32],
}

impl Key {
    fn new(rule: &str, owner: &str, subject: Subject<'_>, occurrence: u32) -> Self {
        let (kind, body) = match subject {
            Subject::Source(text) => ("source", text),
            Subject::Whole(text) => ("whole", text),
            Subject::Virtual(text) => ("virtual", text),
        };
        let mut hash = Sha256::new();
        hash.update(b"whippy.native.diagnostic");
        hash.update(VERSION.to_le_bytes());
        for field in [rule, owner, kind, body] {
            hash.update((field.len() as u128).to_le_bytes());
            hash.update(field.as_bytes());
        }
        hash.update(occurrence.to_le_bytes());
        Self {
            version: VERSION,
            digest: hash.finalize().into(),
        }
    }
}

impl Rule {
    /// Use the ordinal among identical constructs in this owner, in source order.
    pub fn baseline_key(&self, owner: &str, subject: Subject<'_>, occurrence: u32) -> Key {
        Key::new(&self.id, owner, subject, occurrence)
    }

    pub fn baseline_decision(&self, index: &Index, key: Key) -> Decision {
        index.compare(self.baseline, key)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Suppress,
    Protected,
    Ambiguous,
    Incompatible,
    New,
}

#[derive(Clone, Copy)]
enum Count {
    One,
    Many,
}

pub struct Index {
    saved: HashMap<Key, Count>,
    current: HashMap<Key, Count>,
    incompatible: bool,
}

impl Index {
    /// Construct one index per comparison. Reject incompatible batches as a unit.
    pub fn new(
        saved: impl IntoIterator<Item = Key>,
        current: impl IntoIterator<Item = Key>,
    ) -> Self {
        fn counts(keys: impl IntoIterator<Item = Key>) -> HashMap<Key, Count> {
            let mut counts = HashMap::new();
            for key in keys {
                counts
                    .entry(key)
                    .and_modify(|count| *count = Count::Many)
                    .or_insert(Count::One);
            }
            counts
        }
        let saved = counts(saved);
        let current = counts(current);
        let incompatible = saved
            .keys()
            .chain(current.keys())
            .any(|key| key.version != VERSION);
        Self {
            saved,
            current,
            incompatible,
        }
    }

    fn compare(&self, policy: Baseline, key: Key) -> Decision {
        if policy == Baseline::Protected {
            return Decision::Protected;
        }
        if self.incompatible || key.version != VERSION {
            return Decision::Incompatible;
        }
        match (self.saved.get(&key), self.current.get(&key)) {
            (Some(Count::One), Some(Count::One)) => Decision::Suppress,
            (None, Some(Count::One)) => Decision::New,
            _ => Decision::Ambiguous,
        }
    }
}
