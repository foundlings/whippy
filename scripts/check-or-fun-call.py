"""Compare handwritten eager fallback controls with pinned Clippy and Whippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, package

LINT = "clippy::or_fun_call"
SOURCE = Path("corpus/typed/or_fun_call.rs")
POSITIVE_COUNT = 14
GAP_COUNT = 1


def marked(text, marker):
    return {
        line
        for line, source in enumerate(text.splitlines(), 1)
        if source.rstrip().endswith(f"// {marker}")
    }


def reference(directory, text, expected_count, *, level="warning"):
    raw = driver(directory, text, {LINT})
    positives = marked(text, "hit")
    gaps = marked(text, "gap")
    quiet = marked(text, "quiet")
    findings = Counter()
    for (site, _message), count in raw.items():
        findings[site] += count
    expected = Counter(
        {(site, message): count for (site, message), count in raw.items() if site.line in positives}
    )
    positive_starts = Counter(site for site in findings if site.line in positives)
    gap_findings = Counter(site for site in findings if site.line in gaps)
    require(
        "reviewed positive markers",
        expected_count,
        len(positives),
    )
    require(
        "nonzero reviewed positive count",
        expected_count,
        expected.total(),
    )
    require("unresolved evidence gap markers", GAP_COUNT, len(gaps))
    require("pinned unresolved gap count", GAP_COUNT, gap_findings.total())
    require("all driver findings have marked controls", positive_starts + gap_findings, findings)
    require(
        "driver quiet controls",
        Counter(),
        Counter(site for site in findings if site.line in quiet),
    )
    require(
        "driver control levels",
        Counter(
            {
                (Finding(LINT, "main.rs", site.line, site.column, level), message): count
                for (site, message), count in expected.items()
            }
        ),
        expected,
    )
    return raw


def main():
    text = SOURCE.read_text()
    edited = text.replace(
        "with_constructor.unwrap_or(make()); // hit",
        "with_constructor.unwrap_or_else(make); // quiet",
        1,
    )
    if edited == text:
        raise ValueError("missing served eager-to-lazy edit")
    denied_text = text.replace(
        "#![warn(clippy::or_fun_call)]",
        "#![deny(clippy::or_fun_call)]",
        1,
    )
    if denied_text == text:
        raise ValueError("missing fixture lint-level directive")
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        expected = reference(directory, text, POSITIVE_COUNT)
        denied = reference(directory, denied_text, POSITIVE_COUNT, level="error")
        edited_expected = reference(directory, edited, POSITIVE_COUNT - 1)
        if denied != Counter(
            {
                (Finding(site.lint, site.path, site.line, site.column, "error"), message): count
                for (site, message), count in expected.items()
            }
        ):
            raise ValueError("deny profile changed selected driver starts")
        for clippy in (False, True):
            before = check(root, text, {LINT}, expected, clippy=clippy)
            check(root, denied_text, {LINT}, denied, clippy=clippy)
            after = check(root, edited, {LINT}, edited_expected, clippy=clippy)
            compare_served(
                BINARY,
                root,
                directory / f"cache-{clippy}",
                root / "main.rs",
                [(text, before), (edited, after), (text, before)],
                clippy=clippy,
            )
    print("Fourteen handwritten positives, quiet controls and served reversal matched.")


if __name__ == "__main__":
    main()
