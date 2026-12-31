"""Compare Cargo's inner cfg checks on loaded integration-test modules."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, parse_whippy, require

WHIPPY = Path(os.environ.get("WHIPPY", "target/release/whippy")).resolve()
LINT = "unexpected_cfgs"


def write(root, path, text):
    file = root / path
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(text)


def project(root, condition):
    write(root, "Cargo.toml", '''[package]
name = "inner-test-cfg-control"
version = "0.1.0"
edition = "2024"

[workspace]

[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ["cfg(declared_flag)"] }
''')
    write(root, "tests/inner_cfg.rs", '''mod node;
#[cfg(any())]
mod unloaded;

#[test]
fn test_target_loads_node() {}
''')
    write(root, "tests/node.rs", f'''#![cfg({condition})]
#![cfg(test)]

fn disabled_body_is_not_checked() {{
    definitely_missing();
}}
''')
    write(root, "tests/unloaded.rs", '''#![cfg(not_a_known_condition)]

fn unloaded_body_is_not_checked() {
    definitely_missing();
}
''')


def cargo(root):
    run = subprocess.run(
        ["cargo", "test", "--offline", "--no-run", "--test", "inner_cfg",
         "--message-format=json"],
        cwd=root, text=True, capture_output=True, check=False,
        env=dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_BUILD_JOBS="4"),
    )
    if run.returncode:
        raise ValueError(run.stderr[-1200:])
    sites = Counter()
    for line in run.stdout.splitlines():
        if not line.startswith("{"):
            continue
        record = json.loads(line)
        if record.get("reason") != "compiler-message":
            continue
        message = record["message"]
        if message.get("code", {}).get("code") != LINT:
            continue
        primary = next(span for span in message["spans"] if span["is_primary"])
        path = Path(primary["file_name"])
        if path.is_absolute():
            path = path.relative_to(root)
        sites[Finding(LINT, path.as_posix(), primary["line_start"],
                      primary["column_start"], message["level"])] += 1
    return sites


def scan(root, expected):
    run = subprocess.run(
        [str(WHIPPY), str(root), "--message-format=json"],
        text=True, capture_output=True, check=False,
        env=dict(os.environ, WHIPPY_CACHE_DIR=""),
    )
    require("Whippy", expected, parse_whippy(run.returncode, run.stdout))
    return json.loads(run.stdout)


Path("scratch").mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir="scratch", prefix="inner-test-cfg.") as folder:
    root = Path(folder).resolve()
    project(root, "not_a_known_condition")
    expected = Counter({Finding(LINT, "tests/node.rs", 1, 8, "warning"): 1})
    require("pinned Cargo", expected, cargo(root))
    clean = scan(root, expected)

    project(root, "declared_flag")
    edited_expected = Counter()
    require("pinned Cargo edit", edited_expected, cargo(root))
    edited = scan(root, edited_expected)
    compare_served(WHIPPY, root, root / "cache", root / "tests/node.rs",
                   [("#![cfg(not_a_known_condition)]", clean),
                    ("#![cfg(declared_flag)]", edited),
                    ("#![cfg(not_a_known_condition)]", clean)])
    print("loaded inner cfg, known cfg, disabled body, unloaded child and reversal matched")
