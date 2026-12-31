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
        asks: operations
            .iter()
            .flat_map(|operation| operation.asks(&[]))
            .collect(),
    });
    let Response::Facts { facts } = reply else {
        anyhow::bail!("no arithmetic evidence: {reply:?}")
    };
    let facts = facts.into_iter().collect::<Facts>();
    Ok(serde_json::json!(
        Operation::checks(operations.iter(), &facts, &[])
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

#[test]
fn extended_float_widths_are_reported_directly_and_through_references() -> anyhow::Result<()> {
    let source = r#"#![feature(f16, f128)]
fn direct(
    half_left: f16, half_right: f16,
    single_left: f32, single_right: f32,
    double_left: f64, double_right: f64,
    wide_left: f128, wide_right: f128,
) {
    let _ = half_left + half_right;
    let _ = single_left + single_right;
    let _ = double_left + double_right;
    let _ = wide_left + wide_right;
}
fn referenced(
    half_left: &f16, half_right: &f16,
    single_left: &f32, single_right: &f32,
    double_left: &f64, double_right: &f64,
    wide_left: &f128, wide_right: &f128,
) {
    let _ = half_left + half_right;
    let _ = single_left + single_right;
    let _ = double_left + double_right;
    let _ = wide_left + wide_right;
}
"#;
    let expected = [
        (0, "half_left + half_right"),
        (0, "wide_left + wide_right"),
        (1, "half_left + half_right"),
        (1, "wide_left + wide_right"),
    ]
    .into_iter()
    .map(|(occurrence, expression)| {
        let start = source
            .match_indices(expression)
            .nth(occurrence)
            .map(|(start, _)| start)
            .ok_or_else(|| anyhow::anyhow!("missing {expression}"))?;
        Ok(u32::try_from(start)?)
    })
    .collect::<anyhow::Result<Vec<_>>>()?;
    assert_eq!(
        arithmetic_starts(source, Mode::Normal)?,
        serde_json::json!(expected)
    );
    Ok(())
}
