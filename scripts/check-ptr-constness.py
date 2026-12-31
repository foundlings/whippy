"""Compare written raw pointer constness changes with pinned Clippy."""
from collections import Counter
from pathlib import Path
import subprocess
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::ptr_cast_constness"
MESSAGE = "`as` casting between raw pointers while changing only its constness"
NAMES = {LINT}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::ptr_cast_constness)]
unsafe fn generic<T, U>(pointer: *const T, mutable: *mut U) {
    let _ = pointer as *mut T;
    let _ = mutable as *const U;
}
unsafe fn nested(pointer: *const *const u32) {
    let _ = *pointer as *mut u32;
}
fn directions(pointer: *const u32, mutable: *mut u32) {
    let _ = pointer as *mut u32;
    let _ = mutable as *const u32;
}
#[clippy::msrv = "1.64"]
fn below(pointer: *const u32, mutable: *mut u32) {
    let _ = pointer as *mut u32;
    let _ = mutable as *const u32;
}
#[clippy::msrv = "1.65"]
fn boundary(pointer: *const u32, mutable: *mut u32) {
    let _ = pointer as *mut u32;
    let _ = mutable as *const u32;
}
fn excluded(pointer: *const u32, mutable: *mut u32, other: *const i32) {
    let _ = pointer as *const u32;
    let _ = pointer as *mut i32;
    let _ = mutable.cast_const();
    let _ = other;
}
fn lifetime_change<'a>(pointer: *mut &'a ()) -> *const &'static () {
    pointer as *const &'static ()
}
#[allow(clippy::ptr_cast_constness)]
fn suppressed(pointer: *const u32) { let _ = pointer as *mut u32; }
#[expect(clippy::ptr_cast_constness)]
fn expected(pointer: *const u32) { let _ = pointer as *mut u32; }
'''
POSITIVE = (
    "pointer as *mut T", "mutable as *const U", "*pointer as *mut u32",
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
    for clippy in (False, True):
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
                       if message == MESSAGE and site.line == 11)
        del edited_expected[removed, MESSAGE]
        require("pinned served repair", edited_expected, driver(directory, changed, NAMES))
        edited = check(root, changed, NAMES, edited_expected, messages=True, clippy=clippy)
        edits(root, (SOURCE, clean), (changed, edited), clippy=clippy)
        unresolved = SOURCE + "\nfn unresolved() { let _ = missing as *mut u32; }\n"
        report = check(root, unresolved, NAMES, expected(SOURCE, "warning"),
                       clippy=clippy, options=("--evidence",))
        exact_unresolved(report, unresolved)
        auxiliary = directory / "external_macro.rs"
        auxiliary.write_text("""extern crate proc_macro;
use proc_macro::{Span, TokenStream};
#[proc_macro]
pub fn external(input: TokenStream) -> TokenStream {
    let span = Span::mixed_site();
    input.into_iter().map(|mut token| { token.set_span(span); token }).collect()
}
""")
        library = directory / "libexternal_macro.dylib"
        subprocess.run(["rustc", "--edition=2021", "--crate-name", "external_macro",
                        "--crate-type=proc-macro", auxiliary, "-o", library],
                       cwd=directory, check=True)
        external_source = ("#![warn(clippy::ptr_cast_constness)]\n"
                           "extern crate external_macro; use external_macro::external;\n"
                           "fn external_input(pointer: *const u32) { ")
        external_source += "let _ = external!(pointer as *mut u32); }\n"
        external_driver = driver(directory, external_source, NAMES,
                                 externs=(f"external_macro={library}",))
        require("external macro input stays quiet", Counter(), external_driver)
        check(root, external_source, NAMES, Counter(), clippy=clippy)
print("raw pointer constness controls, MSRV, unresolved evidence and served reversal matched")
