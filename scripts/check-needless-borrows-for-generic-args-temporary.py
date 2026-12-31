"""Compare original temporary String generic-borrow controls with Whippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, package

LINT = "clippy::needless_borrows_for_generic_args"
SOURCE = Path("corpus/typed/needless_borrows_for_generic_args_temporary.rs")
POSITIVE_COUNT = 5


def marked(text, marker):
    return {
        line
        for line, source in enumerate(text.splitlines(), 1)
        if source.rstrip().endswith(f"// {marker}")
    }


def reference(directory, text, expected_count, *, level="warning"):
    raw = driver(directory, text, {LINT})
    positives = marked(text, "hit")
    quiet = marked(text, "quiet")
    findings = Counter()
    for (site, _message), count in raw.items():
        findings[site] += count
    require("reviewed positive markers", expected_count, len(positives))
    require("reviewed quiet controls", 10 - expected_count, len(quiet))
    require("one finding per marked line", Counter(positives),
            Counter(site.line for site in findings.elements()))
    require(
        "exact written borrow starts",
        Counter((line, text.splitlines()[line - 1].index("&") + 1) for line in positives),
        Counter((site.line, site.column) for site in findings.elements()),
    )
    require("driver levels", Counter({level: expected_count}),
            Counter(site.level for site in findings.elements()))
    return raw


def main():
    text = SOURCE.read_text()
    edited = text.replace(
        'takes_text(&"text".to_owned()); // hit',
        'takes_text("text".to_owned()); // quiet',
        1,
    )
    if edited == text:
        raise ValueError("missing served temporary-borrow edit")
    denied_text = text.replace(
        "#![warn(clippy::needless_borrows_for_generic_args)]",
        "#![deny(clippy::needless_borrows_for_generic_args)]",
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
            unresolved = (
                "#![warn(clippy::needless_borrows_for_generic_args)]\n"
                "fn caller() { unresolved_callee(&String::new()); }\nfn main() {}"
            )
            report = check(root, unresolved, {LINT}, Counter(), clippy=clippy, options=("--evidence",))
            call = "&String::new()"
            start = unresolved.encode().index(call.encode())
            span = {"start": start, "end": start + len(call.encode())}
            answers = [fact["answer"] for fact in report["evidence"]["main.rs"]
                       if fact["ask"] == {"span": span, "want": "temporary_generic_borrow"}]
            if answers != [{"unavailable": "unresolved"}]:
                raise ValueError(("unresolved evidence", span, answers))
    print("Five handwritten temporary-borrow positives, controls and served reversal matched.")


if __name__ == "__main__":
    main()
