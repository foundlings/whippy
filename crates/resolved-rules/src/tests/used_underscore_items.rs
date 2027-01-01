use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn sites(source: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

#[test]
fn asks_about_written_underscore_item_uses() {
    let source = r#"
fn _work() {}
const _NUM: u8 = 0;
static _DATA: u8 = 0;
struct _Tag;
enum Kind { _Hidden }
struct Thing;
impl Thing { fn _run(self) {} }
fn main() {
    let _local = 1;
    let _ = _work;
    _work();
    let _ = _NUM;
    let _ = _DATA;
    let _ = _Tag;
    let _ = _Tag {};
    let _ = Kind::_Hidden;
    let _ = Thing::_run;
    Thing._run();
    let _ = _local;
    fn __skip() {}
    __skip();
}
"#;
    let sites = sites(source);
    assert_eq!(sites.len(), 10);
    assert!(
        sites
            .iter()
            .all(|site| site.ask().want == Want::UnderscoreItemUse)
    );
    let reported = sites
        .iter()
        .map(|site| {
            let facts = Facts::from_iter([Fact {
                ask: site.ask(),
                provenance: Provenance::Source,
                answer: Answer::Holds(
                    source
                        .get(usize::from(site.range.start())..usize::from(site.range.end()))
                        .is_some_and(|text| !text.contains("_local")),
                ),
            }]);
            site.check(&facts).is_some()
        })
        .collect::<Vec<_>>();
    assert_eq!(reported.into_iter().filter(|reported| *reported).count(), 9);
}

#[test]
fn ignores_macro_generated_and_double_underscore_item_uses() {
    let source = r#"
macro_rules! generated { () => { fn _hidden() {} _hidden(); } }
fn __skip() {}
fn main() { __skip(); generated!(); }
"#;
    assert!(sites(source).is_empty());
}
