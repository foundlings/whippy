"""Compare direct Result projections in both profiles and through payload edits."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, package, require

LINT = "clippy::manual_ok_err"
SOURCE = """#![warn(clippy::manual_ok_err)]
fn project(r: Result<u32, u32>, flag: bool) {
    let _ = match r { Ok(v) => Some(v), Err(_) => None };
    let _ = match r { Err(v) => Some(v), Ok(_) => None };
    let _ = match r { Ok(v) => Some(v), _other => None };
    let _ = match r { Err(v) => Some(v), _ => None };
    let _ = match r { Ok(v) => Some(v), _other @ _ => None };
    let _ = if let Ok(v) = r { Some(v) } else { None };
    let _ = if let Err(v) = r { Some(v) } else { None };
    let _ = if flag { None } else if let Ok(v) = r { Some(v) } else { None };
    let _ = match r { Ok(v) if flag => Some(v), _ => None };
    let _ = match r { Err(v) => Some(v + 1), _ => None };
    let _ = if let Ok(v) = r { Some(v) } else { consume(); None };
}
fn consume() {}
enum Other { Ok(u32), Err(u32) }
fn custom(r: Other) {
    use Other::{Ok, Err};
    let _ = match r { Ok(v) => Some(v), Err(_) => None };
}
fn main() {}
"""
CHANGED = SOURCE.replace("Some(v)", "Some(v + 1)", 1)


def reference(directory, text):
    expected = Counter()
    for line in range(3 if text == SOURCE else 4, 11):
        row = text.splitlines()[line - 1]
        column = row.index("if let" if line >= 8 else "match") + 1
        method = "err" if line in (4, 6, 9) else "ok"
        site = Finding(LINT, "main.rs", line, column, "warning")
        expected[site, f"manual implementation of `{method}`"] += 1
    observed = driver(directory, text, (LINT,))
    require("standard projection controls", expected, observed)
    return observed


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        directory = Path(temp).resolve()
        root = package(directory)
        before, after = (reference(directory, text) for text in (SOURCE, CHANGED))
        for profile in (False, True):
            original = check(root, SOURCE, (LINT,), before, messages=True, clippy=profile)
            changed = check(root, CHANGED, (LINT,), after, messages=True, clippy=profile)
            edits(root, (SOURCE, original), (CHANGED, changed), clippy=profile)
    print("Result projections matched both profiles, messages and served reversals")


if __name__ == "__main__":
    main()
