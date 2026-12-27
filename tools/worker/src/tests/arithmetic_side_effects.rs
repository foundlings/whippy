use std::{fs, path::Path};
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_arithmetic_rules::Operation;
use whippy_evidence::{Facts, Mode, Query, Response, Unit};

/// The rule's own questions answered by the worker, as byte offsets of reports.
fn arithmetic_starts(source: &str, mode: Mode) -> anyhow::Result<serde_json::Value> {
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
    let operations = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Operation::lower(&node))
        .collect::<Vec<_>>();
    let mut snapshot = crate::snapshot::Snapshot::load(root, &["control".to_owned()])?;
    let reply = snapshot.observe(&Query {
        unit: Unit {
            package: "control".into(),
            target: "control".into(),
            mode,
            cfg: [0; 32],
        },
        path: "src/main.rs".into(),
        digest: blake3::hash(source.as_bytes()),
        targets: Default::default(),
        asks: operations.iter().flat_map(Operation::asks).collect(),
    });
    let Response::Facts { facts } = reply else {
        anyhow::bail!("no arithmetic evidence: {reply:?}")
    };
    let facts = facts.into_iter().collect::<Facts>();
    Ok(serde_json::json!(
        operations
            .iter()
            .filter_map(|operation| operation.check(&facts))
            .map(|candidate| u32::from(candidate.range.start()))
            .collect::<Vec<_>>()
    ))
}

#[test]
fn integer_risks_survive_but_safe_constants_floats_and_wrappers_do_not() -> anyhow::Result<()> {
    let source = include_str!("../../../../corpus/inference/arithmetic.rs");
    let expected = ["x + y", "x * TWO", "x / y", "-x"]
        .into_iter()
        .map(|expr| {
            source
                .find(expr)
                .ok_or_else(|| anyhow::anyhow!("missing {expr}"))
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    assert_eq!(
        arithmetic_starts(source, Mode::Normal)?,
        serde_json::json!(expected)
    );
    Ok(())
}

#[test]
fn immutable_initializers_and_test_functions_are_quiet() -> anyhow::Result<()> {
    let source = include_str!("../../../../corpus/inference/arithmetic_locals.rs");
    let reported = arithmetic_starts(source, Mode::Test)?;
    let expected = [
        "3 / x",
        "x + copy",
        "param + 2",
        "counter += 3",
        "left + right",
        "v + 6",
    ]
    .into_iter()
    .map(|expr| {
        source
            .find(expr)
            .ok_or_else(|| anyhow::anyhow!("missing {expr}"))
    })
    .collect::<anyhow::Result<Vec<_>>>()?;
    assert_eq!(reported, serde_json::json!(expected));
    Ok(())
}
