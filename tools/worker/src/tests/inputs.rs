use super::{BTreeMap, BTreeSet, Root, close};

#[test]
fn dependency_closure_does_not_lose_shared_inputs_or_use_transient_ids() {
    let identities = |offset: u32, text: &[u8]| {
        let [leaf, left, right, shared, other] = [1, 2, 3, 4, 5].map(|id| Root(id + offset));
        let files = BTreeMap::from([
            (leaf, blake3::hash(text)),
            (left, blake3::hash(b"left")),
            (right, blake3::hash(b"right")),
            (shared, blake3::hash(b"shared")),
            (other, blake3::hash(b"other")),
        ]);
        let edges = BTreeMap::from([
            (leaf, BTreeSet::new()),
            (left, BTreeSet::from([leaf])),
            (right, BTreeSet::from([leaf])),
            (shared, BTreeSet::from([left, right])),
            (other, BTreeSet::new()),
        ]);
        close(&files, &edges).into_values().collect::<Vec<_>>()
    };
    let same = identities(0, b"a");
    assert_eq!(same.len(), 5);
    assert_eq!(same, identities(17, b"a"));
    assert_eq!(
        same.iter()
            .zip(identities(0, b"b"))
            .map(|(old, new)| *old == new)
            .collect::<Vec<_>>(),
        [false, false, false, false, true]
    );
}

#[test]
fn ambiguous_cycles_and_unowned_dependencies_fall_back_transitively() {
    let [a, b, c, d, e, missing] = [0, 1, 2, 3, 4, 5].map(Root);
    let files = [a, b, c, d, e]
        .map(|id| (id, blake3::hash(b"source")))
        .into();
    let edges = BTreeMap::from([
        (a, BTreeSet::from([b])),
        (b, BTreeSet::from([a])),
        (c, BTreeSet::from([a, e])),
        (d, BTreeSet::from([missing])),
        (e, BTreeSet::new()),
    ]);
    assert_eq!(close(&files, &edges).into_keys().collect::<Vec<_>>(), [e]);
}
