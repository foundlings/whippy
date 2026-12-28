use super::{ClosurePolicy, NumericFallback};
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Want;

#[test]
fn separate_only_direct_closure_evidence() {
    let tree = SourceFile::parse(
        "fn f() {
             let value = 1;
             let explicit = || -> f64 { 2.0 };
             let inferred = || 3;
             let future = async || 4;
             let matched = || match 5 { 6 => 7, _ => 8 };
         }",
        Edition::Edition2024,
    )
    .tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| NumericFallback::lower(&node))
        .collect::<Vec<_>>();
    for site in &sites {
        assert_eq!(
            site.question(ClosurePolicy::Independent).want,
            Want::NumericFallback
        );
    }
    assert_eq!(
        sites
            .iter()
            .map(|site| site.question(ClosurePolicy::Clippy).want)
            .collect::<Vec<_>>(),
        [
            Want::NumericFallback,
            Want::ClippyClosureOutputs,
            Want::ClippyClosureOutputs,
            Want::NumericFallback,
            Want::NumericFallback
        ]
    );
}
