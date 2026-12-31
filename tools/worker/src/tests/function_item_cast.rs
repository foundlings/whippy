use std::{fs, path::Path};

use whippy_evidence::{Answer, Ask, Mode, Query, Response, Span, Unit, Want};

fn operand_span(source: &str, cast: &str, operand: &str) -> anyhow::Result<Span> {
    let cast_start = source
        .find(cast)
        .ok_or_else(|| anyhow::anyhow!("missing cast {cast}"))?;
    let start = cast_start;
    let end = start
        .checked_add(operand.len())
        .ok_or_else(|| anyhow::anyhow!("operand span overflow"))?;
    Ok(Span {
        start: u32::try_from(start)?,
        end: u32::try_from(end)?,
    })
}

#[test]
fn distinguishes_function_items_from_pointers_and_other_casts() -> anyhow::Result<()> {
    let source = r#"
fn free() {}
struct Holder;
impl Holder { fn associated() {} }
fn main() {
    let item = free;
    let pointer: fn() = free;
    let address = free as *const ();
    let explicit = free as fn();
    let _ = free as usize;
    let _ = Holder::associated as usize;
    let _ = item as usize;
    let _ = pointer as usize;
    let _ = address as usize;
    let _ = explicit as usize;
    let number = 1u32;
    let _ = number as usize;
    type Address = usize;
    let _ = free as Address;
}
"#;
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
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
    let cases = [
        ("free as usize", "free", true),
        ("Holder::associated as usize", "Holder::associated", true),
        ("item as usize", "item", true),
        ("pointer as usize", "pointer", false),
        ("address as usize", "address", false),
        ("explicit as usize", "explicit", false),
        ("number as usize", "number", false),
        ("free as Address", "free", false),
    ];
    let asks = cases
        .iter()
        .map(|(cast, operand, _)| {
            Ok(Ask {
                span: operand_span(source, cast, operand)?,
                want: Want::FunctionItemCast,
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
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
        anyhow::bail!("unexpected response: {reply:?}")
    };
    let answers = facts
        .into_iter()
        .map(|fact| fact.answer)
        .collect::<Vec<_>>();
    let expected = cases
        .iter()
        .map(|(_, _, holds)| Answer::Holds(*holds))
        .collect::<Vec<_>>();
    anyhow::ensure!(answers == expected, "unexpected answers: {answers:?}");
    Ok(())
}
