"""Compare String addition and self-assignment controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

SOURCE = Path("corpus/typed/string_add_pair.rs")
ADD = "clippy::string_add"
ASSIGN = "clippy::string_add_assign"
NAMES = [ADD, ASSIGN]
UNRESOLVED = '''
#![warn(clippy::string_add, clippy::string_add_assign)]
fn unresolved(value: Missing, suffix: &str) {
    let _ = value + suffix;
}
fn main() {}
'''


def configured(source, add, assign):
    return source.replace("#![warn(clippy::string_add)]", f"#![{add}(clippy::string_add)]", 1).replace(
        "#![allow(clippy::string_add_assign, clippy::assign_op_pattern, unused)]",
        f"#![{assign}(clippy::string_add_assign)]\n#![allow(clippy::assign_op_pattern, unused)]",
        1,
    )


def expected_markers(source, add, assign, level):
    expected = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        if line.rstrip().endswith("// add") and add != "allow":
            expected[ADD, line_number, level] += 1
        if line.rstrip().endswith("// pair"):
            if assign == "allow" and add != "allow":
                expected[ADD, line_number, level] += 1
            elif assign != "allow":
                expected[ASSIGN, line_number, level] += 1
    return expected


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    original = SOURCE.read_text()
    states = (("warn", "allow"), ("allow", "warn"), ("warn", "warn"))
    original_reports = {}

    for add, assign in states:
        for severity in ("warning", "error"):
            add_level = "deny" if severity == "error" and add != "allow" else add
            assign_level = "deny" if severity == "error" and assign != "allow" else assign
            text = configured(original, add_level, assign_level)
            expected = driver(folder, text, NAMES)
            marked = expected_markers(text, add_level, assign_level, severity)
            observed = Counter(
                (site.lint, site.line, site.level)
                for site in locations(expected).elements()
            )
            require(f"raw driver marker counts ({add_level}, {assign_level}, {severity})",
                    marked, observed)
            require(f"raw driver total ({add_level}, {assign_level}, {severity})",
                    sum(marked.values()), sum(locations(expected).values()))
            original_reports[add_level, assign_level] = (text, expected)

    both = configured(original, "warn", "warn")
    edited = both.replace("let _ = plain.clone() + suffix; // add", "plain.push_str(suffix);", 1)
    if edited == both:
        raise ValueError("the String addition edit did not change the source")
    edited_expected = driver(folder, edited, NAMES)
    require("edited warning count", 5, sum(locations(edited_expected).values()))

    for clippy in (False, True):
        for (add, assign), (text, expected) in original_reports.items():
            check(root, text, NAMES, expected, clippy=clippy)

        report = check(root, both, NAMES, original_reports["warn", "warn"][1], clippy=clippy)
        edited_report = check(root, edited, NAMES, edited_expected, clippy=clippy)
        edits(root, (both, report), (edited, edited_report), clippy=clippy)

        report = check(root, UNRESOLVED, NAMES, Counter(), clippy=clippy, options=("--evidence",))
        start = UNRESOLVED.encode().index(b"value + suffix")
        ask = {"span": {"start": start, "end": start + len(b"value")},
               "want": {"string_fact": "owned_string"}}
        answers = [fact["answer"] for fact in report["evidence"]["main.rs"] if fact["ask"] == ask]
        if answers != [{"unavailable": "unknown_type"}]:
            raise ValueError(("missing String type evidence", ask, answers))

    print("String addition precedence, type identity, unresolved gap, and edit matched")
