"""Compare original double_parens controls across local macro sites."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

NAME = "clippy::double_parens"
NAMES = {NAME}
SOURCE_PATHS = (
    Path("corpus/typed/double_parens_macro.rs"),
    Path("corpus/typed/double_parens_macro_multiplicity.rs"),
)
GAP = (
    "macro expansions, repetition-dependent expressions, ambiguous or shadowed macro identities, "
    "and fixes remain unchecked"
)


def expected(source, anchors, level):
    findings = Counter()
    for owner, expression, count in anchors:
        owner_start = source.index(owner)
        offset = source.index(expression, owner_start)
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        findings[Finding(NAME, "main.rs", line, column, level)] += count
    return findings


def main():
    sources = [path.read_text() for path in SOURCE_PATHS]
    anchor_sets = (
        (
            ("let _ = ((0))", "((0))", 1),
            ("consume(", "((0))", 1),
            ("Dummy.method(", "((0))", 1),
            ("fn main()", "((1, 2))", 1),
            ("fn main()", "(())", 1),
            ("let _ = ((vec![1, 2]))", "((vec![1, 2]))", 1),
            ("consume((vec![1, 2]))", "((vec![1, 2]))", 1),
            ("Dummy.method(", "((vec![1, 2]))", 1),
            ("assert_eq!(", "((1, 2))", 1),
            ("macro_rules! single_template", "((100))", 1),
            ("macro_rules! templates", "((5))", 2),
            ("identity(", "(5)", 2),
        ),
        (("macro_rules! repeated_invocation", "((9))", 2),),
    )
    with TemporaryDirectory(dir="scratch") as temporary:
        root = package(Path(temporary).resolve())
        for source, path, anchors in zip(sources, SOURCE_PATHS, anchor_sets, strict=True):
            project_source = source.replace("#![warn(clippy::double_parens)]", "", 1)
            if project_source == source:
                raise ValueError(("missing source severity marker", path))
            driver_findings = locations(
                driver(root.parent, source, NAMES)
            )
            expected_warning = expected(source, anchors, "warning")
            require(f"pinned starts and invocation multiplicity for {path}",
                    expected_warning, driver_findings)
            denied = source.replace("#![warn(clippy::double_parens)]",
                                    "#![deny(clippy::double_parens)]", 1)
            denied_findings = locations(driver(root.parent, denied, NAMES))
            require(f"pinned denied starts for {path}",
                    expected(source, anchors, "error"), denied_findings)
            project = root / "main.rs"
            before = check(root, project_source, NAMES, driver_findings)
            check(root, project_source, NAMES, driver_findings, clippy=True)
            denied_project = denied.replace(
                "#![deny(clippy::double_parens)]", "", 1)
            check(root, denied_project, NAMES, expected_warning)
            check(root, denied_project, NAMES, expected_warning, clippy=True)
            repaired = source.replace("((5))", "(5)", 1)
            if repaired == source:
                raise ValueError(("repair edit did not change source", path))
            repaired_findings = locations(driver(root.parent, repaired, NAMES))
            after = check(root, repaired.replace(
                "#![warn(clippy::double_parens)]", "", 1), NAMES, repaired_findings)
            edits(root, (project_source, before),
                  (repaired.replace("#![warn(clippy::double_parens)]", "", 1), after))
            clippy_after = check(root, repaired.replace(
                "#![warn(clippy::double_parens)]", "", 1), NAMES,
                repaired_findings, clippy=True)
            edits(root, (project_source, before),
                  (repaired.replace("#![warn(clippy::double_parens)]", "", 1),
                   clippy_after), clippy=True)
    print(f"Original macro controls match. Remaining gap: {GAP}.")


if __name__ == "__main__":
    main()
