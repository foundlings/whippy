use std::{fs, path::Path};

use whippy_evidence::{Answer, Ask, Facts, MacroOperand, Mode, Query, Response, Span, Unit, Want};

fn span(source: &str, text: &str) -> anyhow::Result<Span> {
    let start = source
        .find(text)
        .ok_or_else(|| anyhow::anyhow!("missing control text {text}"))?;
    let start = u32::try_from(start)?;
    let end = start
        .checked_add(u32::try_from(text.len())?)
        .ok_or_else(|| anyhow::anyhow!("control span overflow"))?;
    Ok(Span { start, end })
}

#[test]
fn proves_debug_operands_and_rejects_unsupported_assertion_shapes() -> anyhow::Result<()> {
    let source = r#"#![allow(dead_code)]
#[derive(Debug, PartialEq)] struct Record(i32);
#[derive(PartialEq)] struct NoDebug(i32);
struct ConstValue(i32);
impl ConstValue { const fn value(&self) -> i32 { self.0 } }
const CONST_LEFT: ConstValue = ConstValue(1);
const CONST_RIGHT: ConstValue = ConstValue(2);
#[derive(Debug, PartialEq)] struct ByteBuffer(Vec<u8>);
impl AsRef<[u8]> for ByteBuffer { fn as_ref(&self) -> &[u8] { &self.0 } }
fn record() -> Record { Record(1) }
fn main() {
    let value = 1;
    let byte_left: &[u8] = b"a";
    let byte_right: &[u8] = b"b";
    let byte_buffer_left = ByteBuffer(vec![1]);
    let byte_buffer_right = ByteBuffer(vec![2]);
    let text_left = String::from("a");
    let text_right = String::from("b");
    let raw_left: *const i32 = &value;
    let raw_right: *const i32 = &value;
    let no_debug_left = NoDebug(1);
    let no_debug_right = NoDebug(2);
    assert!(record() == record());
    assert!(record() != record());
    debug_assert!(value == 1);
    assert!(1 != 2);
    assert!(value != 2);
    const LEFT: i32 = 1;
    const RIGHT: i32 = 2;
    assert!(LEFT != RIGHT);
    assert!(byte_left == byte_right);
    assert!(byte_buffer_left == byte_buffer_right);
    assert!(text_left == text_right);
    assert!(text_left.to_ascii_uppercase() == text_right.to_ascii_uppercase());
    debug_assert!(text_left.to_ascii_uppercase() != text_right.to_ascii_uppercase());
    assert!(CONST_LEFT.value() != CONST_RIGHT.value());
    assert!(raw_left == raw_right);
    assert!(no_debug_left == no_debug_right);
}
"#;
    let dir = tempfile::tempdir_in(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch"))?;
    let root = dir.path();
    fs::create_dir(root.join("src"))?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'",
    )?;
    fs::write(root.join("src/main.rs"), source)?;
    anyhow::ensure!(
        std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let question = |text| -> anyhow::Result<Ask> {
        Ok(Ask {
            span: span(source, text)?,
            want: Want::MacroOperand(MacroOperand::AssertionComparison),
        })
    };
    let positive = [
        question("record() == record()")?,
        question("record() != record()")?,
        question("value == 1")?,
        question("text_left == text_right")?,
        question("text_left.to_ascii_uppercase() == text_right.to_ascii_uppercase()")?,
        question("text_left.to_ascii_uppercase() != text_right.to_ascii_uppercase()")?,
    ];
    let excluded = [
        question("1 != 2")?,
        question("CONST_LEFT.value() != CONST_RIGHT.value()")?,
        question("value != 2")?,
        question("LEFT != RIGHT")?,
        question("byte_left == byte_right")?,
        question("byte_buffer_left == byte_buffer_right")?,
        question("raw_left == raw_right")?,
        question("no_debug_left == no_debug_right")?,
    ];
    let asks = positive
        .iter()
        .chain(&excluded)
        .copied()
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
        anyhow::bail!("no assertion operand evidence: {reply:?}")
    };
    let facts = facts.into_iter().collect::<Facts>();
    for ask in positive {
        anyhow::ensure!(facts.answer(ask.span, ask.want) == Some(&Answer::Holds(true)));
    }
    for ask in excluded {
        anyhow::ensure!(facts.answer(ask.span, ask.want) == Some(&Answer::Holds(false)));
    }
    Ok(())
}
