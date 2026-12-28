"""Run Whippy before Clippy and prove only the reference executes a test derive."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

from ui_workspace import check_output

root = Path(tempfile.mkdtemp(prefix="derive.", dir="scratch")).resolve()
(root / "derive").mkdir()
(root / "Cargo.toml").write_text("""
[workspace]
members = ["derive"]
[package]
name = "consumer"
edition = "2024"
version = "0.1.0"
[lib]
path = "lib.rs"
test = false
doctest = false
[dependencies]
custom = { path = "derive" }
""")
(root / "derive/Cargo.toml").write_text("""
[package]
name = "custom"
edition = "2024"
version = "0.1.0"
[lib]
path = "lib.rs"
proc-macro = true
test = false
doctest = false
""")
(root / "derive/lib.rs").write_text("""
use proc_macro::TokenStream;
#[proc_macro_derive(Watch)]
pub fn watch(_: TokenStream) -> TokenStream {
    std::fs::write(env!("WHIPPY_DERIVE_MARKER"), "executed").expect("write control");
    "const _: () = ();".parse().expect("control item")
}
""")
(root / "clippy.toml").write_text('disallowed-macros = ["custom::Watch"]\n')
(root / "lib.rs").write_text("""use custom::Watch as Alias;
#[derive(Debug, Alias)]
pub struct First;
#[deny(clippy::disallowed_macros)]
#[derive(custom::Watch, Clone)]
pub struct Second;
#[allow(clippy::disallowed_macros)]
#[derive(Alias)]
pub struct Quiet;
#[derive(Debug)]
pub struct Unrelated;
""")
marker = root / "executed"
env = dict(os.environ, WHIPPY_DERIVE_MARKER=str(marker), CARGO_NET_OFFLINE="true",
           CARGO_TARGET_DIR=str(root / "metadata"))
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, env=env, check=True)
start = time.time_ns()
scan = subprocess.run(["target/release/whippy", root, "--message-format=json"],
                      stdout=subprocess.PIPE, check=False, env=env)
check_output(root, root / "metadata", start)
if marker.exists() or any(p.name.startswith(("libcustom-", "libconsumer-"))
                          for p in (root / "metadata").rglob("*")):
    raise ValueError("Whippy built or ran the control")
report = json.loads(scan.stdout)
(root / "report.json").write_bytes(scan.stdout)
lint = "clippy::disallowed_macros"
actual = Counter((d["path"], d["line"], d["column"], d["severity"])
                 for d in report["diagnostics"] if d["code"] == lint)
driver = subprocess.run(["cargo", "clippy", "--offline", "--lib", "--message-format=json"],
                        cwd=root, env=dict(env, CARGO_TARGET_DIR=str(root / "target")),
                        stdout=subprocess.PIPE, check=False)
expected = Counter()
for line in driver.stdout.splitlines():
    msg = json.loads(line).get("message") or {}
    if (msg.get("code") or {}).get("code") == lint:
        for span in msg["spans"]:
            if span["is_primary"]:
                expected[span["file_name"], span["line_start"], span["column_start"], msg["level"]] += 1
if driver.returncode != 101 or marker.read_text() != "executed" or expected != Counter([
        ("lib.rs", 2, 17, "warning"), ("lib.rs", 5, 10, "error")]):
    raise ValueError((driver.returncode, expected))
if scan.returncode != 1 or actual != expected:
    raise ValueError((root, scan.returncode, expected - actual, actual - expected))
print("disallowed derives", actual.total(), "matched, only Clippy ran the control")
