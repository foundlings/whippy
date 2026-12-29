use super::{Lookup, Plan};
use whippy_evidence::{Answer, Ask, Fact, Provenance, Response, Span, Want};

fn evidence(holds: bool) -> Response {
    Response::Facts {
        facts: vec![Fact {
            ask: Ask {
                span: Span { start: 4, end: 8 },
                want: Want::IdentityConversion,
            },
            provenance: Provenance::Source,
            answer: Answer::Holds(holds),
        }],
    }
}

fn plan() -> anyhow::Result<(tempfile::TempDir, Plan, blake3::Hash, blake3::Hash)> {
    let folder = tempfile::tempdir()?;
    let store = crate::reuse::test_batch(folder.path());
    let repeated = blake3::hash(b"repeated");
    let independent = blake3::hash(b"independent");
    let slots = vec![(0, repeated), (1, independent), (2, repeated)];
    Ok((folder, Plan { store, slots }, repeated, independent))
}

#[test]
fn repeated_keys_restore_replies_in_saved_order() -> anyhow::Result<()> {
    let (_folder, plan, repeated, independent) = plan()?;
    let first = evidence(true);
    let other = evidence(true);
    let last = evidence(false);
    plan.store
        .write(&[(repeated, &first), (independent, &other), (repeated, &last)])?;
    let Lookup::Hit(actual) = plan.read()? else {
        anyhow::bail!("expected three cache hits");
    };
    assert_eq!(actual, vec![(0, first), (1, other), (2, last)]);
    Ok(())
}

#[test]
fn count_mismatches_only_invalidate_the_repeated_key() -> anyhow::Result<()> {
    let (_folder, plan, repeated, independent) = plan()?;
    let value = evidence(true);
    for count in [1, 3] {
        let mut records = vec![(repeated, &value); count];
        records.push((independent, &value));
        plan.store.write(&records)?;
        let Lookup::Partial(actual) = plan.read()? else {
            anyhow::bail!("expected exactly the independent hit for count {count}");
        };
        assert_eq!(actual.as_slice(), [(1, evidence(true))]);
    }
    Ok(())
}

#[test]
fn identical_repeated_replies_remain_a_full_hit() -> anyhow::Result<()> {
    let (_folder, plan, repeated, independent) = plan()?;
    let value = evidence(false);
    plan.store.write(&[
        (repeated, &value),
        (independent, &value),
        (repeated, &value),
    ])?;
    let Lookup::Hit(actual) = plan.read()? else {
        anyhow::bail!("expected three cache hits for identical evidence");
    };
    assert!(actual.iter().all(|(_, answer)| *answer == value));
    assert!(actual.iter().map(|(index, _)| *index).eq([0, 1, 2]));
    Ok(())
}
