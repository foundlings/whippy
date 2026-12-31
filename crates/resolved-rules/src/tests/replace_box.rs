use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, StandardItem, Want};

fn accepted(body: &str, box_constructor: bool) -> bool {
    let source = format!("fn check(mut x: String) {{ {body} }}");
    let site = SourceFile::parse(&source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::lower(&node));
    let Some(site) = site else {
        return false;
    };
    let facts = site
        .asks()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Holds(
                matches!(
                    ask.want,
                    Want::SizedBox | Want::StandardItem(StandardItem::DefaultMethod)
                ) || (ask.want == Want::StandardItem(StandardItem::BoxNew) && box_constructor),
            ),
        })
        .collect::<Facts>();
    site.check(&facts).is_some()
}

fn source_has_site(source: &str) -> bool {
    SourceFile::parse(source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .any(|node| super::lower(&node).is_some())
}

#[test]
fn recognizes_positive_and_rejects_nearby_negative() {
    assert!(accepted(r###"*x = Box::new(String::new());"###, true));
    assert!(accepted(r###"x = Box::new(String::new());"###, true));
    assert!(accepted(r###"x = Default::default();"###, false));
    assert!(accepted(r###"x = Box::default();"###, false));
    assert!(!accepted(r###"x = String::new();"###, false));
    assert!(!accepted(
        r###"let previous = x; x = Box::new(String::new());"###,
        true,
    ));
    assert!(!accepted(
        r###"let late: Box<String>; late = Default::default();"###,
        false,
    ));
    assert!(!accepted(r###"*x = Box::new([1; 2]);"###, true));
}

#[test]
fn discarded_local_place_remains_live() {
    assert!(source_has_site(
        "fn check(mut place: Box<String>) { let _ = place; place = Box::new(String::new()); }"
    ));
    assert!(source_has_site(
        "fn check(mut place: Box<String>) { _ = place; place = Box::new(String::new()); }"
    ));
}

#[test]
fn actual_local_move_makes_replacement_inapplicable() {
    assert!(!source_has_site(
        "fn check(mut place: Box<String>) { let moved = place; place = Box::new(String::new()); }"
    ));
    assert!(!source_has_site(
        "fn check(mut place: Box<String>) { drop(place); place = Box::new(String::new()); }"
    ));
}

#[test]
fn nearest_local_binding_starts_a_new_place_scope() {
    assert!(source_has_site(
        "fn check(mut place: Box<String>) { let moved = place; let mut place = Box::new(String::new()); place = Box::new(String::new()); }"
    ));
}

#[test]
fn discarded_and_borrowed_field_places_remain_live() {
    let prefix = "struct Holder { data: Box<String> } fn check(mut holder: Holder) { ";
    assert!(source_has_site(&format!(
        "{prefix}let _ = holder.data; holder.data = Box::new(String::new()); }}"
    )));
    assert!(source_has_site(&format!(
        "{prefix}let ref already = holder.data; holder.data = Box::new(String::new()); }}"
    )));
}

#[test]
fn actual_field_move_makes_replacement_inapplicable() {
    assert!(!source_has_site(
        "struct Holder { data: Box<String> } fn check(mut holder: Holder) { let moved = holder.data; holder.data = Box::new(String::new()); }"
    ));
    assert!(!source_has_site(
        "struct Holder { data: Box<String> } fn check(mut holder: Holder) { drop(holder.data); holder.data = Box::new(String::new()); }"
    ));
    assert!(!source_has_site(
        "struct Holder { data: Box<String> } fn check(mut holder: Holder) { let _moved = holder.data; holder.data = Box::new(String::new()); }"
    ));
}

#[test]
fn preserves_the_following_path_statement_exclusion() {
    assert!(!source_has_site(
        "fn check() { let mut place = Box::new(String::new()); place = Box::new(String::new()); place; }"
    ));
}
