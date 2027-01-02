"""Compare resolved trait-object duplicates, suggestion order and edited scans."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import check, edits, package

LINT = "clippy::trait_duplication_in_bounds"
SOURCE = """#![warn(clippy::trait_duplication_in_bounds)]
use std::fmt::Debug;
use std::marker::Send as Transfer;
fn shared(_: &(dyn Debug + Send + Send)) {}
fn mutable(_: &mut (dyn Debug + Transfer + Sync + Send)) {}
fn two(_: &(dyn Send + Send)) {}
fn different(_: &(dyn Debug + Send + Sync)) {}
fn boxed(_: Box<dyn Debug + Send + Send>) {}
#[allow(clippy::trait_duplication_in_bounds)]
fn quiet(_: &(dyn Debug + Send + Send)) {}
fn main() {}
"""
CHANGED = SOURCE.replace("Debug + Send + Send", "Debug + Send", 1).replace(
    "Transfer + Sync + Send", "Transfer + Sync")
UNKNOWN = f"#![warn({LINT})]\nfn main() {{}}\npub fn bad(_: &(dyn Unknown + Send + Send)) {{}}\n"


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        for profile in (False, True):
            options = dict(companions=0, applicability="MaybeIncorrect", clippy=profile)
            original = compare(folder, root, LINT, SOURCE, (4, 5), **options)
            changed = compare(folder, root, LINT, CHANGED, (), **options)
            edits(root, (SOURCE, original), (CHANGED, changed), clippy=profile)
            missing = check(root, UNKNOWN, {LINT}, Counter(), clippy=profile)
            assert missing["outcome"] == "incomplete"
            assert any(g["kind"] == "unanswered" and g["reason"] == "unresolved"
                       for g in missing["configuration_gaps"])


if __name__ == "__main__":
    main()
