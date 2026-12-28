use std::{fs, path::Path};

use whippy_evidence::{
    Answer, Ask, DisplayReceiver, Facts, FormattingTrait, ImplementationCheck, Mode, Query,
    Response, Span, StringFact, Unit, Want,
};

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
fn checks_display_and_debug_and_rejects_unsized_slice_targets() -> anyhow::Result<()> {
    let source = r#"struct Plain;
impl Plain { fn to_string(&self) -> String { String::new() } }
struct Displayed;
impl Displayed { fn to_string(&self) -> String { String::new() } }
impl std::fmt::Display for Displayed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "displayed") }
}
struct DisplayOnly;
impl std::fmt::Display for DisplayOnly {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "shown") }
}
mod custom { pub trait Display { fn fmt(&self); } }
struct Custom;
impl custom::Display for Custom {
    fn fmt(&self) { println!("custom"); }
}
struct ManualString;
impl std::string::ToString for ManualString {
    fn to_string(&self) -> String { String::new() }
}
fn main() {
    let value: i32 = 1;
    let _ = &value;
    let values: [i32; 1] = [1];
    let _ = &values[..];
    let manual = ManualString;
    let _ = manual.to_string();
    let shown = DisplayOnly;
    let _ = shown.to_string();
}"#;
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
    let value = span(source, "&value")?;
    let slice = span(source, "&values[..]")?;
    let plain = span(
        source,
        "impl Plain { fn to_string(&self) -> String { String::new() } }",
    )?;
    let displayed = span(
        source,
        "impl Displayed { fn to_string(&self) -> String { String::new() } }",
    )?;
    let custom = span(
        source,
        "impl custom::Display for Custom {\n    fn fmt(&self) { println!(\"custom\"); }\n}",
    )?;
    let manual_call = span(source, "manual.to_string()")?;
    let displayed_call = span(source, "shown.to_string()")?;
    let asks = [
        Ask {
            span: value,
            want: Want::FormattingBorrow(FormattingTrait::Display),
        },
        Ask {
            span: value,
            want: Want::FormattingBorrow(FormattingTrait::Debug),
        },
        Ask {
            span: slice,
            want: Want::FormattingBorrow(FormattingTrait::Debug),
        },
        Ask {
            span: plain,
            want: Want::TraitImplementation(ImplementationCheck::InherentToString),
        },
        Ask {
            span: plain,
            want: Want::TraitImplementation(ImplementationCheck::InherentToStringShadowDisplay),
        },
        Ask {
            span: displayed,
            want: Want::TraitImplementation(ImplementationCheck::InherentToString),
        },
        Ask {
            span: displayed,
            want: Want::TraitImplementation(ImplementationCheck::InherentToStringShadowDisplay),
        },
        Ask {
            span: custom,
            want: Want::TraitImplementation(ImplementationCheck::FormattingTrait(
                FormattingTrait::Display,
            )),
        },
        Ask {
            span: manual_call,
            want: Want::StringFact(StringFact::DisplayToString),
        },
        Ask {
            span: displayed_call,
            want: Want::StringFact(StringFact::DisplayToString),
        },
    ];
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
        anyhow::bail!("no formatting borrow evidence: {reply:?}")
    };
    let facts = facts.into_iter().collect::<Facts>();
    let value_display = Ask {
        span: value,
        want: Want::FormattingBorrow(FormattingTrait::Display),
    };
    let value_debug = Ask {
        span: value,
        want: Want::FormattingBorrow(FormattingTrait::Debug),
    };
    let slice_debug = Ask {
        span: slice,
        want: Want::FormattingBorrow(FormattingTrait::Debug),
    };
    let plain_string = Ask {
        span: plain,
        want: Want::TraitImplementation(ImplementationCheck::InherentToString),
    };
    let plain_shadow = Ask {
        span: plain,
        want: Want::TraitImplementation(ImplementationCheck::InherentToStringShadowDisplay),
    };
    let displayed_string = Ask {
        span: displayed,
        want: Want::TraitImplementation(ImplementationCheck::InherentToString),
    };
    let displayed_shadow = Ask {
        span: displayed,
        want: Want::TraitImplementation(ImplementationCheck::InherentToStringShadowDisplay),
    };
    let custom_display = Ask {
        span: custom,
        want: Want::TraitImplementation(ImplementationCheck::FormattingTrait(
            FormattingTrait::Display,
        )),
    };
    let manual_display_to_string = Ask {
        span: manual_call,
        want: Want::StringFact(StringFact::DisplayToString),
    };
    let actual_display_to_string = Ask {
        span: displayed_call,
        want: Want::StringFact(StringFact::DisplayToString),
    };
    anyhow::ensure!(facts.holds(value_display.span, value_display.want));
    anyhow::ensure!(facts.holds(value_debug.span, value_debug.want));
    anyhow::ensure!(!facts.holds(slice_debug.span, slice_debug.want));
    anyhow::ensure!(facts.holds(plain_string.span, plain_string.want));
    anyhow::ensure!(!facts.holds(plain_shadow.span, plain_shadow.want));
    anyhow::ensure!(!facts.holds(displayed_string.span, displayed_string.want));
    anyhow::ensure!(facts.holds(displayed_shadow.span, displayed_shadow.want));
    anyhow::ensure!(!facts.holds(custom_display.span, custom_display.want));
    anyhow::ensure!(
        facts.answer(manual_display_to_string.span, manual_display_to_string.want)
            == Some(&Answer::DisplayReceiver(DisplayReceiver::Unsupported))
    );
    anyhow::ensure!(
        facts.answer(actual_display_to_string.span, actual_display_to_string.want)
            == Some(&Answer::DisplayReceiver(DisplayReceiver::Direct))
    );
    Ok(())
}
