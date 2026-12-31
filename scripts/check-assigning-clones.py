"""Compare handwritten clone assignment controls with Clippy and Whippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, package

LINT = "clippy::assigning_clones"
SOURCE = Path("corpus/typed/assigning_clones.rs")
POSITIVE_COUNT = 9
GAP_COUNT = 1


def marked(text, marker):
    return {
        line
        for line, source in enumerate(text.splitlines(), 1)
        if source.rstrip().endswith(f"// {marker}")
    }


def marked_starts(text, lines, path, level):
    source = text.splitlines()
    return Counter(
        Finding(
            LINT,
            path,
            line,
            len(source[line - 1]) - len(source[line - 1].lstrip()) + 1,
            level,
        )
        for line in lines
    )


def reference(directory, text, expected_count, *, level="warning", test_target=None):
    raw = driver(directory, text, {LINT}, test_target=test_target)
    positives = marked(text, "hit")
    gaps = marked(text, "gap")
    quiet = marked(text, "quiet")
    starts = Counter()
    for (site, _message), count in raw.items():
        starts[site] += count
    path = str(test_target or "main.rs")
    positive_starts = Counter({site: count for site, count in starts.items() if site.line in positives})
    gap_starts = Counter({site: count for site, count in starts.items() if site.line in gaps})
    require("positive marker count", expected_count, len(positives))
    require("pinned positive count", expected_count, len(positive_starts))
    require("exact positive driver starts", marked_starts(text, positives, path, level), positive_starts)
    require("unresolved marker count", GAP_COUNT, len(gaps))
    require("exact unresolved driver gap", marked_starts(text, gaps, path, level), gap_starts)
    require("driver quiet controls", Counter(),
            Counter({site: count for site, count in starts.items() if site.line in quiet}))
    require("all driver findings have marked controls", positive_starts + gap_starts, starts)
    require(
        "driver levels",
        Counter({level: len(positive_starts) + len(gap_starts)}),
        Counter(site.level for site in starts.elements()),
    )
    expected = Counter(
        {(site, message): count for (site, message), count in raw.items() if site.line in positives}
    )
    return raw, expected


def main():
    text = SOURCE.read_text()
    edited = text.replace(
        "*mut_thing = value_thing.clone(); // hit",
        "mut_thing.clone_from(&value_thing); // quiet",
        1,
    )
    if edited == text:
        raise ValueError("missing served clone_from edit")
    denied_text = text.replace(
        "#![warn(clippy::assigning_clones)]",
        "#![deny(clippy::assigning_clones)]",
        1,
    )
    if denied_text == text:
        raise ValueError("missing fixture lint-level directive")
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        all_findings, expected = reference(directory, text, POSITIVE_COUNT)
        denied_findings, denied = reference(directory, denied_text, POSITIVE_COUNT, level="error")
        _edited_findings, edited_expected = reference(directory, edited, POSITIVE_COUNT - 1)
        reference(directory, text, POSITIVE_COUNT, test_target="tests.rs")
        if denied_findings != Counter(
            {
                (Finding(site.lint, site.path, site.line, site.column, "error"), message): count
                for (site, message), count in all_findings.items()
            }
        ):
            raise ValueError("deny level changed the pinned driver sites")
        for clippy in (False, True):
            before = check(root, text, {LINT}, expected, clippy=clippy)
            denied_report = check(root, denied_text, {LINT}, denied, clippy=clippy)
            after = check(root, edited, {LINT}, edited_expected, clippy=clippy)
            for report in (before, denied_report):
                if not any(gap.get("kind") == "unanswered" and gap.get("reason") == "unresolved" and gap.get("path") == "main.rs" for gap in report["configuration_gaps"]):
                    raise ValueError("missing explicit unresolved source gap")
            compare_served(
                BINARY,
                root,
                directory / f"cache-{clippy}",
                root / "main.rs",
                [(text, before), (edited, after), (text, before)],
                clippy=clippy,
            )
    print("Nine indexed positives, original controls, unresolved gap and served reversal matched.")


if __name__ == "__main__":
    main()
