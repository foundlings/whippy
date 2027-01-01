use std::{fs, path::Path};
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_arithmetic_rules::float_arithmetic::Operation;
use whippy_evidence::{Facts, Mode, Query, Response, Unit};

fn reports(source: &str) -> anyhow::Result<Vec<(u32, u32)>> {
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
            mode: Mode::Normal,
            cfg: [0; 32],
        },
        path: "src/main.rs".into(),
        digest: blake3::hash(source.as_bytes()),
        targets: Default::default(),
        asks: operations.iter().flat_map(Operation::asks).collect(),
    });
    let Response::Facts { facts } = reply else {
        anyhow::bail!("no float arithmetic evidence: {reply:?}")
    };
    let facts = facts.into_iter().collect::<Facts>();
    Ok(Operation::checks(operations.iter(), &facts)
        .map(|candidate| {
            (
                u32::from(candidate.range.start()),
                u32::from(candidate.range.end()),
            )
        })
        .collect())
}

#[test]
fn primitive_float_arithmetic_matches_written_outer_spans_and_exclusions() -> anyhow::Result<()> {
    let source = r#"
fn runtime(f: f32, g: f32, rf: &f32, rg: &f32) {
    f * 2.0;
    1.0 + f;
    f / 2.0;
    f - 2.0 * 4.2;
    -f;
    let mut value = f;
    value += 1.0;
    value -= 1.0;
    value *= 2.0;
    value /= 2.0;
    rf + g;
    f + rg;
    rf + rg;
    (f + g) * 2.0;
    f < g;
    (f + g) < 2.0;
    -(2.0 + 3.0);
    1_i32 + 2_i32;
}
const VALUE: f32 = 1.0 + 2.0;
static STATIC_VALUE: f32 = 1.0 + 2.0;
const LIMIT: f32 = 7.0;
const fn in_const_fn(value: f32) -> f32 { -value }
fn constant_negation(value: f32) {
    let local_constant = 4.0f32;
    -local_constant;
    let mut dynamic = 5.0f32;
    -dynamic;
    -1.0f32;
    -LIMIT;
}
struct Custom;
impl std::ops::Add for Custom {
    type Output = f32;
    fn add(self, _: Self) -> Self::Output { 1.0 }
}
fn custom_operator() { let _ = Custom + Custom; }
"#;
    let expected = [
        "f * 2.0",
        "1.0 + f",
        "f / 2.0",
        "f - 2.0 * 4.2",
        "-f",
        "value += 1.0",
        "value -= 1.0",
        "value *= 2.0",
        "value /= 2.0",
        "rf + g",
        "f + rg",
        "rf + rg",
        "(f + g) * 2.0",
        "(f + g)",
        "(2.0 + 3.0)",
        "-value",
        "-local_constant",
        "-dynamic",
        "-LIMIT",
    ]
    .into_iter()
    .map(|expression| {
        let occurrence = usize::from(expression == "(f + g)");
        let start = source
            .match_indices(expression)
            .nth(occurrence)
            .map(|(start, _)| start)
            .ok_or_else(|| anyhow::anyhow!("missing {expression}"))?;
        Ok((
            u32::try_from(start)?,
            u32::try_from(start + expression.len())?,
        ))
    })
    .collect::<anyhow::Result<Vec<_>>>()?;
    assert_eq!(reports(source)?, expected);
    Ok(())
}
