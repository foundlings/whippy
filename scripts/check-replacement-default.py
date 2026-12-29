"""Compare written default-equivalent replacements with pinned Clippy."""
import argparse
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::mem_replace_with_default"
SOURCE = """#![allow(dead_code)]
use std::mem::replace;

struct Ticket(u8);
impl Ticket {
    fn fresh() -> Self { Self(0) }
    fn used() -> Self { Self(1) }
    fn default() -> Self { Self(2) }
}
impl Default for Ticket {
    fn default() -> Self { Self::fresh() }
}

fn equivalent(slot: &mut Ticket) -> Ticket {
    replace(slot, Ticket::fresh()) // warn
}
fn trait_default(slot: &mut Ticket) -> Ticket {
    replace(slot, <Ticket as Default>::default()) // warn
}
fn different(slot: &mut Ticket) -> Ticket {
    replace(slot, Ticket::used())
}
fn inherent_default(slot: &mut Ticket) -> Ticket {
    replace(slot, Ticket::default())
}
fn discarded(slot: &mut Ticket) {
    replace(slot, Ticket::fresh());
}

struct Measured(u8);
impl Measured {
    fn fresh() -> Self { Self(0) }
}
static mut OBSERVED: bool = false;
impl Default for Measured {
    fn default() -> Self {
        unsafe { OBSERVED = true };
        Self::fresh()
    }
}
fn observable(slot: &mut Measured) -> Measured {
    replace(slot, Measured::fresh())
}

#[clippy::msrv = "1.39"]
fn old(slot: &mut Ticket) -> Ticket {
    replace(slot, Ticket::fresh())
}
#[allow(clippy::mem_replace_with_default)]
fn allowed(slot: &mut Ticket) -> Ticket {
    replace(slot, Ticket::fresh())
}

fn main() {}
"""


def run(reference_only):
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        expected = driver(directory, SOURCE, {LINT})
        anchors = Counter(Finding(LINT, "main.rs", line, 5, "warning")
                          for line, text in enumerate(SOURCE.splitlines(), 1)
                          if text.endswith("// warn"))
        require("pinned replacement locations", anchors, locations(expected))
        changed = SOURCE.replace("fn default() -> Self { Self::fresh() }",
                                 "fn default() -> Self { Self::used() }")
        changed_expected = driver(directory, changed, {LINT})
        changed_anchors = Counter(Finding(LINT, "main.rs", line, 5, "warning")
                                  for line, text in enumerate(changed.splitlines(), 1)
                                  if "as Default" in text or "replace(slot, Ticket::used())" in text)
        require("pinned changed replacement locations", changed_anchors,
                locations(changed_expected))
        if reference_only:
            return
        for compat in (False, True):
            before = check(root, SOURCE, {LINT}, expected, messages=True, clippy=compat)
            after = check(root, changed, {LINT}, changed_expected, messages=True, clippy=compat)
            compare_served(BINARY, root, directory / "cache", root / "main.rs",
                           [(SOURCE, before), (changed, after), (SOURCE, before)], clippy=compat)
    print("Pinned replacement constructors match through edited and reverted Default bodies.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference-only", action="store_true")
    run(parser.parse_args().reference_only)
