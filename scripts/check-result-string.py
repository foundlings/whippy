from ordered_controls import compare
from rule_controls import check, edits, package
from pathlib import Path
from collections import Counter
from tempfile import TemporaryDirectory

LINT = "clippy::option_if_let_else"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::option_if_let_else)]
fn direct(input: Result<String, ()>) -> String {
    match input { Ok(text) => text.clone(), Err(_) => String::new() }
}
fn reversed(input: Result<String, ()>) -> String {
    match input { Err(_) => String::new(), Ok(text) => text.clone() }
}
fn guarded(input: Result<String, ()>) -> String {
    match input { Ok(text) if text.is_empty() => text.clone(), _ => String::new() }
}
enum Custom { Ok(String), Err(()) }
fn custom(input: Custom) -> String {
    match input { Custom::Ok(s) => s.clone(), Custom::Err(_) => String::new() }
}
fn annotated(input: Result<String, ()>) -> String {
    match input {
        // Prefer the provided text
        Ok(text) => text.clone(),
        Err(_) => String::new(),
    }
}
fn main() {}
"""

BORROWED = SOURCE.replace("input: Result<String, ()>", "input: &Result<String, ()>")
MISSING = SOURCE.replace("input: Result<String, ()>", "input: Missing")
SUPPRESSED = SOURCE.replace("warn(", "allow(")


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        for profile in (True, False):
            options = dict(companions=0, applicability="MaybeIncorrect", clippy=profile)
            initial = compare(folder, root, LINT, SOURCE, (4, 7, 17), **options)
            quiet = compare(folder, root, LINT, SUPPRESSED, (), **options)
            edits(root, (SOURCE, initial), (SUPPRESSED, quiet), clippy=profile)
            check(root, BORROWED, {LINT}, Counter(), clippy=profile)
            missing = check(root, MISSING, {LINT}, Counter(), clippy=profile)
            assert missing["outcome"] == "incomplete"
            assert any(g["kind"] == "unanswered" for g in missing["configuration_gaps"])


if __name__ == "__main__":
    main()
