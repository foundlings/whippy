use crate::{infinite_iter, iterator_map_site::method_control};

#[test]
fn standard_repeat_count() {
    method_control(
        infinite_iter::lower,
        "std::iter::repeat(1).count()",
        Some("std::iter"),
    );
    method_control(
        infinite_iter::lower,
        "std::iter::repeat(1).take(2).count()",
        None,
    );
}

#[test]
fn preserving_adapters_and_terminals() {
    for snippet in [
        "std::iter::repeat(1).filter_map(Some).count()",
        "(0..).zip(0..).count()",
        "std::iter::repeat(1).by_ref().count()",
        "(0..).filter(|_| true).last()",
        "(0..).flat_map(|value| 0..value).product::<usize>()",
    ] {
        method_control(infinite_iter::lower, snippet, Some(snippet));
    }
    method_control(
        infinite_iter::lower,
        "(0..).skip_while(|_| true).count()",
        None,
    );
    method_control(infinite_iter::lower, "(0..).zip(0..5).count()", None);
    method_control(
        infinite_iter::lower,
        "(0..).find(|value| *value == 2)",
        None,
    );
}

#[test]
fn only_standard_collection_targets_are_collectors() {
    method_control(
        infinite_iter::lower,
        "std::iter::repeat(1).collect::<Vec<_>>()",
        Some("std::iter"),
    );
    method_control(
        infinite_iter::lower,
        "let _: std::collections::HashSet<i32> = (0..).collect();",
        Some("(0..)"),
    );
    method_control(
        infinite_iter::lower,
        "std::iter::repeat(1).collect::<CustomSet>()",
        None,
    );
    method_control(
        infinite_iter::lower,
        "struct Custom; impl Custom { fn collect<T>(self) -> T { loop {} } } Custom.collect::<Vec<_>>()",
        None,
    );
}
