use std::{fs, path::Path};

use whippy_evidence::{Answer, Ask, Mode, Query, Response, Span, Unit, Want};

fn span(source: &str, text: &str) -> anyhow::Result<Span> {
    let start = source
        .find(text)
        .ok_or_else(|| anyhow::anyhow!("missing control text {text}"))?;
    let text = source
        .get(start..)
        .and_then(|tail| tail.lines().next())
        .ok_or_else(|| anyhow::anyhow!("missing impl"))?;
    let start = u32::try_from(start)?;
    let end = start
        .checked_add(u32::try_from(text.len())?)
        .ok_or_else(|| anyhow::anyhow!("control span overflow"))?;
    Ok(Span { start, end })
}

#[test]
fn returns_same_file_type_spans_only_for_derivable_standard_clone_impls() -> anyhow::Result<()> {
    let source = r#"#[derive(Copy)] struct Plain;
impl Clone for Plain { fn clone(&self) -> Self { *self } }
#[derive(Copy)] struct Borrowed<'a>(&'a u8);
impl<'a> Clone for Borrowed<'a> { fn clone(&self) -> Self { *self } }
#[derive(Copy)] struct Array([u8; 65]);
impl Clone for Array { fn clone(&self) -> Self { *self } }
#[derive(Copy)] struct Callback(fn() -> !);
impl Clone for Callback { fn clone(&self) -> Self { *self } }
#[derive(Copy)] struct Generic<T>(T);
impl<T: Clone> Clone for Generic<T> { fn clone(&self) -> Self { Self(self.0.clone()) } }
#[derive(Copy)] union Union { value: u8 }
impl Clone for Union { fn clone(&self) -> Self { Self { value: 0 } } }
struct NotCopy(String);
impl Clone for NotCopy { fn clone(&self) -> Self { Self(self.0.clone()) } }
#[derive(Copy)] struct MissingBound<T>(T);
impl<T> Clone for MissingBound<T> { fn clone(&self) -> Self { unimplemented!() } }
#[repr(packed)] #[derive(Copy)] struct Packed<T>(T);
impl<T: Copy> Clone for Packed<T> { fn clone(&self) -> Self { *self } }
trait LocalClone { fn clone(&self) -> Self; }
#[derive(Copy,Clone)] struct Custom;
impl LocalClone for Custom { fn clone(&self) -> Self { *self } }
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
    let cases = [
        ("impl Clone for Plain", true),
        ("impl<'a> Clone for Borrowed<'a>", true),
        ("impl Clone for Array", true),
        ("impl Clone for Callback", true),
        ("impl<T: Clone> Clone for Generic<T>", true),
        ("impl Clone for Union", false),
        ("impl Clone for NotCopy", false),
        ("impl<T> Clone for MissingBound<T>", false),
        ("impl<T: Copy> Clone for Packed<T>", false),
        ("impl LocalClone for Custom", false),
    ];
    let asks = cases
        .iter()
        .map(|(text, _)| {
            Ok(Ask {
                span: span(source, text)?,
                want: Want::ExplImplCloneOnCopy,
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    let mut snapshot = crate::snapshot::Snapshot::load(root, &["control".to_owned()])?;
    let query = Query {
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
    };
    let reply = snapshot.observe(&query);
    let Response::Facts { facts } = reply else {
        anyhow::bail!("no explicit Clone-on-Copy evidence: {reply:?}")
    };
    let facts = facts.into_iter().collect::<whippy_evidence::Facts>();
    for ((_, expected), ask) in cases.iter().zip(query.asks) {
        let Some(Answer::Spans(spans)) = facts.answer(ask.span, ask.want) else {
            anyhow::bail!("missing typed answer for {ask:?}")
        };
        anyhow::ensure!(
            spans.is_empty() != *expected,
            "unexpected span result for {ask:?}"
        );
    }
    Ok(())
}
