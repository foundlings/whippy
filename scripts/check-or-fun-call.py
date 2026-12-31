"""Compare handwritten eager fallback controls with pinned Clippy and Whippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, package

LINT = "clippy::or_fun_call"
SOURCE = Path("corpus/typed/or_fun_call.rs")
POSITIVE_COUNT = 17


def marked(text, marker):
    return {
        line
        for line, source in enumerate(text.splitlines(), 1)
        if source.rstrip().endswith(f"// {marker}")
    }


def reference(directory, text, expected_count, *, level="warning"):
    raw = driver(directory, text, {LINT})
    positives = marked(text, "hit")
    findings = Counter()
    for (site, _message), count in raw.items():
        findings[site] += count
    require("reviewed positive markers", expected_count, len(positives))
    require("one finding per marked line", Counter(positives),
            Counter(site.line for site in findings.elements()))
    require("driver levels", Counter({level: expected_count}),
            Counter(site.level for site in findings.elements()))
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
            incomplete = "#![warn(clippy::or_fun_call)]\nfn main() { None::<u8>.unwrap_or(missing()); }"
            unknown = check(root, incomplete, {LINT}, Counter(), clippy=clippy)
            if not any(gap["kind"] == "unanswered" for gap in unknown["configuration_gaps"]):
                raise ValueError("missing gap for unresolved fallback")
    print("Seventeen handwritten positives, quiet controls and served reversal matched.")


if __name__ == "__main__":
    main()
