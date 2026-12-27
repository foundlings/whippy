use std::{fs, path::Path};
use whippy_evidence::{Answer, Ask, Mode, Query, Reason, Response, Span, Unit, Want};

#[test]
fn a_size_that_cannot_be_computed_leaves_the_enum_unanswered() -> anyhow::Result<()> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    fs::create_dir(root.join("src"))?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'",
    )?;
    let source = "pub enum Guessed { Large([u8; 512]), Other(Unseen) }";
    fs::write(root.join("src/lib.rs"), source)?;
    anyhow::ensure!(
        std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let mut snapshot = crate::snapshot::Snapshot::load(root, &["control".to_owned()])?;
    let reply = snapshot.observe(&Query {
        unit: Unit {
            package: "control".into(),
            target: "control".into(),
            mode: Mode::Normal,
            cfg: [0; 32],
        },
        path: "src/lib.rs".into(),
        digest: blake3::hash(source.as_bytes()),
        targets: Default::default(),
        asks: vec![Ask {
            span: Span {
                start: 0,
                end: u32::try_from(source.len())?,
            },
            want: Want::VariantSizes,
        }],
    });
    let Response::Facts { facts } = reply else {
        anyhow::bail!("{reply:?}")
    };
    let answers = facts
        .into_iter()
        .map(|fact| fact.answer)
        .collect::<Vec<_>>();
    assert_eq!(answers, [Answer::Unavailable(Reason::UnknownLayout)]);
    Ok(())
}
