use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_unmutated_names_and_quiets_written_mutation() {
    let parsed = SourceFile::parse(
        "const ALWAYS: bool = true; fn f(flag: bool) { while flag { break; } while ALWAYS { break; } let mut live = true; while live { live = false; } }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    assert_eq!(found.len(), 1);
}

#[test]
fn separates_same_named_inner_mutation_from_condition_binding() {
    let parsed = SourceFile::parse(
        "fn mutate(value: &mut i32) { *value += 1; } fn f(mut outer: i32) { while outer < 10 { let mut outer = 0; mutate(&mut outer); } while outer < 10 { outer = 1; let mut outer = 0; mutate(&mut outer); } while outer < 10 { let mut outer = outer; mutate(&mut outer); } while outer < 10 { { let mut outer = 0; mutate(&mut outer); } outer = 1; } }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    assert_eq!(found.len(), 1);
}
