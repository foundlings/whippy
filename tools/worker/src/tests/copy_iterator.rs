use std::{fs, path::Path};

use whippy_evidence::{Answer, Ask, ImplementationCheck, Mode, Query, Response, Span, Unit, Want};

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
fn proves_copy_only_for_local_concrete_standard_iterator_impls() -> anyhow::Result<()> {
    let source = r#"use std::iter::Iterator as StandardIterator;
#[derive(Clone, Copy)] struct Derived;
impl StandardIterator for Derived { type Item = (); fn next(&mut self) -> Option<()> { None } }
struct Written;
impl Clone for Written { fn clone(&self) -> Self { *self } }
impl Copy for Written {}
impl StandardIterator for Written { type Item = (); fn next(&mut self) -> Option<()> { None } }
struct NotCopy;
impl StandardIterator for NotCopy { type Item = (); fn next(&mut self) -> Option<()> { None } }
#[derive(Clone, Copy)] struct Custom;
trait Iterator { type Item; fn next(&mut self) -> Option<Self::Item>; }
impl Iterator for Custom { type Item = (); fn next(&mut self) -> Option<()> { None } }
#[derive(Clone, Copy)] struct Generic<T>(T);
impl<T: Copy> StandardIterator for Generic<T> { type Item = (); fn next(&mut self) -> Option<()> { None } }
fn main() {}"#;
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
    let derived = span(
        source,
        "impl StandardIterator for Derived { type Item = (); fn next(&mut self) -> Option<()> { None } }",
    )?;
    let written = span(
        source,
        "impl StandardIterator for Written { type Item = (); fn next(&mut self) -> Option<()> { None } }",
    )?;
    let not_copy = span(
        source,
        "impl StandardIterator for NotCopy { type Item = (); fn next(&mut self) -> Option<()> { None } }",
    )?;
    let custom = span(
        source,
        "impl Iterator for Custom { type Item = (); fn next(&mut self) -> Option<()> { None } }",
    )?;
    let generic = span(
        source,
        "impl<T: Copy> StandardIterator for Generic<T> { type Item = (); fn next(&mut self) -> Option<()> { None } }",
    )?;
    let asks = [derived, written, not_copy, custom, generic].map(|span| Ask {
        span,
        want: Want::TraitImplementation(ImplementationCheck::CopyIterator),
    });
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
        asks: asks.into(),
    });
    let Response::Facts { facts } = reply else {
        anyhow::bail!("no Copy Iterator evidence: {reply:?}")
    };
    let facts = facts.into_iter().collect::<whippy_evidence::Facts>();
    anyhow::ensure!(facts.answer(derived, asks[0].want) == Some(&Answer::Holds(true)));
    anyhow::ensure!(facts.answer(written, asks[1].want) == Some(&Answer::Holds(true)));
    anyhow::ensure!(facts.answer(not_copy, asks[2].want) == Some(&Answer::Holds(false)));
    anyhow::ensure!(facts.answer(custom, asks[3].want) == Some(&Answer::Holds(false)));
    anyhow::ensure!(facts.answer(generic, asks[4].want) == Some(&Answer::Holds(false)));
    Ok(())
}
