use ra_ap_syntax::AstNode as _;
use super::Site;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Definition, Fact, Facts, Origin, Owner, Provenance};

#[test]
fn needs_const_standard_nonzero_constructor_shape() {
    let source = SourceFile::parse(
        "const VALUE: std::num::NonZeroU32 = unsafe { std::num::NonZeroU32::new_unchecked(1) };",
        Edition::Edition2024,
    );
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node));
    assert!(site.is_some());
    if let Some(site) = site {
        let fact = Fact {
            ask: site.ask(),
            provenance: Provenance::Source,
            answer: Answer::Definition(Definition::Method {
                owner: Owner::Inherent {
                    origin: Origin::Builtin,
                    path: "num::nonzero::NonZero".to_owned(),
                },
                name: "new_unchecked".to_owned(),
            }),
        };
        assert!(site.check(&Facts::from_iter([fact])).is_some());
    }
}
