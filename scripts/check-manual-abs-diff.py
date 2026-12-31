"""Compare original manual absolute difference controls and served reversal."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, package, require

LINT = "clippy::manual_abs_diff"
NAMES = {LINT}
SOURCE_PATH = Path("corpus/typed/manual_abs_diff.rs")
SOURCE = SOURCE_PATH.read_text()
UNRESOLVED = '''
#![warn(clippy::manual_abs_diff)]
fn unresolved(right: usize) -> usize {
    if missing_left > right { missing_left - right } else { right - missing_left }
}
fn main() {}
'''
MESSAGE = "manual absolute difference pattern without using `abs_diff`"


def expected(source: str, severity: str) -> Counter:
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "// lint" in line:
            start = line.index("if", 0, line.index("// lint"))
            findings[(Finding(LINT, "main.rs", number, start + 1, severity), MESSAGE)] += 1
    return findings


def require_unresolved(report: dict, source: str) -> None:
    start = source.encode().index(b"missing_left")
    ask = {"span": {"start": start, "end": start + len(b"missing_left")}, "want": "type"}
    answers = [fact["answer"] for fact in report["evidence"]["main.rs"] if fact["ask"] == ask]
    if answers != [{"unavailable": "unknown_type"}]:
        raise ValueError(("the exact unresolved operand Type fact is missing", ask, answers))


def main() -> None:
    require("positive marker count", 6, SOURCE.count("// lint"))
    require("quiet marker count", 8, SOURCE.count("// quiet"))
    changed = SOURCE.replace(
        "let _ = if 5 > high { 5 - high } else { high - 5 }; // lint",
        "let _ = 1usize; // repaired",
        1,
    )
    if changed == SOURCE:
        raise ValueError("the edit did not replace one marked absolute difference")

    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        driver_folder = folder / "driver"
        driver_folder.mkdir()
        root = package(folder)
        for level in ("warn", "deny"):
            severity = "warning" if level == "warn" else "error"
            before = SOURCE.replace("#![warn(", f"#![{level}(", 1)
            after = changed.replace("#![warn(", f"#![{level}(", 1)
            wanted = expected(before, severity)
            changed_wanted = expected(after, severity)
            require(f"{level} positive marker count", 6, sum(wanted.values()))
            require(f"{level} repaired marker count", 5, sum(changed_wanted.values()))
            pinned = driver(driver_folder, before, NAMES)
            require(f"pinned {level} exact raw findings and messages", wanted, pinned)
            changed_pinned = driver(driver_folder, after, NAMES)
            require(f"pinned repaired {level} exact raw findings and messages", changed_wanted, changed_pinned)

            for clippy in (False, True):
                report = check(root, before, NAMES, pinned, messages=True, clippy=clippy)
                changed_report = check(root, after, NAMES, changed_pinned, messages=True, clippy=clippy)
                unresolved = check(
                    root, UNRESOLVED, NAMES, Counter(), clippy=clippy, options=("--evidence",)
                )
                require_unresolved(unresolved, UNRESOLVED)
                edits(root, (before, report), (after, changed_report), (before, report), clippy=clippy)

    print("Manual abs diff original, type evidence and served reversal matched")


if __name__ == "__main__":
    main()
