"""Compare written raw pointer constness changes with pinned Clippy."""
from collections import Counter
from pathlib import Path
import subprocess
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, package, require

LINT = "clippy::ptr_cast_constness"
MESSAGE = "`as` casting between raw pointers while changing only its constness"
NAMES = {LINT}
SOURCE = Path("corpus/typed/ptr_cast_constness.rs").read_text()
POSITIVE = (
    "(pointer as *mut T)", "mutable as *const U", "*pointer as *mut u32",
    "pointer as *mut u32", "mutable as *const u32",
)


def expected(source, level):
    result = Counter()
    occurrences = [source.index(expression, source.index(owner))
                   for owner, expression in zip(
                       ("fn generic", "fn generic", "fn nested", "fn directions", "fn directions"),
                       POSITIVE)]
    boundary = source.index("pointer as *mut u32", source.index("fn boundary"))
    occurrences.extend((boundary,
                        source.index("mutable as *const u32", source.index("fn boundary"))))
    for offset in occurrences:
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        result[Finding(LINT, "main.rs", line, column, level), MESSAGE] += 1
    return result


def exact_unresolved(report, source):
    expression = "missing as *mut u32"
    start = source.encode().index(expression.encode())
    ask = {"span": {"start": start, "end": start + len(expression.encode())},
           "want": {"pointer_check": "pointer_constness_cast"}}
    answers = [fact["answer"] for fact in report["evidence"]["main.rs"]
               if fact["ask"] == ask]
    if answers != [{"unavailable": "unknown_type"}]:
        raise ValueError(("unresolved pointer constness evidence", ask, answers))


with tempfile.TemporaryDirectory(dir="scratch") as folder:
    directory = Path(folder).resolve()
    root = package(directory)
    pinned = driver(directory, SOURCE, NAMES)
    require("pinned original warning starts and levels", expected(SOURCE, "warning"), pinned)
    default = SOURCE.replace("#![warn(clippy::ptr_cast_constness)]", "")
    require("default silence", Counter(), driver(directory, default, NAMES))
    auxiliary = directory / "external_macro.rs"
    auxiliary.write_text("""#[macro_export]
macro_rules! external {
    ($pointer:ident as *mut u32) => { $pointer as *mut u32 };
}
""")
    library = directory / "libexternal_macro.rlib"
    subprocess.run(["rustc", "--edition=2024", "--crate-name=external_macro",
                    "--crate-type=rlib", auxiliary, "-o", library], check=True, timeout=180)
    external_source = """#![warn(clippy::ptr_cast_constness)]
use external_macro::external;
fn external_input(pointer: *const u32) { let _ = external!(pointer as *mut u32); }
fn main() {}
"""
    require("external macro input stays quiet", Counter(),
            driver(directory, external_source, NAMES, externs=(f"external_macro={library}",)))
    for clippy in (False, True):
        check(root, default, NAMES, Counter(), clippy=clippy)
        check(root, external_source, NAMES, Counter(), clippy=clippy)
        clean = check(root, SOURCE, NAMES, expected(SOURCE, "warning"), messages=True,
                      clippy=clippy)
        denied = SOURCE.replace("#![warn(clippy::ptr_cast_constness)]",
                                "#![deny(clippy::ptr_cast_constness)]")
        denied_driver = driver(directory, denied, NAMES)
        require("pinned original deny starts and levels", expected(denied, "error"), denied_driver)
        check(root, denied, NAMES, expected(denied, "error"), messages=True, clippy=clippy)
        changed = SOURCE.replace("let _ = pointer as *mut u32;",
                                 "let _ = pointer.cast_mut();", 1)
        edited_expected = expected(SOURCE, "warning")
        removed = next(site for site, message in edited_expected
                       if message == MESSAGE and site.line == SOURCE[:SOURCE.index("let _ = pointer as *mut u32;")].count("\n") + 1)
        del edited_expected[removed, MESSAGE]
        require("pinned served repair", edited_expected, driver(directory, changed, NAMES))
        edited = check(root, changed, NAMES, edited_expected, messages=True, clippy=clippy)
        edits(root, (SOURCE, clean), (changed, edited), clippy=clippy)
        unresolved = SOURCE + "\nfn unresolved() { let _ = missing as *mut u32; }\n"
        report = check(root, unresolved, NAMES, expected(SOURCE, "warning"),
                       clippy=clippy, options=("--evidence",))
        exact_unresolved(report, unresolved)
print("raw pointer constness controls, MSRV, unresolved evidence and served reversal matched")
