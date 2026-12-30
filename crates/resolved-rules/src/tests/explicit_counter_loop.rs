use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn counter_needs_local_zero_initializer() {
    let source = SourceFile::parse(
        "fn f(xs: &[u8]) { let mut count = 0; for _ in xs { count += 1; } for x in xs { let _ = x; } }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
}

#[test]
fn later_reads_and_conditional_mutations_disqualify_a_counter() {
    for body in [
        "if flag { i += 1; }",
        "if flag { continue; } i += 1;",
        "i += 1; log(i);",
        "i += 1; println!(\"{i}\");",
        "i += 1; i += 1;",
        "let mut i = 0; i += 1;",
        "let x = &mut i; i += 1;",
        "let Some(x) = v else { i += 1; continue; };",
    ] {
        let source = format!("fn f() {{ let mut i = 0; for v in values {{ {body} }} }}");
        let file = SourceFile::parse(&source, Edition::Edition2024).tree();
        assert!(
            file.syntax()
                .descendants()
                .all(|n| Site::lower(&n).is_empty()),
            "{body}"
        );
    }
}

#[test]
fn counter_scope_ends_at_a_new_declaration() {
    let file = SourceFile::parse(
        "fn f() { let mut i=0; for _ in xs {i+=1;} let mut i=5; for _ in ys {i+=1;} use_it(i); }",
        Edition::Edition2024,
    )
    .tree();
    let names: Vec<_> = file
        .syntax()
        .descendants()
        .flat_map(|n| Site::lower(&n))
        .map(|site| site.start)
        .collect();
    assert_eq!(names, ["0"]);
}
