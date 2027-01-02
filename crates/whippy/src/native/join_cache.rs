use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

const DEFAULT_MAX_ENTRIES: usize = 32_768;
const DEFAULT_MAX_BYTES: usize = 32 * 1024 * 1024;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Key {
    rule: usize,
    version: u32,
    path: Rc<str>,
    source: blake3::Hash,
}

impl Key {
    fn new(rule: usize, version: u32, path: &str, source: blake3::Hash) -> Self {
        Self {
            rule,
            version,
            path: Rc::from(path),
            source,
        }
    }
}

struct Entry {
    facts: Rc<[u8]>,
    digest: blake3::Hash,
    size: usize,
}

pub(super) struct JoinCache {
    entries: HashMap<Key, Entry>,
    order: VecDeque<Key>,
    bytes: usize,
    max_entries: usize,
    max_bytes: usize,
}

impl Default for JoinCache {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_ENTRIES, DEFAULT_MAX_BYTES)
    }
}

impl JoinCache {
    pub(super) fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            entries: HashMap::new(),
            order: VecDeque::new(),
            bytes: 0,
            max_entries,
            max_bytes,
        }
    }

    pub(super) fn get(
        &self,
        rule: usize,
        version: u32,
        path: &str,
        source: blake3::Hash,
    ) -> Option<Rc<[u8]>> {
        let key = Key::new(rule, version, path, source);
        let entry = self.entries.get(&key)?;
        (blake3::hash(entry.facts.as_ref()) == entry.digest).then(|| Rc::clone(&entry.facts))
    }

    pub(super) fn insert(
        &mut self,
        rule: usize,
        version: u32,
        path: &str,
        source: blake3::Hash,
        facts: Rc<[u8]>,
    ) {
        // Charge both the lookup and eviction keys, their shared path once,
        // the cache record and its separately allocated fact payload.
        const RECORD: usize = 2 * size_of::<Key>() + size_of::<Entry>();
        let Some(size) = path
            .len()
            .checked_add(facts.len())
            .and_then(|n| n.checked_add(RECORD))
        else {
            return;
        };
        let key = Key::new(rule, version, path, source);
        if size > self.max_bytes || self.max_entries == 0 {
            self.remove(&key);
            return;
        }

        let digest = blake3::hash(facts.as_ref());
        if let Some(previous) = self.entries.remove(&key) {
            self.bytes = self.bytes.saturating_sub(previous.size);
            self.order.retain(|queued| queued != &key);
        }

        while self.entries.len() >= self.max_entries
            || self
                .bytes
                .checked_add(size)
                .is_none_or(|total| total > self.max_bytes)
        {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if let Some(removed) = self.entries.remove(&oldest) {
                self.bytes = self.bytes.saturating_sub(removed.size);
            }
        }

        self.bytes = self.bytes.saturating_add(size);
        self.order.push_back(key.clone());
        self.entries.insert(
            key,
            Entry {
                facts,
                digest,
                size,
            },
        );
    }

    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(super) fn bytes(&self) -> usize {
        self.bytes
    }

    fn remove(&mut self, key: &Key) {
        if let Some(removed) = self.entries.remove(key) {
            self.bytes = self.bytes.saturating_sub(removed.size);
            self.order.retain(|queued| queued != key);
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use super::JoinCache;
    use std::rc::Rc;

    fn source(byte: u8) -> blake3::Hash {
        blake3::hash(&[byte])
    }

    fn facts(bytes: &[u8]) -> Rc<[u8]> {
        Rc::from(bytes)
    }

    #[test]
    fn returns_facts_only_for_the_complete_identity() {
        let mut cache = JoinCache::new(8, 64 * 1024);
        let original = facts(b"definition");
        cache.insert(2, 7, "src/a.rs", source(1), Rc::clone(&original));

        assert_eq!(
            cache.get(2, 7, "src/a.rs", source(1)).as_deref(),
            Some(&b"definition"[..])
        );
        assert!(cache.get(3, 7, "src/a.rs", source(1)).is_none());
        assert!(cache.get(2, 8, "src/a.rs", source(1)).is_none());
        assert!(cache.get(2, 7, "src/b.rs", source(1)).is_none());
        assert!(cache.get(2, 7, "src/a.rs", source(2)).is_none());
    }

    #[test]
    fn renamed_path_is_a_new_identity() {
        let mut cache = JoinCache::new(8, 64 * 1024);
        cache.insert(0, 1, "old.rs", source(1), facts(b"facts"));

        assert!(cache.get(0, 1, "new.rs", source(1)).is_none());
        assert_eq!(
            cache.get(0, 1, "old.rs", source(1)).as_deref(),
            Some(&b"facts"[..])
        );
    }

    #[test]
    fn rejects_corrupted_facts_on_read() {
        let mut cache = JoinCache::new(8, 64 * 1024);
        cache.insert(0, 1, "src/a.rs", source(1), facts(b"valid"));
        let key = super::Key::new(0, 1, "src/a.rs", source(1));
        let entry = cache.entries.get_mut(&key).unwrap();
        entry.digest = blake3::hash(b"different");

        assert!(cache.get(0, 1, "src/a.rs", source(1)).is_none());
    }

    #[test]
    fn evicts_oldest_and_obeys_both_caps_after_each_insert() {
        let mut cache = JoinCache::new(8, 64 * 1024);
        for index in 0..12_u8 {
            let path = format!("src/{index}.rs");
            cache.insert(0, 1, &path, source(index), facts(&[index; 8 * 1024]));
            assert!(cache.len() <= 8);
            assert!(cache.bytes() <= 64 * 1024);
        }

        assert!(cache.get(0, 1, "src/0.rs", source(0)).is_none());
        assert!(cache.get(0, 1, "src/11.rs", source(11)).is_some());
    }

    #[test]
    fn replacement_updates_accounting_without_duplicate_queue_entries() {
        let mut cache = JoinCache::new(2, 64 * 1024);
        cache.insert(0, 1, "src/a.rs", source(1), facts(b"old"));
        cache.insert(0, 1, "src/b.rs", source(2), facts(b"b"));
        cache.insert(0, 1, "src/a.rs", source(1), facts(b"replacement"));
        assert_eq!(
            cache.get(0, 1, "src/a.rs", source(1)).as_deref(),
            Some(&b"replacement"[..])
        );
        assert_eq!(cache.len(), 2);
        assert!(cache.bytes() <= 64 * 1024);
        cache.insert(0, 1, "src/c.rs", source(3), facts(b"c"));
        assert!(cache.get(0, 1, "src/a.rs", source(1)).is_some());
        assert!(cache.get(0, 1, "src/b.rs", source(2)).is_none());
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn zero_and_oversized_limits_retain_nothing() {
        let mut no_entries = JoinCache::new(0, 64 * 1024);
        no_entries.insert(0, 1, "a", source(0), facts(b"x"));
        assert_eq!(no_entries.len(), 0);
        assert_eq!(no_entries.bytes(), 0);

        let mut no_bytes = JoinCache::new(8, 0);
        no_bytes.insert(0, 1, "a", source(0), facts(b""));
        assert_eq!(no_bytes.len(), 0);
        assert_eq!(no_bytes.bytes(), 0);

        let mut cache = JoinCache::new(8, 4);
        cache.insert(0, 1, "a", source(0), facts(b"x"));
        assert_eq!(cache.len(), 0);
        assert_eq!(cache.bytes(), 0);
    }
}
