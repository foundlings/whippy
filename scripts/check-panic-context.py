"""Compare test exemptions in a harness with no normal mode to mask a miss."""
from collections import Counter
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path(tempfile.mkdtemp(prefix="panic-context.", dir="scratch"))
shutil.copyfile("corpus/typed/panic_context.rs", root / "context.rs")
(root / "Cargo.toml").write_text("""
[workspace]
[package]
name = "contexts"
version = "0.1.0"
edition = "2024"
[[test]]
name = "context"
path = "context.rs"
""")
lint = "clippy::panic"
for allow in ("true", "false"):
    (root / "clippy.toml").write_text(f"allow-panic-in-tests = {allow}\n")
    run = subprocess.run(["cargo", "clippy", "--offline", "--test", "context",
                          "--target-dir", f"target-{allow}", "--message-format=json"],
                         cwd=root, stdout=subprocess.PIPE, check=False)
    expected = Counter()
    for line in run.stdout.splitlines():
        msg = json.loads(line).get("message") or {}
        if (msg.get("code") or {}).get("code") == lint:
            for span in msg["spans"]:
                if span["is_primary"]:
                    expected[span["line_start"], span["column_start"], msg["level"]] += 1
    scan = subprocess.run(["target/release/whippy", root, "--message-format=json"],
                          stdout=subprocess.PIPE, check=False)
    actual = Counter((d["line"], d["column"], d["severity"])
                     for d in json.loads(scan.stdout)["diagnostics"] if d["code"] == lint)
    controls = Counter([(3, 5, "warning"), (7, 25, "error"), (21, 5, "warning"),
                        (25, 5, "error"), (28, 5, "warning")])
    if allow == "false":
        controls.update([(10, 13, "warning"), (13, 23, "warning"), (15, 17, "warning"),
                         (32, 5, "warning")])
    if run.returncode != 101 or expected != controls:
        raise ValueError((allow, run.returncode, expected))
    if scan.returncode != 1 or actual != expected:
        raise ValueError((allow, scan.returncode, expected - actual, actual - expected))
    print("panic exemptions", allow, actual.total(), "matched")
