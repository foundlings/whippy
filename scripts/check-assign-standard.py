"""Compare selected standard assign-operator shapes with Rust 1.100 Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, package

LINT = "clippy::assign_op_pattern"
NAMES = {LINT}
ASSIGN = Path("corpus/typed/assign_ops.rs")
STRING = Path("corpus/typed/string_add_assign.rs")
NEGATIVE = Path("corpus/typed/assign_standard_negatives.rs")
ASSIGN_DRIVER = Counter({
    (8, 5): 1, (9, 5): 1, (10, 5): 1, (11, 5): 1,
    (12, 5): 1, (16, 5): 1, (20, 5): 1, (23, 5): 1,
})
STRING_DRIVER = Counter({(6, 5): 1, (9, 5): 1})
NEGATIVE_DRIVER = Counter({(44, 5): 1})


def starts(findings):
    return Counter((site.line, site.column) for site, _message in findings.elements())


def require_level(label, findings, expected):
    if any(site.level != expected for site, _message in findings):
        raise ValueError(f"{label} had a non-{expected} finding")


def ask_span(source):
    encoded = source.encode()
    generic = encoded.index(b"fn unresolved<T>")
    expression = b"value = value + rhs;"
    start = encoded.index(expression, generic)
    end = start + len(expression) - 1
    line = encoded[:start].count(b"\n") + 1
    line_start = encoded.rfind(b"\n", 0, start) + 1
    column = start - line_start + 1
    if line != 44 or column != 5:
        raise ValueError(("generic source location changed", line, column))
    return {"start": start, "end": end}, (line, column)


def unanswered_fact(report, span):
    facts = report.get("evidence", {}).get("main.rs", [])
    matches = [
        fact
        for fact in facts
        if fact.get("ask") == {
            "span": span,
            "want": "standard_assign_operator",
        }
    ]
    expected_answer = {"unavailable": "unknown_type"}
    if len(matches) != 1 or matches[0].get("answer") != expected_answer:
        raise ValueError(
            "generic operator did not retain its exact unavailable ask: "
            f"span={span}, matches={matches}"
        )


def denied(text):
    if "#![warn(clippy::assign_op_pattern)]" in text:
        return text.replace(
            "#![warn(clippy::assign_op_pattern)]",
            "#![deny(clippy::assign_op_pattern)]",
            1,
        )
    return "#![deny(clippy::assign_op_pattern)]\n" + text


def main():
    assign = ASSIGN.read_text()
    string = STRING.read_text()
    negative = NEGATIVE.read_text()
    with tempfile.TemporaryDirectory(prefix="assign-standard.", dir="scratch") as name:
        root = Path(name).resolve()
        project = package(root)

        raw_assign = driver(root, assign, NAMES)
        raw_string = driver(root, string, NAMES)
        raw_negative = driver(root, negative, NAMES)
        require("original assign_ops driver starts", ASSIGN_DRIVER, starts(raw_assign))
        require("original string_add_assign driver starts", STRING_DRIVER, starts(raw_string))
        require("typed negative driver starts", NEGATIVE_DRIVER, starts(raw_negative))
        for findings in (raw_assign, raw_string, raw_negative):
            require_level("warning driver", findings, "warning")

        span, _ = ask_span(negative)
        for text, raw in ((assign, raw_assign), (string, raw_string), (negative, raw_negative)):
            denied_text = denied(text)
            denied_raw = driver(root, denied_text, NAMES)
            require("deny changes only severity", starts(raw), starts(denied_raw))
            require_level("deny driver", denied_raw, "error")
            for clippy in (False, True):
                for source, findings in ((text, raw), (denied_text, denied_raw)):
                    if text == negative:
                        report = check(project, source, NAMES, Counter(), clippy=clippy,
                                       options=("--evidence",))
                        unanswered_fact(report, span)
                    else:
                        check(project, source, NAMES, findings, messages=True, clippy=clippy)

        for text, old, new, original, removed in (
            (assign, 'text = text + " right";', 'text += " right";', raw_assign, (16, 5)),
            (string, 'text = text + ".";', 'text += ".";', raw_string, (6, 5)),
        ):
            repaired = text.replace(old, new, 1)
            changed = driver(root, repaired, NAMES)
            require("exact repaired starts", starts(original) - Counter({removed: 1}), starts(changed))
            for clippy in (False, True):
                before = check(project, text, NAMES, original, messages=True, clippy=clippy)
                after = check(project, repaired, NAMES, changed, messages=True, clippy=clippy)
                edits(project, (text, before), (repaired, after), clippy=clippy)


if __name__ == "__main__":
    main()
