"""Compare typed findings in one module shared by two binary targets."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::duration_subsec"
DURATION = """#![warn(clippy::duration_subsec)]
#![allow(dead_code)]
mod shared;
fn current() -> std::time::Duration { std::time::Duration::from_secs(1) }
fn main() {}
"""
LOOKALIKE = """#![warn(clippy::duration_subsec)]
#![allow(dead_code)]
mod shared;
struct Span;
impl Span { fn subsec_nanos(&self) -> u32 { 42 } }
fn current() -> Span { Span }
fn main() {}
"""
SHARED = """pub fn observed() -> u32 {
    crate::current().subsec_nanos() / 1_000
}
"""


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        (reference / "shared.rs").write_text(SHARED)
        expected = driver(reference, DURATION, {LINT}, modules=("shared.rs",))
        quiet = driver(reference, LOOKALIKE, {LINT}, modules=("shared.rs",))
        require("Clippy real Duration", 1, sum(locations(expected).values()))
        require("Clippy custom Duration", Counter(), locations(quiet))
        (root / "shared.rs").write_text(SHARED)
        (root / "plain.rs").write_text(LOOKALIKE)
        manifest = root / "Cargo.toml"
        manifest.write_text(manifest.read_text() + '[[bin]]\nname="plain"\npath="plain.rs"\ntest=false\n')
        initial = check(root, DURATION, {LINT}, expected, messages=True, clippy=True)
        targets = {d["target"] for d in initial["diagnostics"] if d["code"] == LINT}
        require("shared Duration finding belongs to the real Duration target", {"control"}, targets)
        changed = check(root, LOOKALIKE, {LINT}, quiet, messages=True, clippy=True)
        edits(root, (DURATION, initial), (LOOKALIKE, changed), clippy=True)
    print("Shared module semantic evidence is isolated by target.")


if __name__ == "__main__":
    main()
