use crate::operator_site::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn equality_dispatches_only_supported_power_checks() {
    let parsed = SourceFile::parse(
        "fn f(bits:u64, other:u64) {
            let _ = 1 == bits.count_ones();
            let _ = bits & (bits - 1) == 0;
            let _ = bits.count_ones() != 1;
            let _ = bits.count_ones() < 1;
            let _ = bits & (other - 1) == 0;
         }",
        Edition::CURRENT,
    );
    let mut sites = Vec::new();
    for node in parsed.tree().syntax().descendants() {
        Site::lower(&node, &mut sites, || true);
    }
    let replacements: Vec<_> = sites
        .iter()
        .filter_map(Site::power_of_two_edit)
        .map(|edit| edit.replacement)
        .collect();
    assert_eq!(
        replacements,
        ["bits.is_power_of_two()", "bits.is_power_of_two()"]
    );
}
