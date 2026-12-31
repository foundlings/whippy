"""Compare arithmetic type exemptions against the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from rule_controls import Finding, check, driver, locations, package, require

LINT = "clippy::arithmetic_side_effects"
NAMES = (LINT,)
CONTROLS = """
use std::ops::Add;
#[warn(clippy::arithmetic_side_effects)]
fn exemption_controls(left: u32, right: u32, signed: i32) {
    let _ = left + right;
    let _ = left.add(right);
    let _ = signed - 3;
    let _ = 1 + 2;
}
fn main() {}
"""
ORIGINAL = CONTROLS
TARGETS = (
    ("let _ = left + right;", "left + right", True),
    ("let _ = left.add(right);", "left.add(right)", True),
    ("let _ = signed - 3;", "signed - 3", True),
    ("let _ = 1 + 2;", "1 + 2", False),
)


def verify(directory):
    root = package(directory)
    states = (
        ("unset", ""),
        ("allowed", 'arithmetic-side-effects-allowed = ["u32"]\n'),
        ("removed", ""),
        ("restored", 'arithmetic-side-effects-allowed = ["u32"]\n'),
    )
    profile_reports = {False: {}, True: {}}
    for state, config in states:
        configuration = root / "clippy.toml"
        configuration.write_text(config)
        reference = driver(root, ORIGINAL, NAMES)
        # Independent controls pin the expected source decisions and levels.
        expected_sites = Counter()
        for number, line in enumerate(ORIGINAL.splitlines(), 1):
            for statement, primary, reports in TARGETS:
                exempted = state in {"allowed", "restored"} and statement in {
                    "let _ = left + right;", "let _ = left.add(right);"
                }
                if line.strip() == statement and reports and not exempted:
                    expected_sites[Finding(LINT, "main.rs", number,
                                           line.index(primary) + 1, "warning")] += 1
        require((state, "pinned Clippy controls"), expected_sites, locations(reference))
        for profile in (False, True):
            report = check(root, ORIGINAL, NAMES, reference, clippy=profile)
            profile_reports[profile][state] = report
    for profile in (False, True):
        config_reports = []
        for state, config in states:
            (root / "clippy.toml").write_text(config)
            config_reports.append((config, profile_reports[profile][state]))
        compare_served(
            Path("target/release/whippy").resolve(), root,
            directory / f"config-cache-{profile}", root / "clippy.toml", config_reports,
            clippy=profile,
        )
    print("12 arithmetic exemption decisions matched pinned Clippy, both profiles and served reversals")


with tempfile.TemporaryDirectory() as temporary:
    verify(Path(temporary).resolve())
