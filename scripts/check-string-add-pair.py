"""Compare String addition and self-assignment controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = Path("corpus/typed/string_add_pair.rs")
ADD = "clippy::string_add"
ASSIGN = "clippy::string_add_assign"
NAMES = [ADD, ASSIGN]
UNRESOLVED = '''
#![warn(clippy::string_add, clippy::string_add_assign)]
fn unresolved<T>(value: T, suffix: &str) {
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
            expected[Finding(ADD, "main.rs", line_number, 1, level)] += 1
        if line.rstrip().endswith("// pair"):
            if assign == "allow" and add != "allow":
                expected[Finding(ADD, "main.rs", line_number, 1, level)] += 1
            elif assign != "allow":
                expected[Finding(ASSIGN, "main.rs", line_number, 1, level)] += 1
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
                Finding(site.lint, site.path, site.line, 1, site.level)
                for site in locations(expected).elements()
            )
            require(f"raw driver marker counts ({add_level}, {assign_level}, {severity})",
                    marked, observed)
            require(f"raw driver total ({add_level}, {assign_level}, {severity})",
                    sum(marked.values()), sum(locations(expected).values()))
            if severity == "warning":
                original_reports[add, assign] = (text, expected)

    both = configured(original, "warn", "warn")
    edited = both.replace("let _ = plain.clone() + suffix; // add", "plain.push_str(suffix);", 1)
    if edited == both:
        raise ValueError("the String addition edit did not change the source")
    edited_expected = driver(folder, edited, NAMES)
    require("edited warning count", 5, sum(locations(edited_expected).values()))

    for clippy in (False, True):
        for (add, assign), (text, expected) in original_reports.items():
            check(root, text, NAMES, expected, clippy=clippy)

        deny_both = configured(original, "deny", "deny")
        denied_expected = driver(folder, deny_both, NAMES)
        check(root, deny_both, NAMES, denied_expected, clippy=clippy)

        report = check(root, both, NAMES, original_reports["warn", "warn"][1], clippy=clippy)
        edited_report = check(root, edited, NAMES, edited_expected, clippy=clippy)
        edits(root, (both, report), (edited, edited_report), clippy=clippy)

        unresolved = check(root, UNRESOLVED, NAMES, Counter(), clippy=clippy)
        gaps = [
            gap for gap in unresolved["configuration_gaps"]
            if gap["name"] == ADD and gap["reason"] in {"unknown_type", "unresolved"}
        ]
        if unresolved["outcome"] != "incomplete" or len(gaps) != 1:
            raise ValueError(("missing unresolved String type gap", unresolved["configuration_gaps"]))
        if any(diagnostic["code"] in NAMES for diagnostic in unresolved["diagnostics"]):
            raise ValueError("unresolved String type evidence produced a lint")

    print("String addition precedence, type identity, unresolved gap, and edit matched")
