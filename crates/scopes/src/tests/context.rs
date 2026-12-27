use super::*;
use crate::Scope;
use ra_ap_cfg::CfgOptions;
use ra_ap_syntax::{Edition, SourceFile, TextSize, ast::HasAttrs};
use whippy_levels::{Level, Workspace};

fn scope(text: &str) -> Scope {
    Scope::lower(SourceFile::parse(text, Edition::Edition2024).tree().attrs())
}
fn range(start: u32, end: u32) -> TextRange {
    TextRange::new(TextSize::from(start), TextSize::from(end))
}

#[test]
fn only_matching_inclusions_fulfill_an_outer_expectation() -> Result<(), Box<dyn std::error::Error>>
{
    let levels = Workspace::parse("")?.package("")?;
    let lint = Lint {
        name: "unused_variables",
        groups: &["unused"],
        default: Level::Warn,
    };
    let cfg = CfgOptions::default();
    let outer = scope("#![expect(unused,dead_code)]");
    let inner = scope("#![allow(unused_variables)]");
    let mut root = Context::default();
    root.push(range(10, 60), outer.select(&cfg)?.ok_or("outer")?);
    let mut first = root.child(range(20, 30));
    first.push(range(0, 40), inner.select(&cfg)?.ok_or("inner")?);
    let same_site = range(2, 3);
    assert_eq!(
        first.record(same_site, &levels, &lint),
        Decision::Set(Level::Allow)
    );
    assert_eq!(
        root.child(range(65, 80)).record(same_site, &levels, &lint),
        Decision::Set(Level::Warn)
    );
    assert_eq!(root.assess(|_| Coverage::Complete).count(), 2);
    let second = root.child(range(40, 50));
    assert_eq!(second.record(same_site, &levels, &lint), Decision::Expected);
    assert_eq!(second.assess(|_| Coverage::Complete).count(), 0);
    assert!(
        matches!(root.assess(|_|Coverage::Complete).collect::<Vec<_>>().as_slice(),[Assessment::Unfulfilled(target)] if target.name=="dead_code")
    );
    Ok(())
}

#[test]
fn incomplete_expectations_stay_distinct_from_proven_misses()
-> Result<(), Box<dyn std::error::Error>> {
    let attrs = scope("#![expect(dead_code,unused_variables)]");
    let mut root = Context::default();
    root.push(
        range(0, 100),
        attrs.select(&CfgOptions::default())?.ok_or("disabled")?,
    );
    let results = root
        .assess(|name| {
            if name == "dead_code" {
                Coverage::Incomplete
            } else {
                Coverage::Complete
            }
        })
        .collect::<Vec<_>>();
    assert!(
        matches!(results.as_slice(),[Assessment::Unchecked(a),Assessment::Unfulfilled(b)] if a.name=="dead_code" && b.name=="unused_variables")
    );
    Ok(())
}
