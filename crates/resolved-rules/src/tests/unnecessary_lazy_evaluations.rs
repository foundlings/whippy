use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Definition, Fact, Origin, Owner, Provenance, Want};

#[test]
fn lowers_positive_shape_and_rejects_negative_shape() {
    let positive = SourceFile::parse(
        "fn f() { value.unwrap_or_else(|| 4); }",
        Edition::Edition2024,
    );
    let positive_count = positive
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .count();
    assert!(positive_count > 0);
    let negative = SourceFile::parse(
        "fn f() { value.unwrap_or_else(|| build()); }",
        Edition::Edition2024,
    );
    let negative_count = negative
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .count();
    assert_eq!(negative_count, 0);
}

#[test]
fn lowers_non_dropping_paths_and_fields_with_typed_evidence() {
    let source = SourceFile::parse(
        "fn f(value: Option<u8>, named: u8, holder: Holder) { value.unwrap_or_else(|| named); value.unwrap_or_else(|| holder.field); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    for site in sites {
        assert!(site.questions().any(|ask| ask.want == Want::NeedsDrop));
        assert!(site.check(&facts(&site, Some(false))).is_some());
        assert!(site.check(&facts(&site, Some(true))).is_none());
        assert!(site.check(&facts(&site, None)).is_none());
    }
}

#[test]
fn rejects_a_closure_parameter_used_as_its_result() {
    let source = SourceFile::parse(
        "fn f(value: Result<u8, u8>) { value.unwrap_or_else(|error| error); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .count();
    assert_eq!(sites, 0);
}

#[test]
fn rejects_field_values_with_call_or_index_receivers() {
    let source = SourceFile::parse(
        "fn f(value: Option<u8>, items: [Holder; 1]) { value.unwrap_or_else(|| build_holder().field); value.unwrap_or_else(|| items[0].field); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .count();
    assert_eq!(sites, 0);
}

#[test]
fn lowers_the_three_standard_fallback_api_families() {
    let source = SourceFile::parse(
        "fn f(option: Option<u8>, other: Option<u8>, result: Result<u8, u8>, value: u8, slot: &mut Option<u8>) { let _ = option.and_then(|_| other); let _ = option.or_else(|| Some(value)); let _: Result<u8, u8> = result.and_then(|_| Err(value)); let _: Result<u8, u8> = result.or_else(|_| Ok(value)); let _ = slot.get_or_insert_with(|| 2); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 5);
    assert_eq!(
        sites
            .iter()
            .flat_map(super::Site::questions)
            .filter(|ask| matches!(ask.want, Want::StandardItem(_)))
            .count(),
        3
    );
}

#[test]
fn excludes_result_wrappers_owned_by_bind_instead_of_map() {
    let source = SourceFile::parse(
        "fn f(result: Result<u8, u8>) { let _: Result<u8, u8> = result.and_then(|_| Ok(2)); let _: Result<u8, u8> = result.or_else(|_| Err(2)); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::lower(&call))
        .count();
    assert_eq!(sites, 0);
}

fn facts(site: &super::Site, needs_drop: Option<bool>) -> whippy_evidence::Facts {
    site.questions()
        .map(|ask| {
            let answer = if ask.want == Want::Definition {
                Answer::Definition(Definition::Method {
                    owner: Owner::Inherent {
                        origin: Origin::Builtin,
                        path: "option::Option".to_owned(),
                    },
                    name: "unwrap_or_else".to_owned(),
                })
            } else if ask.want == Want::NeedsDrop {
                needs_drop.map_or(
                    Answer::Unavailable(whippy_evidence::Reason::UnknownType),
                    Answer::Holds,
                )
            } else {
                Answer::Unavailable(whippy_evidence::Reason::UnknownType)
            };
            Fact {
                ask,
                answer,
                provenance: Provenance::Source,
            }
        })
        .collect()
}
