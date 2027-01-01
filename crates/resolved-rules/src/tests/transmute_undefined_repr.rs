use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, UndefinedLayout};

fn site(text: &str) -> Result<(SourceFile, super::Site), &'static str> {
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .ok_or("expected transmute site")?;
    Ok((tree, site))
}

#[test]
fn covers_the_entire_written_call() -> Result<(), &'static str> {
    let (tree, site) = site("fn f() { unsafe { let _ = std::mem::transmute(x); } }")?;
    if tree.syntax().text().slice(site.range).to_string() == "std::mem::transmute(x)" {
        Ok(())
    } else {
        Err("expected complete transmute call range")
    }
}

#[test]
fn renders_directional_and_both_undefined_messages() -> Result<(), &'static str> {
    let (_, site) = site("fn f() { unsafe { let _ = transmute(x); } }")?;
    let cases = [
        (
            UndefinedLayout::From("Pair<u32, i32>".into()),
            "transmute from `Pair<u32, i32>` which has an undefined layout",
        ),
        (
            UndefinedLayout::Into("Pair<u32, i32>".into()),
            "transmute into `Pair<u32, i32>` which has an undefined layout",
        ),
        (
            UndefinedLayout::Both {
                from: "Pair<u32, i32>".into(),
                to: "Pair<u32, f32>".into(),
            },
            "transmute from `Pair<u32, i32>` to `Pair<u32, f32>`, both of which have an undefined layout",
        ),
    ];
    for (layout, expected) in cases {
        let facts = [Fact {
            ask: site.ask(),
            provenance: Provenance::Source,
            answer: Answer::UndefinedLayout(Some(layout)),
        }]
        .into_iter()
        .collect::<Facts>();
        let (_, message) = site.check(&facts).ok_or("expected layout diagnostic")?;
        if message != expected {
            return Err("unexpected layout diagnostic message");
        }
    }
    Ok(())
}

#[test]
fn missing_layout_evidence_is_silent() -> Result<(), &'static str> {
    let (_, site) = site("fn f() { unsafe { let _ = transmute(x); } }")?;
    if site.check(&Facts::default()).is_none() {
        Ok(())
    } else {
        Err("expected no diagnostic without worker evidence")
    }
}
