"""Compare empty written strings and shared slices with pinned Clippy."""
import argparse
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::mem_replace_with_default"
SOURCE = '''#![allow(dead_code)]

fn empty_str<'a>(slot: &mut &'a str) -> &'a str {
    core::mem::replace(slot, "") // warn
}

fn empty_slice<'a>(slot: &mut &'a [u8]) -> &'a [u8] {
    core::mem::replace(slot, &[]) // warn
}

fn nonempty_str<'a>(slot: &mut &'a str) -> &'a str {
    core::mem::replace(slot, "x")
}

fn nonempty_slice<'a>(slot: &mut &'a [u8]) -> &'a [u8] {
    core::mem::replace(slot, &[1])
}

fn discarded(slot: &mut &str) {
    core::mem::replace(slot, "");
}

#[clippy::msrv = "1.39"]
fn old<'a>(slot: &mut &'a str) -> &'a str {
    core::mem::replace(slot, "")
}

mod custom {
    pub(super) fn replace<T>(_: &mut T, replacement: T) -> T { replacement }
}

fn shadowed<'a>(slot: &mut &'a str) -> &'a str {
    custom::replace(slot, "")
}

fn main() {}
'''


def run(reference_only):
    for no_std in (False, True):
        with tempfile.TemporaryDirectory(dir="scratch") as folder:
            directory = Path(folder).resolve()
            root = package(directory)
            prefix = '#![no_std]\n#![crate_type = "lib"]\n' if no_std else ""
            source = prefix + SOURCE
            changed = source.replace('slot, "") // warn', 'slot, "x")')
            changed = changed.replace("slot, &[]) // warn", "slot, &[1])")
            expected = driver(directory, source, {LINT})
            required = Counter(Finding(LINT, "main.rs", number, 5, "warning")
                               for number, line in enumerate(source.splitlines(), 1)
                               if line.endswith("// warn"))
            require("pinned borrowed replacement locations", required, locations(expected))
            after_expected = driver(directory, changed, {LINT})
            require("pinned nonempty replacement locations", Counter(), locations(after_expected))
            if reference_only:
                continue
            for compat in (False, True):
                before = check(root, source, {LINT}, expected, messages=True, clippy=compat)
                after = check(root, changed, {LINT}, after_expected, messages=True, clippy=compat)
                compare_served(BINARY, root, directory / "cache", root / "main.rs",
                               [(source, before), (changed, after), (source, before)], clippy=compat)
    print("Pinned std and no_std borrowed empty replacements match through reversal.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference-only", action="store_true")
    run(parser.parse_args().reference_only)
