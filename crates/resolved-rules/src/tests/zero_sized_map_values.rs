use super::*;
use ra_ap_syntax::{Edition, SourceFile};

fn count(source: &str) -> usize {
    let file = SourceFile::parse(source, Edition::CURRENT).tree();
    let names = TypeNames::collect(&file);
    file.syntax()
        .descendants()
        .filter_map(|node| lower(&node, &names))
        .count()
}

#[test]
fn unrelated_types_and_calls() {
    assert_eq!(count("fn read(x: Option<u8>) -> u8 { provider::get() }"), 0);
}

#[test]
fn indirect_and_inferred_maps() {
    assert_eq!(
        count("use other::Index as Table; fn f(_: Table) { Table::new(); }"),
        2
    );
    assert_eq!(count("type A = other::Index; fn f(_: A) {}"), 2);
    assert_eq!(count("use other::*; fn f(_: Index) {}"), 1);
}
