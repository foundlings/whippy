use super::{Import, Imports};
use whippy_evidence::{Answer, Definition, Fact, Facts, Item, Provenance};
use ra_ap_syntax::{AstNode, Edition, SourceFile};

/// The worker resolved exactly the leaves starting at these offsets to data.
fn resolved(group: &Import, starts: &[u32]) -> Facts {
    group
        .asks()
        .into_iter()
        .filter(|ask| starts.contains(&ask.span.start))
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Definition(Definition::Item(Item::Value)),
        })
        .collect()
}

#[test]
fn require_resolution_and_preserve_grouping() -> Result<(), Box<dyn std::error::Error>> {
    let text = "use m::{First, Second, Used}; pub use m::Public; use m::Name as Other; fn f(){print!(\"{Used}\");}";
    let parse = |text: &str| {
        let mut imports = Imports::default();
        for node in SourceFile::parse(text, Edition::Edition2024)
            .tree()
            .syntax()
            .descendants()
        {
            imports.observe(&node);
        }
        imports.finish(&crate::spellings::Spellings::new(text))
    };
    let requests = parse(text);
    let [group] = requests.as_slice() else {
        return Err("expected one group".into());
    };
    assert!(group.check(&resolved(group, &[])).is_none());
    assert!(
        group
            .check(&resolved(
                group,
                &[u32::try_from(text.find("Used").ok_or("used")?)?]
            ))
            .is_none()
    );
    let second = u32::try_from(text.find("Second").ok_or("second")?)?;
    let first = u32::try_from(text.find("First").ok_or("first")?)?;
    assert_eq!(
        group
            .check(&resolved(group, &[second, first]))
            .ok_or("missing")?
            .range
            .start(),
        first.into()
    );
    assert!(parse(&format!("{text} mod child;")).is_empty());
    assert!(parse(&format!("{text} include!(\"generated.rs\");")).is_empty());
    Ok(())
}
