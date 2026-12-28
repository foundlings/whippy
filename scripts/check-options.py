#!/usr/bin/env python3
"""Compare direct Option and Result transformations with the pinned driver."""

from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package

CASES = (
    ("map_or_identity", "value.map_or(19, |input| input)", "value.map_or(19, |input| input + 1)", "value.map_or"),
    ("map_or_identity", "outcome.map_or(19, std::convert::identity)", "outcome.map_or(19, plus)", "outcome.map_or"),
    ("option_map_or_none", "value.map_or(None, |input| Some(input + 1))", "value.map_or(Some(19), |input| Some(input + 1))", "value.map_or"),
    ("result_map_or_into_option", "outcome.map_or(None, Some)", "outcome.map_or(None, |input| Some(input))", "outcome.map_or"),
    ("result_map_or_into_option", "outcome.map_or_else(|_| { None }, Some)", "outcome.map_or_else(|_| Some(19), Some)", "outcome.map_or_else"),
    ("option_filter_map", "nested.filter(Option::is_some).map(Option::unwrap)", "nested.filter(Option::is_some).map(|input| input.unwrap().abs())", "filter"),
    ("option_filter_map", "[value].into_iter().filter(|item| item.is_some()).map(|item| item.unwrap())", "[value].into_iter().filter(|item| item.is_some()).map(|item| item.unwrap_or(19))", "filter"),
    ("bind_instead_of_map", "value.and_then(Some)", "value.and_then(|input| if input > 0 { Some(input) } else { None })", "value.and_then"),
    ("bind_instead_of_map", "outcome.and_then(|input| { let next = input + 1; Ok(next) })", "outcome.and_then(|input| if input > 0 { Ok(input) } else { Err(19) })", "outcome.and_then"),
    ("bind_instead_of_map", "outcome.or_else(|input| if input > 0 { Err(input) } else { Err(19) })", "outcome.or_else(|input| if input > 0 { Ok(input) } else { Err(19) })", "outcome.or_else"),
    ("some_filter", "Some(11).filter(|_ignored| enabled)", "Some(11).filter(|input| *input > 0)", "Some(11)"),
    ("unnecessary_map_on_constructor", "Option::Some(11).map(plus)", "Option::Some(11).map(|input| input + 1)", "Option::Some"),
    ("unnecessary_map_on_constructor", "Result::<i32, i32>::Err(11).map_err(plus)", "Result::<i32, i32>::Ok(11).map_err(plus)", "Result"),
    ("or_then_unwrap", "value.or(Some(19)).unwrap()", "value.or(None).unwrap()", "or(Some"),
    ("or_then_unwrap", "outcome.or(Ok::<_, i32>(19)).unwrap()", "outcome.or(Err(19)).unwrap()", "or(Ok"),
    ("option_zip_none", "value.zip(None::<u8>)", "value.zip(Some(19_u8))", "value.zip"),
    ("option_zip_none", "Option::zip(None::<u8>, value)", "Option::zip(Some(19_u8), value)", "Option::zip"),
)
NAMES = {f"clippy::{name}" for name, *_ in CASES}


def source():
    lines = [
        "#![allow(dead_code, unused_variables)]",
        "fn plus(input: i32) -> i32 { input + 1 }",
        "struct Custom;",
        "impl Custom { fn zip(self, _: Option<u8>) {} fn map_or(self, _: i32, _: fn(i32) -> i32) {} }",
        "fn custom() { Custom.zip(None); Custom.map_or(1, |input| input); }",
        "fn shadowed(value: Option<i32>) {",
        "    const NONE: Option<i32> = Option::Some(1);",
        "    use NONE as None;",
        "    let _ = value.zip(None);",
        "    let _ = value.map_or(None, Some);",
        "    fn wrap(input: i32) -> Option<i32> { Option::Some(input + 1) }",
        "    use wrap as Some;",
        "    let _ = value.and_then(|input| Some(input));",
        "    let _ = Some(1).filter(|_| false);",
        "    let _ = wrap(1).map(plus);",
        "    let _ = value.or(Some(1)).unwrap();",
        "}",
    ]
    expected = Counter()
    for attr, level, positive in (("", "warning", True), ("allow", None, True),
                                  ("deny", "error", True), ("", None, False)):
        lines.append(f"fn cases_{len(lines)}(")
        lines.extend(("    value: Option<i32>, nested: Option<Option<i32>>,",
                      "    outcome: Result<i32, i32>, enabled: bool,", ") {"))
        for name, hit, miss, anchor in CASES:
            if attr:
                lines.append(f"    #[{attr}(clippy::{name})]")
            line = f"    let _ = {hit if positive else miss};"
            lines.append(line)
            if level:
                expected[Finding(f"clippy::{name}", "main.rs", len(lines),
                                 line.index(anchor) + 1, level)] += 1
        lines.append("}")
    lines.append("fn main() {}")
    return "\n".join(lines) + "\n", expected


def main():
    initial, initial_sites = source()
    changed = initial.replace("value.map_or(19, |input| input);", "value.map_or(19, plus);")
    edited_sites = Counter({site: count for site, count in initial_sites.items()
                            if site.lint != "clippy::map_or_identity" or site.line not in {
                                line for line, text in enumerate(initial.splitlines(), 1)
                                if "value.map_or(19, |input| input);" in text}})
    with TemporaryDirectory(dir=Path("scratch").resolve()) as directory:
        scratch = Path(directory)
        root = package(scratch)
        initial_reference = driver(scratch, initial, NAMES)
        edited_reference = driver(scratch, changed, NAMES)
        assert locations(initial_reference) == initial_sites, (locations(initial_reference) - initial_sites,
                                                               initial_sites - locations(initial_reference))
        assert locations(edited_reference) == edited_sites
        print(f"Pinned driver matched {sum(initial_sites.values())} initial and {sum(edited_sites.values())} edited sites",
              flush=True)
        initial_report = check(root, initial, NAMES, initial_reference)
        edited_report = check(root, changed, NAMES, edited_reference)
        edits(root, (initial, initial_report), (changed, edited_report))
        print("Whippy matched the pinned driver and complete served edit and reversal reports")


if __name__ == "__main__":
    main()
