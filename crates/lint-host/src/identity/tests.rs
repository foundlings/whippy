use super::*;

fn diagnostic(owner: &str, construct: &str, ordinal: u32) -> Key {
    Key::new(
        "visitors::review",
        owner,
        Subject::Source(construct),
        ordinal,
    )
}

#[test]
fn source_identity_follows_the_owner_across_moves_and_line_insertions() {
    let from_source = |text: &str, ordinal| {
        let construct = text
            .lines()
            .find(|line| line.starts_with("call("))
            .unwrap_or_default();
        diagnostic("package/lib/module/function", construct, ordinal)
    };
    let first = from_source("call(x)", 0);
    assert_eq!(first, from_source("// inserted\ncall(x)", 0));
    assert_ne!(first, from_source("call(y)", 0));
    assert_ne!(first, from_source("call(x)\ncall(x)", 1));
    assert_ne!(
        first,
        diagnostic("package/lib/other/function", "call(x)", 0)
    );
    assert_ne!(
        first,
        Key::new(
            "visitors::review",
            "package/lib/module/function",
            Subject::Virtual("call(x)"),
            0
        )
    );
    assert_ne!(
        first,
        Key::new(
            "visitors::other",
            "package/lib/module/function",
            Subject::Source("call(x)"),
            0
        )
    );
}

#[test]
fn baseline_decisions_fail_closed_for_protected_or_ambiguous_matches() {
    let first = diagnostic("a", "call(x)", 0);
    let second = diagnostic("a", "call(x)", 1);
    let baseline = Index::new([first], [first, second]);
    assert_eq!(
        baseline.compare(Baseline::Eligible, first),
        Decision::Suppress
    );
    assert_eq!(baseline.compare(Baseline::Eligible, second), Decision::New);
    assert_eq!(
        baseline.compare(Baseline::Protected, first),
        Decision::Protected
    );
    assert_eq!(
        Index::new([first, first], [first]).compare(Baseline::Eligible, first),
        Decision::Ambiguous
    );
    assert_eq!(
        Index::new([first], [first, first]).compare(Baseline::Eligible, first),
        Decision::Ambiguous
    );
    let old = Key {
        version: first.version + 1,
        ..first
    };
    assert_eq!(
        Index::new([old], [first]).compare(Baseline::Eligible, first),
        Decision::Incompatible
    );
}

#[test]
fn physical_rename_does_not_change_a_logical_owners_key() -> Result<(), Box<dyn std::error::Error>>
{
    let root = tempfile::tempdir()?;
    let original = root.path().join("old.rs");
    let moved = root.path().join("renamed.rs");
    let keys = |path: &std::path::Path| -> std::io::Result<Vec<Key>> {
        let source = std::fs::read_to_string(path)?;
        source
            .lines()
            .filter(|line| line.starts_with("call("))
            .enumerate()
            .map(|(index, line)| {
                let ordinal = u32::try_from(index).map_err(std::io::Error::other)?;
                Ok(diagnostic("lib::work", line, ordinal))
            })
            .collect()
    };
    std::fs::write(&original, "call(x)\ncall(x)\n")?;
    let before = keys(&original)?;
    assert_eq!(before.len(), 2);
    assert_ne!(before.first(), before.last());
    std::fs::rename(&original, &moved)?;
    assert_eq!(before, keys(&moved)?);
    std::fs::write(&moved, "// unrelated\ncall(x)\ncall(x)\n")?;
    assert_eq!(before, keys(&moved)?);
    Ok(())
}
