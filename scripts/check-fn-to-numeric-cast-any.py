"""Compare the opt-in any-width function cast lint and coexisting findings."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, package, require

ANY = "clippy::fn_to_numeric_cast_any"
WIDE = "clippy::fn_to_numeric_cast"
TRUNCATING = "clippy::fn_to_numeric_cast_with_truncation"
NAMES = {ANY, WIDE, TRUNCATING, "unfulfilled_lint_expectations"}
DEFAULT = "fn foo() {} fn main() { let _ = foo as usize; }"

SOURCE_PATH = Path("corpus/typed/fn_to_numeric_cast_any.rs")
SOURCE = SOURCE_PATH.read_text()
UNRESOLVED = """#![warn(clippy::fn_to_numeric_cast_any)]
fn unresolved() { let _ = missing_callback as usize; }
fn main() {}
"""
DISABLED = """#![allow(clippy::fn_to_numeric_cast_any)]
fn unresolved() { let _ = missing_callback as usize; }
fn main() {}
"""


def expected(source, level):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "// any" not in line:
            continue
        expression, marker = line.split("//", 1)
        expression = expression.strip().removeprefix("let _ = ").removesuffix(";")
        operand, target = expression.rsplit(" as ", 1)
        start = line.index(operand) + 1
        if "any" in marker.split():
            message = f"casting function pointer `{operand}` to `{target}`"
            findings[(Finding(ANY, "main.rs", number, start, level), message)] += 1
        if "wide" in marker.split():
            message = f"casting function pointer `{operand}` to `{target}`"
            findings[(Finding(WIDE, "main.rs", number, start, level), message)] += 1
        if "trunc" in marker.split():
            message = f"casting function pointer `{operand}` to `{target}`, which truncates the value"
            findings[(Finding(TRUNCATING, "main.rs", number, start, level), message)] += 1
    return findings


def require_unresolved(report):
    token = b"missing_callback"
    start = UNRESOLVED.encode().index(token)
    ask = {"span": {"start": start, "end": start + len(token)},
           "want": "function_pointer_cast"}
    answers = [fact["answer"] for fact in report["evidence"].get("main.rs", [])
               if fact["ask"] == ask]
    if answers != [{"unavailable": "unresolved"}]:
        raise ValueError(("unresolved function cast evidence", ask, answers))
    if any(item["code"] in NAMES for item in report["diagnostics"]):
        raise ValueError("unresolved operand produced a function cast lint")


def require_disabled_ask(report, source=DISABLED, token=b"missing_callback"):
    start = source.encode().rindex(token)
    span = {"start": start, "end": start + len(token)}
    asks = [fact["ask"] for fact in report["evidence"].get("main.rs", [])
            if fact["ask"]["want"] == "function_pointer_cast"
            and fact["ask"]["span"] == span]
    if asks:
        raise ValueError(("disabled restriction requested semantic evidence", asks))


def main():
    require("typed fixture Any markers", 16, SOURCE.count("// any"))
    require("typed fixture quiet markers", 8, SOURCE.count("// quiet"))
    repaired = SOURCE.replace("let _ = callback as usize; // any",
                              "let _ = callback as fn(); // quiet", 1)
    if repaired == SOURCE:
        raise ValueError("repair did not replace the first function pointer cast")
    SCRATCH = Path("scratch")
    SCRATCH.mkdir(exist_ok=True)
    for level in ("warn", "deny"):
        severity = "warning" if level == "warn" else "error"
        before = SOURCE.replace("#![warn(", f"#![{level}(", 1)
        after = repaired.replace("#![warn(", f"#![{level}(", 1)
        wanted = expected(before, severity)
        repaired_wanted = expected(after, severity)
        require(f"{level} Any and coexisting markers", 27, sum(wanted.values()))
        require(f"{level} repaired markers", 26, sum(repaired_wanted.values()))
        with TemporaryDirectory(dir=SCRATCH) as temporary:
            folder = Path(temporary).resolve()
            driver_folder = folder / "driver"
            driver_folder.mkdir()
            root = package(folder)
            require("default silence", Counter(), driver(driver_folder, DEFAULT, NAMES))
            pinned = driver(driver_folder, before, NAMES)
            require(f"pinned {level} raw sites and messages", wanted, pinned)
            repaired_pinned = driver(driver_folder, after, NAMES)
            require(f"pinned repaired {level} raw sites and messages",
                    repaired_wanted, repaired_pinned)
            for clippy in (False, True):
                default = check(root, DEFAULT, NAMES, Counter(), clippy=clippy,
                                options=("--evidence",))
                require_disabled_ask(default, DEFAULT, b"foo")
                original = check(root, before, NAMES, pinned, messages=True, clippy=clippy)
                changed = check(root, after, NAMES, repaired_pinned,
                                messages=True, clippy=clippy)
                unresolved = check(root, UNRESOLVED, NAMES, Counter(), clippy=clippy,
                                  options=("--evidence",))
                require_unresolved(unresolved)
                disabled = check(root, DISABLED, NAMES, Counter(), clippy=clippy,
                                 options=("--evidence",))
                require_disabled_ask(disabled)
                edits(root, (before, original), (after, changed), (before, original),
                      clippy=clippy)
    print("Any-width function casts, coexisting findings and evidence controls matched.")


if __name__ == "__main__":
    main()
