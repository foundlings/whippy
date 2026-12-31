use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Constant, Fact, Facts, Provenance};

#[test]
fn reports_only_pointer_discriminants_outside_the_32_bit_range() {
    let parsed = SourceFile::parse(
        "#[repr(usize)] enum U { Large = VALUE, Small = VALUE, Boundary = VALUE }\n\
         #[repr(isize)] enum I { Below = VALUE, Minimum = VALUE, Maximum = VALUE }\n\
         #[repr(u64)] enum F { Large = VALUE }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .flat_map(|node| super::Site::lower(&node))
        .collect();
    let values = [
        4_294_967_296,
        42,
        4_294_967_295,
        -2_147_483_649,
        -2_147_483_648,
        2_147_483_647,
    ];
    assert_eq!(sites.len(), values.len());
    let facts: Facts = sites
        .iter()
        .zip(values)
        .map(|(site, value)| Fact {
            ask: site.question(),
            provenance: Provenance::Source,
            answer: Answer::Constant(Constant::Integer(value)),
        })
        .collect();
    let reports: Vec<_> = sites.iter().filter_map(|site| site.check(&facts)).collect();
    assert_eq!(reports.len(), 2);
}

#[test]
fn reports_only_explicit_pointer_discriminants_outside_the_32_bit_range() {
    let tree = SourceFile::parse(
        "#[repr(usize)] enum U { A = 0x1_0000_0000, B = 0xffff_ffff } #[repr(isize)] enum I { A = -2_147_483_649, B = 2_147_483_647 } #[repr(u64)] enum F { A = 0x1_0000_0000 }",
        Edition::Edition2024,
    )
    .tree();
    let reports: Vec<_> = tree
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .collect();
    assert_eq!(reports.len(), 2);
}
