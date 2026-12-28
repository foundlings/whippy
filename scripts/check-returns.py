"""Compare six written control-flow and block-formatting checks with Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package

RETURN = "clippy::needless_return"
CONTINUE = "clippy::needless_continue"
QUESTION = "clippy::needless_question_mark"
BINDING = "clippy::let_and_return"
INSIDE = "clippy::semicolon_inside_block"
OUTSIDE = "clippy::semicolon_outside_block"
NAMES = (RETURN, CONTINUE, QUESTION, BINDING, INSIDE, OUTSIDE)


def site(lint, line, column, level="warning"):
    return Finding(lint, "main.rs", line, column, level)


def verify(directory):
    root = package(directory)
    source = Path("corpus/returns/main.rs").read_text()
    changed = source.replace("    Some(value?)", "    value")
    changed = changed.replace("{ std::hint::black_box(101) };", "{ std::hint::black_box(101); };")
    changed = changed.replace("let closure = || return value;", "let closure = || value;")
    changed = changed.replace("let produced = vec![1];", "let produced = Vec::new();")
    before = driver(directory, source, NAMES)
    after = driver(directory, changed, NAMES)
    expected = Counter([
        site(RETURN, 6, 9), site(RETURN, 9, 18), site(RETURN, 10, 18),
        site(RETURN, 23, 22), site(RETURN, 24, 26), site(RETURN, 30, 5, "error"),
        site(CONTINUE, 44, 9), site(CONTINUE, 48, 18),
        site(QUESTION, 55, 5), site(QUESTION, 59, 5),
        site(BINDING, 68, 5), site(INSIDE, 78, 5), site(OUTSIDE, 79, 5),
    ])
    expected_after = expected - Counter([site(QUESTION, 55, 5), site(INSIDE, 78, 5),
                                         site(RETURN, 23, 22)])
    expected_after[site(BINDING, 88, 5)] += 1
    if locations(before) != expected or locations(after) != expected_after:
        raise ValueError((locations(before), locations(after)))
    print(f"Clippy matched {before.total()} original and {after.total()} edited sites", flush=True)
    cold = check(root, source, NAMES, before, messages=True)
    edited = check(root, changed, NAMES, after, messages=True)
    edits(root, (source, cold), (changed, edited))
    print("Whippy locations, levels, messages, edited and reversed reports matched")


with TemporaryDirectory(dir="scratch") as temporary:
    verify(Path(temporary).resolve())
