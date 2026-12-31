use crate::{named_arguments_used_positionally::LINT, written};
use ra_ap_syntax::TextSize;

fn ranges(text: &str) -> Vec<ra_ap_syntax::TextRange> {
    written(text)
        .and_then(|invocation| invocation.written)
        .map_or_else(Vec::new, |call| {
            call.checks
                .into_iter()
                .filter(|check| check.lint.name == LINT.name)
                .map(|check| check.range)
                .collect()
        })
}

#[test]
fn uses_single_implicit_or_explicit_value_position_and_names_its_operand() {
    for (text, name) in [
        ("println!(\"{}\", month = 5)", "month"),
        ("print!(\"{0}\", year = 2026)", "year"),
        ("format!(\"{}\", place = \"north\")", "place"),
        ("format_args!(\"{0}\", city = \"south\")", "city"),
    ] {
        let start = text.find(name).map(|index| TextSize::from(index as u32));
        assert_eq!(ranges(text).first().map(|range| range.start()), start);
        assert_eq!(ranges(text).len(), 1);
    }
}

#[test]
fn excludes_named_captures_ordinary_values_and_repeated_positional_uses() {
    for text in [
        "println!(\"{value}\", value = 1)",
        "println!(\"{}\", 1)",
        "println!(\"{0} {0}\", repeated = 1)",
        "println!(\"{value:1$}\", value = 1, width = 2)",
        "println!(\"{:1$}\", \"text\", width = 2)",
        "println!(\"{missing}\", value = 1)",
        "println!(\"{3}\", missing = 1)",
        "println!(\"{0}\", name = 1, unused = 2)",
        "println!(\"{0} {1}\", duplicate = 1, duplicate = 2)",
        "println!(\"{0} {1}\", before_positional = 1, 2)",
        "println!(\"{\", value = 1)",
    ] {
        assert!(ranges(text).is_empty(), "unexpected check for {text}");
    }
}

#[test]
fn excludes_precision_operand_and_keeps_named_value_position() {
    let text = "println!(\"{:.*}\", precision = 2, value = 3)";
    let ranges = ranges(text);
    let start = text
        .find("value =")
        .map(|index| TextSize::from(index as u32));
    assert_eq!(ranges.len(), 1);
    assert_eq!(ranges.first().map(|range| range.start()), start);
}
