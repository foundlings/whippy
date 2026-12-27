"""Compare test-only out-of-line method calls with a normal owner in the same package."""
import json
from pathlib import Path
import subprocess
import tempfile

root = Path(tempfile.mkdtemp(prefix="test-methods.", dir="scratch"))
print(root, flush=True)
(root / "Cargo.toml").write_text("""[workspace]
[package]
name="selection"
version="0.1.0"
edition="2024"
[lints.clippy]
expect_used="deny"
""")
src = root / "src"
src.mkdir()
(src / "lib.rs").write_text("""
#[cfg(not(test))]
pub struct Normal;
#[cfg(not(test))]
impl Normal { pub fn expect(self, _: &str) {} }
#[cfg(not(test))]
pub fn use_normal() { Normal.expect("own"); }
#[cfg(test)]
#[path="../checks.rs"]
mod checks;
""")
(root / "checks.rs").write_text("""#[test]
fn test() {
    let input = std::env::var("CONTROL");
    input.expect("missing");
}
""")
reference = subprocess.run(["cargo", "clippy", "--offline", "--all-targets",
                            "--message-format=json", "--", "-Dwarnings"],
                           cwd=root, stdout=subprocess.PIPE, check=False)
expected = []
for line in reference.stdout.splitlines():
    record = json.loads(line)
    if record["reason"] == "compiler-message" and record["message"]["level"] == "error":
        message = record["message"]
        point = next(s for s in message["spans"] if s["is_primary"])
        expected.append((message["code"]["code"], point["line_start"], point["column_start"]))
if reference.returncode != 101 or expected != [("clippy::expect_used", 4, 5)]:
    raise ValueError(expected)
scan = subprocess.run(["target/release/whippy", root, "--evidence", "--message-format=json"],
                      stdout=subprocess.PIPE, check=False)
report = json.loads(scan.stdout)
actual = [(d["code"], d["line"], d["column"]) for d in report["diagnostics"]]
if scan.returncode != 1 or actual != expected:
    raise ValueError((expected, actual, report.get("evidence")))
owners = [fact["answer"].get("definition", {}).get("method", {}).get("owner", {}).get("path")
          for fact in report["evidence"]["src/lib.rs"]]
if "Normal" not in owners:
    raise ValueError(report["evidence"])
print("Normal receiver and test-only Result agree with Clippy", actual)
