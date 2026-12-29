use super::{Admission, Batch, LIMIT, WriteOutcome, encode, slot};
use std::{fs, io::Write};
use whippy_evidence::{Answer, Ask, Fact, Provenance, Response, Span, Want};

fn rows(answers: &[(blake3::Hash, Response)]) -> Vec<super::Row<'_>> {
    answers.iter().map(|(key, answer)| (*key, answer)).collect()
}

fn answers(path: String) -> [(blake3::Hash, Response); 1] {
    [(
        blake3::hash(b"input"),
        Response::Facts {
            facts: vec![Fact {
                ask: Ask {
                    span: Span { start: 0, end: 1 },
                    want: Want::Listed,
                },
                provenance: Provenance::Source,
                answer: Answer::Listed(Some(path)),
            }],
        },
    )]
}

fn batch(dir: &tempfile::TempDir) -> Batch {
    Batch {
        path: dir.path().join("normal.answers"),
        key: blake3::hash(b"test"),
    }
}

#[test]
fn exact_file_limit_requires_eof() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let entry = batch(&dir);
    let key = answers(String::new()).map(|(key, _)| key);
    let [key] = key;
    let entry = entry.shard(slot(key));
    let empty = serde_json::to_vec(&answers(String::new()))?;
    let length = usize::try_from(LIMIT)? - 32 - empty.len();
    let full = answers("x".repeat(length));
    assert_eq!(entry.write(&rows(&full))?, WriteOutcome::Written);
    assert_eq!(fs::metadata(&entry.path)?.len(), LIMIT);
    assert_eq!(entry.read()?.as_deref(), Some(full.as_slice()));
    let mut file = fs::OpenOptions::new().append(true).open(&entry.path)?;
    file.write_all(b" ")?;
    let oversized = entry.read()?.is_some();
    file.set_len(LIMIT - 1)?;
    assert!(entry.read()?.is_none());
    assert!(!oversized, "accepted a valid prefix with a trailing byte");
    Ok(())
}

#[test]
fn bounded_encoding_stops_before_growing_past_budget() -> anyhow::Result<()> {
    let small = answers("small".to_owned());
    let expected = serde_json::to_vec(&small)?;
    let mut exact = Vec::new();
    assert!(matches!(
        encode(&rows(&small), &mut exact, expected.len())?,
        Admission::Fits
    ));
    assert_eq!(exact, expected);
    let mut short = Vec::new();
    assert!(matches!(
        encode(&rows(&small), &mut short, expected.len() - 1)?,
        Admission::Oversized
    ));
    assert!(short.len() < expected.len() && short.capacity() < expected.len());
    let limit = 64 * 1024;
    let mut bytes = Vec::new();
    let large = answers("x".repeat(1024 * 1024));
    assert!(matches!(
        encode(&rows(&large), &mut bytes, limit)?,
        Admission::Oversized
    ));
    writeln!(
        std::io::stdout(),
        "budget {limit} length {} capacity {}",
        bytes.len(),
        bytes.capacity()
    )?;
    assert!(bytes.len() <= limit && bytes.capacity() <= limit);
    Ok(())
}

#[test]
fn oversized_write_preserves_previous_entry() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let entry = batch(&dir);
    let small = answers("small".to_owned());
    let [(key, _)] = &small;
    let entry = entry.shard(slot(*key));
    assert_eq!(entry.write(&rows(&small))?, WriteOutcome::Written);
    assert_eq!(
        entry.write(&rows(&answers("x".repeat(usize::try_from(LIMIT)?))))?,
        WriteOutcome::Oversized
    );
    assert_eq!(entry.read()?.as_deref(), Some(small.as_slice()));
    Ok(())
}

#[test]
fn transient_gaps_never_replace_valid_answers() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let entry = batch(&dir);
    let valid = answers("valid".to_owned());
    assert_eq!(entry.write(&rows(&valid))?, WriteOutcome::Written);
    for gap in [whippy_evidence::Gap::Changed, whippy_evidence::Gap::Failed] {
        assert_eq!(
            entry.write(&[(blake3::hash(b"input"), &Response::Unavailable { gap })])?,
            WriteOutcome::Ineligible
        );
        assert_eq!(
            entry.read(valid.iter().map(|(key, _)| *key))?.as_deref(),
            Some(valid.as_slice())
        );
    }
    Ok(())
}

#[test]
fn more_than_one_file_of_answers_reuses_each_record() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let entry = batch(&dir);
    let length = 6 * 1024 * 1024;
    let template = |fill: &str| answers(fill.repeat(length)).map(|(_, answer)| answer);
    let [first] = template("a");
    let [second] = template("b");
    let [third] = template("c");
    let repeated = blake3::Hash::from_bytes([0; 32]);
    let other = blake3::Hash::from_bytes([1; 32]);
    let full = [(repeated, first), (other, second), (repeated, third)];
    entry.write(&rows(&full))?;
    let records = entry
        .read(full.iter().map(|(key, _)| *key))?
        .ok_or_else(|| anyhow::anyhow!("oversized mode discarded every reply"))?;
    assert_eq!(records.len(), full.len());
    for row in full {
        assert!(records.contains(&row));
    }
    Ok(())
}

#[test]
fn broken_and_ineligible_shards_preserve_disjoint_records() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let entry = batch(&dir);
    let other = Batch {
        path: dir.path().join("test.answers"),
        key: blake3::hash(b"test mode"),
    };
    let key = |slot| blake3::Hash::from_bytes([slot; 32]);
    let [(_, first)] = answers("first".to_owned());
    let [(_, second)] = answers("second".to_owned());
    let [(_, oversized)] = answers("x".repeat(usize::try_from(LIMIT)?));
    let failed = Response::Unavailable {
        gap: whippy_evidence::Gap::Failed,
    };
    let changed = Response::Unavailable {
        gap: whippy_evidence::Gap::Changed,
    };
    let rows = [
        (key(0), &first),
        (key(1), &second),
        (key(1), &failed),
        (key(2), &changed),
        (key(3), &oversized),
    ];
    assert_eq!(entry.write(&rows)?, WriteOutcome::Partial);
    assert_eq!(other.write(&[(key(0), &second)])?, WriteOutcome::Written);
    assert_eq!(
        entry.read((0..4).map(key))?,
        Some(vec![(key(0), first), (key(1), second)])
    );
    let corrupt = entry.shard(slot(key(1)));
    fs::write(&corrupt.path, b"corrupt")?;
    let cached = entry
        .read((0..4).map(key))?
        .ok_or_else(|| anyhow::anyhow!("lost a valid peer shard"))?;
    assert_eq!(
        cached.iter().map(|(key, _)| *key).collect::<Vec<_>>(),
        vec![key(0)]
    );
    assert!(other.read([key(0)].into_iter())?.is_some());
    let files = fs::read_dir(dir.path())?.collect::<Result<Vec<_>, _>>()?;
    assert_eq!(files.len(), 3);
    for file in files {
        assert!(file.metadata()?.len() <= LIMIT);
    }
    Ok(())
}

#[test]
fn both_modes_use_only_their_bounded_slots() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let normal = batch(&dir);
    let test = Batch {
        path: dir.path().join("test.answers"),
        key: blake3::hash(b"test mode"),
    };
    let [(_, reply)] = answers("resident".to_owned());
    let rows = (u8::MIN..=u8::MAX)
        .map(|byte| (blake3::Hash::from_bytes([byte; 32]), &reply))
        .collect::<Vec<_>>();
    for entry in [normal, test] {
        assert_eq!(entry.write(&rows)?, WriteOutcome::Written);
        let read = entry.read(rows.iter().map(|(key, _)| *key))?;
        assert_eq!(read.as_ref().map(Vec::len), Some(rows.len()));
    }
    let files = fs::read_dir(dir.path())?.collect::<Result<Vec<_>, _>>()?;
    assert_eq!(files.len(), 2 * super::SHARDS);
    for file in files {
        assert!(file.metadata()?.len() <= LIMIT);
    }
    Ok(())
}
