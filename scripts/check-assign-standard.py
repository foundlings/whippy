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
ASSIGN_SELECTED = ASSIGN_DRIVER.copy()


def starts(findings):
    return Counter((site.line, site.column) for site, _message in findings.elements())


def require_level(label, findings, expected):
    if any(site.level != expected for site, _message in findings):
        raise ValueError(f"{label} had a non-{expected} finding")


def at(findings, selected):
    return Counter({
        (site, message): count
        for (site, message), count in findings.items()
        if (site.line, site.column) in selected
    })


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

        selected_assign = at(raw_assign, set(ASSIGN_SELECTED))
        selected_string = raw_string
        selected_negative = Counter()
        for text, expected in (
            (assign, selected_assign),
            (string, selected_string),
            (negative, selected_negative),
        ):
            check(project, text, NAMES, expected, messages=True)
            check(project, text, NAMES, expected, messages=True, clippy=True)

        for text, raw, selected in (
            (assign, raw_assign, set(ASSIGN_SELECTED)),
            (string, raw_string, set(STRING_DRIVER)),
            (negative, raw_negative, set()),
        ):
            denied_text = denied(text)
            denied_raw = driver(root, denied_text, NAMES)
            require("deny changes only severity", starts(raw), starts(denied_raw))
            require_level("deny driver", denied_raw, "error")
            expected = at(denied_raw, selected)
            check(project, denied_text, NAMES, expected, messages=True)
            check(project, denied_text, NAMES, expected, messages=True, clippy=True)

        report = check(project, negative, NAMES, selected_negative, messages=True)
        gaps = [
            gap for gap in report.get("configuration_gaps", [])
            if gap.get("kind") == "unanswered"
            and gap.get("name") == LINT
            and gap.get("path") == "main.rs"
            and gap.get("reason") == "unknown_type"
        ]
        if report.get("outcome") != "incomplete" or len(gaps) != 1 or gaps[0].get("count") != 1:
            raise ValueError(f"generic operator evidence was not recorded as unanswered: {gaps}")

        assign_repair = assign.replace('    text = text + " right";', '    text += " right";', 1)
        raw_repair = driver(root, assign_repair, NAMES)
        repaired_expected = at(raw_repair, set(ASSIGN_SELECTED) - {(16, 5)})
        original_report = check(project, assign, NAMES, selected_assign, messages=True)
        repaired_report = check(project, assign_repair, NAMES, repaired_expected, messages=True)
        edits(project, (assign, original_report), (assign_repair, repaired_report))
        original_clippy = check(project, assign, NAMES, selected_assign, messages=True, clippy=True)
        repaired_clippy = check(
            project, assign_repair, NAMES, repaired_expected, messages=True, clippy=True
        )
        edits(
            project,
            (assign, original_clippy),
            (assign_repair, repaired_clippy),
            clippy=True,
        )

        string_repair = string.replace('    text = text + ".";', '    text += ".";', 1)
        string_repaired = driver(root, string_repair, NAMES)
        string_expected = at(string_repaired, {(9, 5)})
        string_report = check(project, string, NAMES, selected_string, messages=True)
        string_repaired_report = check(
            project, string_repair, NAMES, string_expected, messages=True
        )
        edits(project, (string, string_report), (string_repair, string_repaired_report))
        string_clippy = check(project, string, NAMES, selected_string, messages=True, clippy=True)
        string_repaired_clippy = check(
            project, string_repair, NAMES, string_expected, messages=True, clippy=True
        )
        edits(
            project,
            (string, string_clippy),
            (string_repair, string_repaired_clippy),
            clippy=True,
        )


if __name__ == "__main__":
    main()
