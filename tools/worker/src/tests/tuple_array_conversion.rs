use std::{fs, path::Path};

use whippy_evidence::{Answer, Ask, Mode, Query, Response, Span, Unit, Want};

fn span(source: &str, text: &str) -> anyhow::Result<Span> {
    let start = source
        .find(text)
        .ok_or_else(|| anyhow::anyhow!("missing expression {text}"))?;
    Ok(Span {
        start: u32::try_from(start)?,
        end: u32::try_from(
            start
                .checked_add(text.len())
                .ok_or_else(|| anyhow::anyhow!("span overflow"))?,
        )?,
    })
}

#[test]
fn accepts_equal_copy_direct_tuple_and_array_shapes() -> anyhow::Result<()> {
    let source = "fn check(t: (u8, u8), a: &[u8; 2], v: Vec<u8>) { let _ = [t.0, t.1]; let _ = (a[0], a[1]); let _ = (v[0], v[1]); }";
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
    let asks = ["[t.0, t.1]", "(a[0], a[1])", "(v[0], v[1])"]
        .into_iter()
        .map(|text| {
            Ok(Ask {
                span: span(source, text)?,
                want: Want::TupleArrayConversion,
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
    anyhow::ensure!(
        facts
            .into_iter()
            .map(|fact| fact.answer)
            .collect::<Vec<_>>()
            == [
                Answer::Holds(true),
                Answer::Holds(true),
                Answer::Holds(false)
            ]
    );
    Ok(())
}
