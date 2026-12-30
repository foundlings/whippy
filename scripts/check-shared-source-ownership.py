"""Compare typed findings in one module shared by two binary targets."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

from nagz_differential import require
from rule_controls import BINARY, check, driver, edits, locations, package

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


def scanned(root, cache):
    begin = time.monotonic()
    process = subprocess.run(
        [BINARY, root, "--compat=clippy", "--message-format=json", "--diagnostic-occurrences=target"],
        capture_output=True, timeout=180,
        env=dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR=str(cache),
                 WHIPPY_TRACE="1", WHIPPY_METRICS="1"),
    )
    require("isolated scan completed", True, process.returncode in (0, 1, 3))
    trace = process.stderr.decode()
    return json.loads(process.stdout), trace, time.monotonic() - begin


def findings(report):
    return Counter((row["target"], row["path"], row["line"], row["column"], row["severity"])
                   for row in report["diagnostics"] if row["code"] == LINT)


def verify_cache(reference, root):
    cache = reference / "cache"
    cold, first_trace, first_elapsed = scanned(root, cache)
    warm, warm_trace, warm_elapsed = scanned(root, cache)
    require("cold and warm reports", cold, warm)
    require("warm call restored the semantic cache", True, "semantic cache hit" in warm_trace)
    require("warm call did not isolate a graph again", False, "isolated binary evidence answered" in warm_trace)
    require("typed finding belongs to the Duration binary", Counter({("control", "shared.rs", 2, 5, "warning"): 1}), findings(warm))

    main = root / "main.rs"
    plain = root / "plain.rs"
    main.write_text(LOOKALIKE)
    plain.write_text(DURATION)
    swapped, _, _ = scanned(root, cache)
    require("swapping target types moves the finding", Counter({("plain", "shared.rs", 2, 5, "warning"): 1}), findings(swapped))

    plain.write_text(LOOKALIKE)
    main.write_text(DURATION + '\n#[path = "shared.rs"] mod another;\n')
    ambiguous, _, _ = scanned(root, cache)
    require("same-target ambiguity stays quiet", Counter(), findings(ambiguous))
    require("same-target ambiguity remains visible", True, any(
        gap.get("path") == "shared.rs" and gap.get("reason") == "ambiguous"
        for gap in ambiguous["configuration_gaps"]
    ))

    main.write_text(DURATION)
    manifest = root / "Cargo.toml"
    manifest.write_text(manifest.read_text().split('[[bin]]\nname="plain"')[0])
    ordinary, ordinary_trace, ordinary_elapsed = scanned(root, reference / "ordinary-cache")
    require("single-target result matches", findings(cold), findings(ordinary))
    require("unambiguous file avoids isolated views", False, "isolated binary evidence answered" in ordinary_trace)
    print(f"Shared cold {first_elapsed:.3f}s, shared warm {warm_elapsed:.3f}s, single-target cold {ordinary_elapsed:.3f}s.")
    for label, trace in (("shared cold", first_trace), ("single-target cold", ordinary_trace)):
        for line in trace.splitlines():
            if "isolated binary evidence answered" in line or "queries of one mode answered" in line:
                print(label, line)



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
        initial = check(root, DURATION, {LINT}, expected, clippy=True)
        targets = {d["target"] for d in initial["diagnostics"] if d["code"] == LINT}
        require("shared Duration finding belongs to the real Duration target", {"control"}, targets)
        changed = check(root, LOOKALIKE, {LINT}, quiet, clippy=True)
        edits(root, (DURATION, initial), (LOOKALIKE, changed), clippy=True)
        verify_cache(reference, root)
    print("Shared module semantic evidence is isolated by target.")


if __name__ == "__main__":
    main()
