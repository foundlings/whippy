"""Compare six opt-in diagnostics across Clippy, nagz and Whippy after edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory
import os
import subprocess
import argparse

from nagz_differential import Finding, check_binary, parse_nagz, parse_whippy, require
from rule_controls import BINARY, driver, locations

POSITIVE = """pub fn halt(code:i32) { std::process::exit(code); }
pub fn aligned(bits:u32) -> bool { bits & 31 == 0 }
async fn constant() -> u32 { 17 }
pub struct Label;
impl Label {
    pub fn name(&self) -> &str { "label" }
}
pub fn small(bits:u32) -> bool { bits <= u8::MAX as u32 }
pub fn guard(enabled:bool) { if !enabled { panic!("disabled"); } }
pub async fn waiting() -> u32 { constant().await }
fn main() {}
"""
NEGATIVE = (POSITIVE.replace('std::process::exit(code);','drop(code);')
            .replace('& 31', '& 21')
            .replace('{ 17 }', '{ std::future::ready(17).await }')
            .replace('-> &str', "-> &'static str")
            .replace('<= u8::MAX as u32','<= 127')
            .replace('panic!', 'println!'))
ANCHORS = {
    'exit': (1,25),
    'verbose_bit_mask': (2,36),
    'unused_async': (3,1),
    'unnecessary_literal_bound': (6,27),
    'checked_conversions': (8,34),
    'manual_assert': (9,30),
}
NAMES = {"clippy::" + name for name in ANCHORS}
FLAGS = ["-W" + name for name in sorted(NAMES)]


def selected(findings):
    return Counter({site: count for site, count in findings.items() if site.lint in NAMES})


def compare(nagz, root, source):
    (root / "src/main.rs").write_text(source)
    expected = Counter(
        Finding("clippy::" + name, "src/main.rs", line, column, "warning")
        for name, (line, column) in ANCHORS.items() if source == POSITIVE
    )
    pinned = locations(driver(root.parent, source, NAMES, options=FLAGS))
    require("Clippy", Counter({site._replace(path="main.rs"): count
                              for site, count in expected.items()}), pinned)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="")
    result = subprocess.run([nagz, "--threads", "1", *FLAGS], cwd=root, env=env,
                            text=True, capture_output=True, timeout=90)
    require("nagz", expected, selected(parse_nagz(result.returncode, result.stdout, result.stderr)))
    for mode in ("native", "nagz", "clippy"):
        profile = [] if mode == "native" else ["--compat=" + mode]
        result = subprocess.run([BINARY, ".", *profile, *FLAGS, "--message-format=json"],
                                cwd=root, env=env, capture_output=True, timeout=180)
        findings = parse_whippy(result.returncode, result.stdout, profile=bool(profile))
        require(mode, expected, selected(findings))
    if (root / "target").exists():
        raise ValueError("unexpected project build output")
    print("Both references and all three profiles matched", expected.total(), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("nagz", type=Path)
    nagz = parser.parse_args().nagz.resolve()
    check_binary(nagz)
    with TemporaryDirectory(dir="scratch") as directory:
        root = Path(directory).resolve() / "probe"
        (root / "src").mkdir(parents=True)
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="probe"\nversion="0.1.0"\nedition="2024"\n')
        (root / "Cargo.lock").write_text(
            'version = 4\n[[package]]\nname="probe"\nversion="0.1.0"\n')
        for source in (POSITIVE, NEGATIVE, POSITIVE):
            compare(nagz, root, source)


if __name__ == "__main__":
    main()
