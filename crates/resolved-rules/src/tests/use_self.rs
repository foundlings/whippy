use super::*;
use ra_ap_syntax::{Edition, SourceFile};

fn count(text: &str) -> usize {
    let file = SourceFile::parse(text, Edition::CURRENT).tree();
    let names = TypeNames::collect(&file);
    file.syntax()
        .descendants()
        .filter_map(|node| {
            Site::lower_signature(&node, &names).or_else(|| Site::lower_expression(&node))
        })
        .count()
}

#[test]
fn skip_value_receiver_and_builtin_return() {
    assert_eq!(count("impl Wrap { fn read(self) -> u8 { self.0 } }"), 0);
}

#[test]
fn retain_receiver_types_and_aliases() {
    assert_eq!(count("impl Wrap { fn make() -> Wrap { Wrap } }"), 2);
    assert_eq!(
        count("type u8 = Wrap; impl Wrap { fn make() -> u8 { Self } }"),
        1
    );
    assert_eq!(
        count("impl Wrap { fn make() -> self::Wrap { self::Wrap } }"),
        2
    );
}
