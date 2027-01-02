#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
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

        assert_eq!(cache.get(2, 7, "src/a.rs", source(1)).as_deref(), Some(&b"definition"[..]));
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
        assert_eq!(cache.get(0, 1, "old.rs", source(1)).as_deref(), Some(&b"facts"[..]));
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
        assert_eq!(cache.get(0, 1, "src/a.rs", source(1)).as_deref(), Some(&b"replacement"[..]));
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

