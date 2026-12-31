use crate::{recursive_format_impl::LINT, written_source};

#[test]
fn requires_matching_format_trait_and_self_formatting() {
    let count = |text| {
        written_source(text)
            .iter()
            .flat_map(|invocation| invocation.written.iter())
            .flat_map(|call| &call.checks)
            .filter(|check| check.lint.name == LINT.name)
            .count()
    };
    assert_eq!(
        count(
            "struct Item; impl std::fmt::Display for Item { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, \"{}\", self.to_string()) } }"
        ),
        1
    );
    assert_eq!(
        count(
            "struct Item; impl std::fmt::Debug for Item { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, \"{:?}\", self) } }"
        ),
        1
    );
    assert_eq!(
        count(
            "struct Item; impl std::fmt::Display for Item { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, \"{}\", **&&*self) } }"
        ),
        1
    );
    assert_eq!(
        count(
            "struct Item; impl std::fmt::Display for Item { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, \"{}\", &&**&&*self) } }"
        ),
        1
    );
    assert_eq!(
        count(
            "struct Item; impl std::fmt::Display for Item { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, \"{}\", &**self) } }"
        ),
        0
    );
    assert_eq!(
        count(
            "struct Item; impl std::fmt::Display for Item { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, \"{}\", **self) } }"
        ),
        0
    );
    assert_eq!(
        count("fn fmt(&self) { println!(\"{}\", self.to_string()); }"),
        0
    );
}
