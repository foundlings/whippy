"""Compare direct layout diagnostics with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SOURCE = Path("corpus/layout/main.rs")
SITES = {
    "empty_line_after_outer_attr": [(5, 1)],
    "empty_line_after_doc_comments": [(17, 1)],
    "suspicious_assignment_formatting": [(29, 11)],
    "suspicious_unary_op_formatting": [(31, 14)],
    "possible_missing_else": [(34, 39)],
    "suspicious_else_formatting": [(38, 16)],
    "possible_missing_comma": [(47, 11)],
}
NAMES = {f"clippy::{name}" for name in SITES}


def expected(*, override=False):
    return Counter(
        Finding(f"clippy::{name}", SOURCE.name, line, column,
                "error" if (name == "possible_missing_comma") != override else "warning")
        for name, sites in SITES.items() for line, column in sites
    )


def verify(directory):
    root = package(directory)
    original = SOURCE.read_text()
    override = ", ".join(sorted(NAMES))
    allowed = original.replace("#![allow(dead_code, unused_assignments)]",
                               f"#![allow(dead_code, unused_assignments, {override})]")
    comma = "clippy::possible_missing_comma"
    suspicious = ", ".join(sorted(NAMES - {comma}))
    overridden = original.replace(
        "#![allow(dead_code, unused_assignments)]",
        f"#![allow(dead_code, unused_assignments)] #![deny({suspicious})] #![warn({comma})]",
    )
    changed = original.replace("<=- 8", "<= -8").replace("number =- 7", "number = -7")
    changed_expected = Counter({site: count for site, count in expected().items()
                                if site.line not in (29, 31)})
    variants = [(original, expected()), (allowed, Counter()),
                (overridden, expected(override=True)), (changed, changed_expected)]
    observations = []
    for source, sites in variants:
        reference = driver(directory, source, NAMES)
        require("pinned driver sites", sites, locations(reference))
        observations.append((source, reference))
    reports = [(source, check(root, source, NAMES, reference))
               for source, reference in observations]
    edits(root, reports[0], reports[3])
    print("layout controls matched exact sites and levels and the reversed served report")


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        verify(Path(temporary).resolve())
