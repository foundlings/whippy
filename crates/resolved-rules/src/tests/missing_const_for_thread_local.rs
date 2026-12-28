use super::*;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Fact, Provenance};

fn sites(source: &str) -> Vec<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| Site::lower(&node))
        .collect()
}

fn reports(site: &Site, origin: Origin, path: &str) -> bool {
    let ask = site.question();
    let facts = [Fact {
        ask,
        answer: Answer::Definition(Definition::Macro {
            origin,
            path: path.to_owned(),
            listed: None,
        }),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect::<Facts>();
    site.check(&facts).is_some()
}

#[test]
fn reports_only_simple_initializers_for_the_standard_macro() {
    let found = sites("thread_local! { static LOCAL: u32 = 1; static READY: u32 = const { 2 }; }");
    assert_eq!(found.len(), 1);
    if let Some(site) = found.first() {
        assert!(reports(site, Origin::Builtin, "std::thread_local"));
        assert!(!reports(site, Origin::Local, "local::thread_local"));
    }
}
