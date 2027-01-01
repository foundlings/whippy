"""Compare dormant tuple-struct and inherent-method liveness with rustc."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, parse_whippy, require

BINARY = Path("target/release/whippy").resolve()
LINT = "dead_code"
LIB_DISABLED = """#![warn(dead_code)]
mod lanes;
use lanes::Lane;

#[cfg(any())]
pub fn disabled() -> u32 { lanes::Retired::create().value() }

pub fn active() -> u32 { lanes::Active::create().value() }

pub use lanes::Exposed;
"""
LIB_ENABLED = LIB_DISABLED.replace("#[cfg(any())]", "#[cfg(not(any()))]")
LANES = """pub(crate) trait Lane {
    fn create() -> Self;
    fn value(self) -> u32;
}

pub(crate) struct Retired(u32);
impl Retired {
    fn offset(self) -> u32 { self.0 }
}
impl Lane for Retired {
    fn create() -> Self { Self(7) }
    fn value(self) -> u32 { self.offset() }
}

pub(crate) struct Active(u32);
impl Lane for Active {
    fn create() -> Self { Self(9) }
    fn value(self) -> u32 { self.0 }
}

pub struct Exposed(pub u32);
"""


def expected(disabled, *, attributed):
    if not disabled:
        return Counter()
    return Counter(
        [
            Finding(LINT, "lanes.rs", 7 if attributed else 6, 19, "warning"),
            Finding(LINT, "lanes.rs", 10 if attributed else 8, 8, "warning"),
        ]
    )


def pinned(root, source, wanted):
    (root / "lib.rs").write_text(source)
    process = subprocess.run(
        ["rustc", "--edition=2024", "--crate-type=lib", "--emit=metadata",
         "--error-format=json", "--out-dir", str(root), str(root / "lib.rs")],
        cwd=root,
        env=dict(os.environ, CARGO_NET_OFFLINE="true"),
        capture_output=True,
        timeout=180,
    )
    findings = Counter()
    for line in process.stderr.splitlines():
        message = json.loads(line)
        code = message.get("code")
        if not code or code.get("code") != LINT:
            if message.get("level") == "error" and not message.get("message", "").startswith("aborting due to "):
                raise ValueError(message)
            continue
        primary, = [span for span in message["spans"] if span["is_primary"]]
        findings[Finding(
            LINT,
            Path(primary["file_name"]).name,
            primary["line_start"],
            primary["column_start"],
            message["level"],
        )] += 1
    require("pinned rustc dormant tuple controls", wanted, findings)
    return findings


def scan(root, source, wanted, *, clippy=False):
    (root / "lib.rs").write_text(source)
    process = subprocess.run(
        [str(BINARY), str(root), "--message-format=json", *(["--compat=clippy"] if clippy else [])],
        capture_output=True,
        timeout=180,
        env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"),
    )
    actual = Counter(
        {site: count for site, count in parse_whippy(
            process.returncode, process.stdout, profile=clippy
        ).items() if site.lint == LINT}
    )
    require("Whippy dormant tuple controls", wanted, actual)
    if (root / "target").exists():
        raise ValueError("control package was built")
    return json.loads(process.stdout)


def verify(folder, *, attributed=False):
    folder.mkdir()
    root = folder / "control"
    root.mkdir()
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="dormant-tuple-control"\nversion="0.1.0"\n'
        'edition="2024"\n[lib]\npath="lib.rs"\n')
    (root / "Cargo.lock").write_text(
        'version = 4\n[[package]]\nname = "dormant-tuple-control"\nversion = "0.1.0"\n')
    lanes = LANES
    if attributed:
        lanes = lanes.replace("pub(crate) struct Retired", "#[derive(Clone, Copy, Debug)]\npub(crate) struct Retired")
        lanes = lanes.replace("    fn offset", "    #[inline(always)]\n    fn offset")
    (root / "lanes.rs").write_text(lanes)
    oracle = folder / "oracle"
    oracle.mkdir()
    (oracle / "lanes.rs").write_text(lanes)
    states = (LIB_DISABLED, LIB_ENABLED)
    for clippy in (False, True):
        reports = []
        for source in states:
            reference = pinned(oracle, source, expected(source == LIB_DISABLED, attributed=attributed))
            reports.append(scan(root, source, reference, clippy=clippy))
        original, enabled = reports
        compare_served(
            BINARY,
            root,
            folder / ("clippy-cache" if clippy else "native-cache"),
            root / "lib.rs",
            [(LIB_DISABLED, original), (LIB_ENABLED, enabled), (LIB_DISABLED, original)],
            profile="clippy" if clippy else None,
        )


def main():
    with TemporaryDirectory(prefix="whippy-dormant-tuple-") as temporary:
        root = Path(temporary).resolve()
        verify(root / "written")
        verify(root / "attributed", attributed=True)
    print("Dormant tuple struct and method controls matched rustc through cfg reversal")


if __name__ == "__main__":
    main()
