use std::{fs, path::Path};

use ra_ap_syntax::{AstNode, Edition, SourceFile, ast, ast::HasName};
use whippy_evidence::{
    Answer, Ask, DebugAssertionMutations, Mode, Query, Response, Span, Unit, Want,
};

#[test]
fn resolves_mutable_arguments_and_receivers_only_in_assertion_operands() -> anyhow::Result<()> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    fs::create_dir(root.join("src"))?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'\n",
    )?;
    let source = r#"
fn mutate(_: &mut i32) -> bool { true }
struct Item;
impl Item { fn touch(&mut self) -> bool { true } }
fn shared(_: &i32) -> bool { true }
fn main() {
    let mut value = 0;
    let mut item = Item;
    let mut values = vec![0, 0];
    debug_assert!(mutate(&mut value));
    let reference = &mut value;
    debug_assert!(mutate(reference));
    debug_assert!(item.touch());
    debug_assert_eq!(values.pop(), Some(0));
    debug_assert_eq!(values.pop().unwrap(), 0);
    debug_assert!(shared(&value));
    debug_assert!(shared(&mut value));
    debug_assert!(true, "{}", mutate(&mut value));
    debug_assert!({ mutate(&mut value); true });
    debug_assert!((|| { mutate(&mut value); true })());
    assert!(mutate(&mut value));
    macro_rules! debug_assert { ($value:expr) => { let _ = $value; }; }
    debug_assert!(mutate(&mut value));
}
"#;
    fs::write(root.join("src/main.rs"), source)?;
    anyhow::ensure!(
        std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let asks = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MacroCall::cast)
        .filter(|call| {
            call.path()
                .and_then(|path| path.segment())
                .and_then(|segment| segment.name_ref())
                .is_some_and(|name| name.text().starts_with("debug_assert"))
        })
        .map(|call| Ask {
            span: Span {
                start: call.syntax().text_range().start().into(),
                end: call.syntax().text_range().end().into(),
            },
            want: Want::DebugAssertionMutation,
        })
        .collect::<Vec<_>>();
    let mut snapshot = crate::snapshot::Snapshot::load(root, &["control".to_owned()])?;
    let reply = snapshot.observe(&Query {
        unit: Unit {
            package: "control".into(),
            target: "control".into(),
            mode: Mode::Normal,
            cfg: [0; 32],
        },
        path: "src/main.rs".into(),
        digest: blake3::hash(source.as_bytes()),
        targets: Default::default(),
        asks,
    });
    let Response::Facts { facts } = reply else {
        anyhow::bail!("missing debug assertion evidence: {reply:?}")
    };
    let findings = facts
        .iter()
        .filter_map(|fact| match &fact.answer {
            Answer::DebugAssertionMutations(evidence) => Some(evidence),
            Answer::Type(_)
            | Answer::Definition(_)
            | Answer::ManualPopIf(_)
            | Answer::Constant(_)
            | Answer::UnsignedOperands(_)
            | Answer::Indexing(_)
            | Answer::Expansion(_)
            | Answer::Listed(_)
            | Answer::SharedIf(_)
            | Answer::Holds(_)
            | Answer::Wildcard(_)
            | Answer::CloneEffect(_)
            | Answer::Offsets(_)
            | Answer::Spans(_)
            | Answer::IteratorArgument
            | Answer::DisplayReceiver(_)
            | Answer::EnumCast(_)
            | Answer::DefaultMethod(_)
            | Answer::SliceBytes(_)
            | Answer::ProjectedBorrow(_)
            | Answer::WrappedPointer(_)
            | Answer::FloatClamp(_)
            | Answer::FloatPower(_)
            | Answer::Sizes(_)
            | Answer::MapOr(_)
            | Answer::AsciiComparison(_)
            | Answer::AsciiReceiver(_)
            | Answer::BoundedRangeIndex { .. }
            | Answer::Unavailable(_) => None,
        })
        .collect::<Vec<&DebugAssertionMutations>>();
    let calls = findings
        .iter()
        .flat_map(|evidence| &evidence.calls)
        .map(|span| source.get(usize::try_from(span.start)?..usize::try_from(span.end)?))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| anyhow::anyhow!("mutable call span is outside the source"))?;
    anyhow::ensure!(
        calls.iter().any(|call| call.contains("mutate(&mut value)"))
            && calls.iter().any(|call| call.contains("mutate(reference)")),
        "direct or locally held mutable argument was missed: {calls:?}"
    );
    anyhow::ensure!(
        calls.iter().any(|call| call.contains("item.touch()")),
        "mutable receiver was missed: {calls:?}"
    );
    anyhow::ensure!(
        calls.iter().any(|call| call.contains("values.pop()")),
        "standard mutable receiver was missed: {calls:?}"
    );
    anyhow::ensure!(
        calls.iter().filter(|call| call.contains("values.pop()")).count() == 2,
        "chained mutable calls were missed or duplicated: {calls:?}"
    );
    anyhow::ensure!(
        calls.iter().any(|call| call.contains("shared(&mut value)")),
        "explicit mutable borrows were missed after coercion: {calls:?}"
    );
    anyhow::ensure!(
        calls.iter().filter(|call| call.contains("mutate(&mut value)")).count() == 3,
        "format arguments or block and closure bodies were misclassified: {calls:?}"
    );
    anyhow::ensure!(
        calls.len() == 8,
        "shared calls, formatting operands, assertions and shadowed macros must stay quiet: {calls:?}"
    );
    Ok(())
}
