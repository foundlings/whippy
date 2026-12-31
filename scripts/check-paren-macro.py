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
    "qualified assertion paths, macro expansions, repetition-dependent expressions, ambiguous "
    "or shadowed macro identities, and fixes remain unchecked"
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


def emitted(expected_driver, source, level):
    """Keep the pinned invocation counts for supported source sites."""
    exclusions = (("let local_expected", "((13, 21))", 1),
                  ("macro_rules! permitted_pattern", "((33))", 1))
    outside_scope = expected(source, [row for row in exclusions if row[0] in source], level)
    return Counter({(site, ""): count for site, count in
                    (expected_driver - outside_scope).items()})


def main():
    sources = [path.read_text() for path in SOURCE_PATHS]
    anchor_sets = (
        (
            ("let _ = ((17))", "((17))", 1),
            ("accept(", "(17)", 1),
            ("ReceiverTarget.receive(", "(17)", 1),
            ("((13, 21))", "((13, 21))", 1),
            ("let _ = (());", "(())", 1),
            ("let _ = ((vec![3, 8]))", "((vec![3, 8]))", 1),
            ("accept((vec![3, 8]))", "(vec![3, 8])", 1),
            ("ReceiverTarget.receive((vec!", "(vec![3, 8])", 1),
            ("assert_eq!(", "((13, 21))", 1),
            ("macro_rules! one_expansion", "((43))", 1),
            ("macro_rules! template_forms", "(())", 2),
            ("macro_rules! template_forms", "((37))", 2),
            ("identity(", "(42)", 2),
            ("let local_expected", "((13, 21))", 1),
            ("macro_rules! permitted_pattern", "((33))", 1),
        ),
        (("macro_rules! alternate_invocation", "((51))", 2),),
    )
    with TemporaryDirectory(dir="scratch") as temporary:
        root = package(Path(temporary).resolve())
        for source, path, anchors in zip(sources, SOURCE_PATHS, anchor_sets, strict=True):
            if "#![warn(clippy::double_parens)]" not in source:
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
            whippy_findings = emitted(driver_findings, source, "warning")
            before = check(root, source, NAMES, whippy_findings)
            clippy_before = check(root, source, NAMES, whippy_findings, clippy=True)
            denied_whippy = emitted(denied_findings, denied, "error")
            check(root, denied, NAMES, denied_whippy)
            check(root, denied, NAMES, denied_whippy, clippy=True)
            edited_token = "((37))" if "((37))" in source else "((51))"
            repaired = source.replace(edited_token, edited_token[1:-1], 1)
            if repaired == source:
                raise ValueError(("repair edit did not change source", path))
            repaired_driver = locations(driver(root.parent, repaired, NAMES))
            repaired_anchors = anchors
            if "((37))" in source:
                repaired_anchors = tuple(
                    anchor for anchor in anchors
                    if anchor[1] not in {"((37))"}
                )
            else:
                repaired_anchors = ()
            require(f"edited pinned starts and multiplicity for {path}",
                    expected(repaired, repaired_anchors, "warning"), repaired_driver)
            repaired_findings = emitted(repaired_driver, repaired, "warning")
            after = check(root, repaired, NAMES, repaired_findings)
            edits(root, (source, before), (repaired, after))
            clippy_after = check(root, repaired, NAMES, repaired_findings, clippy=True)
            edits(root, (source, clippy_before), (repaired, clippy_after), clippy=True)
    print(f"Original macro controls match. Remaining gap: {GAP}.")


if __name__ == "__main__":
    main()
