use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn count(source: &str) -> usize {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let mut sites = super::Sites::default();
    for node in parsed.tree().syntax().descendants() {
        sites.observe(&node);
    }
    let mut found = Vec::new();
    sites.finish(&mut found);
    found.len()
}

#[test]
fn finds_simple_binding_and_skips_direct_mutation() {
    assert_eq!(count("fn f() { let mut value = 1; let _ = value; }"), 1);
    assert_eq!(count("fn f() { let mut value = 1; value += 1; }"), 0);
    assert_eq!(
        count("fn f() { let mut value = Vec::new(); value.push(1); }"),
        0
    );
}

#[test]
fn ignores_trivia_and_detects_writes_to_places() {
    assert_eq!(count("fn f(){let mut x=1; x*=3; let _=x;}"), 0);
    assert_eq!(count("fn f(){let mut x=1; let _=x == 3;}"), 1);
    assert_eq!(count("fn f(){let mut x=1; let _=&mut /* note */ x;}"), 0);
    assert_eq!(count("fn f(){let mut x=[1]; x[0]=2;}"), 0);
    assert_eq!(count("fn f(){let mut x=1; /* x = 3 */ let _=x;}"), 1);
    assert_eq!(
        count("fn f(){let mut x=1; let mut xx=7; xx = 3; let _=(x,xx);}"),
        1
    );
}
