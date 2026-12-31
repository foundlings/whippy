"""Compare function-pointer casts with the pinned driver and served scans."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, package, require

NAMES = {
    "clippy::fn_to_numeric_cast",
    "clippy::fn_to_numeric_cast_with_truncation",
}
SOURCE_PATH = Path("corpus/typed/fn_to_numeric_casts.rs")
SOURCE = SOURCE_PATH.read_text()
UNRESOLVED = '''
#![warn(clippy::fn_to_numeric_cast)]
fn unresolved() { let _ = missing_callback as i64; }
fn main() {}
'''


def expected(source, level):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        marker = next((value for value in ("// trunc", "// wide") if value in line), None)
        if marker is None:
            continue
        expression = line[:line.index(marker)].strip().removeprefix("let _ = ").removesuffix(";")
        operand, target = expression.split(" as ", 1)
        truncates = marker == "// trunc"
        lint = "clippy::fn_to_numeric_cast_with_truncation" if truncates else "clippy::fn_to_numeric_cast"
        message = f"casting function pointer `{operand}` to `{target}`"
        if truncates:
            message += ", which truncates the value"
        findings[(Finding(lint, "main.rs", number, line.index(operand) + 1, level), message)] += 1
    return findings


def require_unresolved(report):
    gaps = [gap for gap in report["configuration_gaps"]
            if gap["kind"] == "unanswered" and gap["path"] == "main.rs"
            and gap["reason"] == "unknown_type"]
    if report["outcome"] != "incomplete" or len(gaps) != 1:
        raise ValueError(("unresolved cast type was not retained as one exact evidence gap", gaps))
    if any(item["code"] in NAMES for item in report["diagnostics"]):
        raise ValueError("unresolved cast type produced a function-cast lint")


def main():
    require("explicit warning marker count", 14, SOURCE.count("// trunc") + SOURCE.count("// wide"))
    require("explicit negative marker count", 7, SOURCE.count("// quiet"))
    SCRATCH = Path("scratch")
    SCRATCH.mkdir(exist_ok=True)
    repaired = SOURCE.replace("callback as i64; // wide", "callback as usize;", 1)
    if repaired == SOURCE:
        raise ValueError("the served edit did not replace a selected cast")

    for level in ("warn", "deny"):
        severity = "warning" if level == "warn" else "error"
        before = SOURCE.replace("#![warn(", f"#![{level}(", 1)
        after = repaired.replace("#![warn(", f"#![{level}(", 1)
        wanted = expected(before, severity)
        repaired_wanted = expected(after, severity)
        require(f"{level} exact marker starts", 14, sum(wanted.values()))
        require(f"{level} repaired marker starts", 13, sum(repaired_wanted.values()))
        with TemporaryDirectory(dir=SCRATCH) as temporary:
            folder = Path(temporary).resolve()
            driver_folder = folder / "driver"
            driver_folder.mkdir()
            root = package(folder)
            pinned = driver(driver_folder, before, NAMES)
            require(f"pinned {level} raw findings and messages", wanted, pinned)
            repaired_pinned = driver(driver_folder, after, NAMES)
            require(f"pinned repaired {level} raw findings and messages", repaired_wanted, repaired_pinned)
            for clippy in (False, True):
                report = check(root, before, NAMES, pinned, clippy=clippy)
                changed = check(root, after, NAMES, repaired_pinned, clippy=clippy)
                check(root, before.replace("#![warn(", "#![deny(", 1), NAMES,
                      driver(driver_folder, before.replace("#![warn(", "#![deny(", 1), NAMES),
                      clippy=clippy)
                unresolved = check(root, UNRESOLVED, NAMES, Counter(), clippy=clippy,
                                   options=("--evidence",))
                require_unresolved(unresolved)
                edits(root, (before, report), (after, changed), (before, report), clippy=clippy)

    print("Function cast original controls, evidence gap and served reversal matched")


if __name__ == "__main__":
    main()
