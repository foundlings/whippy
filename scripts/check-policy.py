"""Characterize source policy across full, changed-file and base-unit scans."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

scratch = Path("scratch")
scratch.mkdir(exist_ok=True)
artifacts = Path(tempfile.mkdtemp(prefix="source-policy.", dir=scratch)).resolve()
root = artifacts / "project"
source = root / "src"
source.mkdir(parents=True)
(root / "Cargo.toml").write_text(
    '[workspace]\n[package]\nname="policy_control"\nversion="0.1.0"\nedition="2024"\n'
)
(source / "lib.rs").write_text("""#[warn(clippy::as_conversions)]
#[path = "shared.rs"]
mod first;
#[warn(clippy::as_conversions)]
#[path = "shared.rs"]
mod second;
#[allow(clippy::as_conversions)]
#[path = "shared.rs"]
mod quiet;

pub mod definitions;
pub mod consumer;
#[cfg(test)]
mod test_only;
""")
(source / "shared.rs").write_text("pub fn cast(value: u8) -> u16 { value as u16 }\n")
(source / "test_only.rs").write_text(
    "#![warn(clippy::as_conversions)]\npub fn cast(value: u8) -> u16 { value as u16 }\n"
)
(source / "definitions.rs").write_text("pub struct Payload { pub bytes: [u8; 4] }\n")
(source / "consumer.rs").write_text("""#![warn(clippy::large_enum_variant)]
use crate::definitions::Payload;

pub enum Held {
    Empty,
    Present(Payload),
}
pub enum Kept {
    Empty,
    Present([u8; 512]),
}
pub fn construct() -> Payload {
    Payload { bytes: std::array::from_fn(|_| 0) }
}
#[expect(clippy::unregistered_policy_control)]
pub fn unchecked() {}
#[expect(clippy::needless_pass_by_value, reason = "fixture")]
pub async fn awaited(value: String) -> usize { value.len() }
""")
(source / "main.rs").write_text(
    "#![warn(clippy::as_conversions, clippy::unregistered_bin_control)]\n"
    "fn main() { let _ = 1u8 as u16; }\n"
)
env = dict(
    os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR="", CLIPPY_CONF_DIR=str(root),
    GIT_AUTHOR_NAME="control", GIT_COMMITTER_NAME="control",
    GIT_AUTHOR_EMAIL="control@example.invalid", GIT_COMMITTER_EMAIL="control@example.invalid",
)
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, env=env, check=True)


def git(*args):
    return subprocess.run(["git", *args], cwd=root, env=env, check=True, capture_output=True,
                          text=True).stdout.strip()


git("init", "-q")
git("add", "Cargo.toml", "Cargo.lock", "src")
base = git("commit-tree", git("write-tree"), "-m", "source policy baseline")
(source / "definitions.rs").write_text("pub struct Payload { pub bytes: [u8; 512], pub tag: u8 }\n")

fields = ("code", "path", "line", "column", "package", "target", "mode", "module")


def site(code, file, line, column, module="", mode="normal"):
    return (code, f"src/{file}", line, column, "policy_control", "policy_control", mode, module)


casts = "clippy::as_conversions"
large = "clippy::large_enum_variant"
affected = Counter([
    site("E0063", "consumer.rs", 13, 5, "consumer"),
    site(large, "consumer.rs", 4, 1, "consumer"),
])
duplicate_module = "clippy::duplicate_mod"
duplicate_sites = Counter(site(duplicate_module, "lib.rs", line, 1) for line in (1, 4, 7))
lib_unit = affected + duplicate_sites + Counter([
    site(casts, "shared.rs", 1, 33, "first"),
    site(casts, "shared.rs", 1, 33, "second"),
    site(large, "consumer.rs", 8, 1, "consumer"),
    site(casts, "test_only.rs", 2, 33, "test_only", "test"),
    site("unfulfilled_lint_expectations", "consumer.rs", 17, 10, "consumer"),
])
bin_unit = Counter([site(casts, "main.rs", 2, 21)])

policy_lint = "clippy::unregistered_policy_control"
declared = {"kind": "declared_features"}
bin_gap = {"kind": "untracked", "lint": "clippy::unregistered_bin_control"}
policy_gap = {"kind": "untracked", "lint": policy_lint}
expectation_gap = {"kind": "unchecked_expectation", "target": policy_lint}
controls = [
    ("full", [], lib_unit + bin_unit, [declared, bin_gap, policy_gap, expectation_gap], None),
    ("changed", ["--changed", base], affected, [declared, bin_gap, policy_gap],
     {"commit": base, "changed_paths": 1, "selected_units": 4, "strategy": "changed"}),
    ("base", ["--base", base], lib_unit, [declared, policy_gap, expectation_gap],
     {"commit": base, "changed_paths": 1, "selected_units": 2, "strategy": "local"}),
]

for name, args, sites, gaps, comparison in controls:
    run = subprocess.run(["target/release/whippy", root, *args, "--message-format=json"],
                         env=env, capture_output=True)
    (artifacts / f"{name}.json").write_bytes(run.stdout)
    (artifacts / f"{name}.trace").write_bytes(run.stderr)
    report = json.loads(run.stdout)
    if run.returncode != 1 or report["outcome"] != "findings":
        raise ValueError((name, run.returncode, report["outcome"], artifacts))
    for diagnostic in report["diagnostics"]:
        if diagnostic["code"] == "E0063":
            if "severity" in diagnostic:
                raise ValueError(("unexpected lint severity", diagnostic))
        elif diagnostic["code"] == duplicate_module and diagnostic.get("severity") != "warning":
            raise ValueError(("duplicate module severity differs from Clippy", diagnostic))
        elif diagnostic.get("severity") not in ("warning", "error"):
            raise ValueError(("missing lint severity", diagnostic))
    actual = Counter(tuple(d[field] for field in fields) for d in report["diagnostics"])
    if actual != sites:
        raise ValueError((name, "primary sites", sites - actual, actual - sites, artifacts))
    if report["configuration_gaps"] != gaps or report.get("comparison") != comparison:
        raise ValueError((name, "scope or gaps", report["configuration_gaps"],
                          report.get("comparison"), artifacts))
    pending = [d["message"] for d in report["diagnostics"]
               if d["code"] == "unfulfilled_lint_expectations"]
    expected_pending = [] if name == "changed" else ["this lint expectation is unfulfilled (fixture)"]
    if pending != expected_pending:
        raise ValueError((name, pending, artifacts))
    print(name, actual.total(), "pinned diagnostics", len(gaps), "pinned gaps", artifacts, flush=True)
