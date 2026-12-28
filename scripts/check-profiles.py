"""Check user-visible locations, status and remaining gaps for each profile."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

BINARY = Path("target/release/whippy").resolve()
LINT = "clippy::too_many_arguments"
SOURCE = """pub fn many(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) -> [u8; 8] {
    [a, b, c, d, e, f, g, h]
}
"""


def run(root, status, *args, stdin=""):
    result = subprocess.run([BINARY, *args], cwd=root, input=stdin, text=True, capture_output=True,
                            env=dict(os.environ, CARGO_NET_OFFLINE="true",
                                     WHIPPY_CACHE_DIR=str(root / "cache")), timeout=120)
    if result.returncode != status:
        raise ValueError((args, status, result.returncode, result.stdout[:240], result.stderr[:240]))
    return result.stdout


def check_report(report, level, column):
    expected = [] if level == "allow" else [
        (LINT, "src/lib.rs", 1, column, "warning" if level == "warn" else "error")]
    actual = [(d["code"], d["path"], d["line"], d["column"], d["severity"])
              for d in report["diagnostics"]]
    if actual != expected or report["outcome"] != ("findings" if expected else "incomplete"):
        raise ValueError((expected, actual, report["outcome"]))
    if not any(row["name"] == LINT and row["status"] != "exact" for row in report["coverage"]):
        raise ValueError("lost coverage gap")


def clippy(root, level):
    flags = {"warn": "-W", "deny": "-D", "allow": "-A"}
    result = subprocess.run(["clippy-driver", "--edition=2024", "--crate-type=lib",
                             "--emit=metadata", "--error-format=json", flags[level], LINT,
                             "--out-dir", "reference", "src/lib.rs"], cwd=root,
                            capture_output=True, text=True, timeout=30)
    findings = []
    for line in result.stderr.splitlines():
        item = json.loads(line)
        if item.get("code") and item["code"]["code"] == LINT:
            findings.extend((s["line_start"], s["column_start"], item["level"])
                            for s in item["spans"] if s["is_primary"])
    expected = [] if level == "allow" else [(1, 1, "warning" if level == "warn" else "error")]
    if findings != expected or result.returncode != int(level == "deny"):
        raise ValueError((result.returncode, findings, result.stderr[:220]))


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    root = Path(directory).resolve()
    (root / "src").mkdir()
    (root / "reference").mkdir()
    (root / "src/lib.rs").write_text(SOURCE)
    (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname = "profiles"\nversion = "0.1.0"\n')
    for level in ("warn", "deny", "allow"):
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="profiles"\nversion="0.1.0"\nedition="2024"\n'
            f'[lints.clippy]\ntoo_many_arguments="{level}"\n')
        clippy(root, level)
        for profile, column in (("clippy", 1), ("nagz", 8), ("native", 1)):
            flags = [] if profile == "native" else [f"--compat={profile}"]
            status = (3 if level == "allow" else 1) if not flags else int(level == "deny")
            check_report(json.loads(run(root, status, *flags, "--message-format=json")), level, column)
            text = run(root, status, *flags)
            if f"partial {LINT}" not in text:
                raise ValueError("lost human coverage gap")
            headers = [line.partition(": ")[0] for line in text.splitlines()
                       if f"[{LINT}]" in line]
            expected = {"warn": [f"warning[{LINT}]"], "deny": [f"error[{LINT}]"], "allow": []}
            if headers != expected[level]:
                raise ValueError((profile, level, expected[level], headers))
            if level != "allow" and f"--> src/lib.rs:1:{column} " not in text:
                raise ValueError(text[:240])
            responses = run(root, status, *flags, "--serve", stdin="scan\nscan\n").splitlines()
            if len(responses) != 2:
                raise ValueError("missing serve response")
            for response in responses:
                check_report(json.loads(response), level, column)
    for flags in (["--compat=other"], ["--compat=clippy", "--compat=nagz"],
                  ["--compat=nagz", "--compat=nagz"], ["--compat=clippy", "--traversal-only"],
                  ["--traversal-only", "--compat=nagz"], ["--compat=nagz", "missing"]):
        if json.loads(run(root, 2, *flags, "--message-format=json"))["outcome"] != "failed":
            raise ValueError(flags)
    (root / "src/lib.rs").write_text("pub fn bad(\n")
    for profile in ("nagz", "clippy", "native"):
        flags = [] if profile == "native" else [f"--compat={profile}"]
        text = run(root, 1, *flags)
        if "error[parse]: " not in text or "warning[parse]" in text:
            raise ValueError((profile, "parse severity", text[:240]))
        report = json.loads(run(root, 1, *flags, "--message-format=json"))
        if not any(item["code"] == "parse" for item in report["diagnostics"]):
            raise ValueError("lost source error")
    print("profile positions, statuses, serving, errors and visible coverage checked")
