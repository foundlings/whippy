"""Run the installed Clippy driver on a synthetic control."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from oracle import Site, observations


def reference(path, *, invocation_sites=True):
    if not path.resolve().is_relative_to(Path("corpus").resolve()):
        raise ValueError("expected a checked-in control")
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        run = subprocess.run(
            ["clippy-driver", "--edition=2024", "--emit=metadata", "--check-cfg=cfg()",
             "-Dwarnings", "--error-format=json", "--out-dir", directory, path],
            env=dict(os.environ, CLIPPY_CONF_DIR=str(path.parent.resolve())),
            stderr=subprocess.PIPE, text=True, check=False)
    if run.returncode not in (0, 1):
        raise ValueError(run.stderr[:500])
    sites = []
    for line in run.stderr.splitlines():
        item = json.loads(line)
        if item["level"] != "error":
            continue
        if not item["code"] and item["message"].startswith("aborting due to "):
            continue
        if not item["code"] or re.fullmatch("E[0-9]+", item["code"]["code"]):
            raise ValueError(item["message"])
        primary = next(span for span in item["spans"] if span["is_primary"])
        while invocation_sites and primary.get("expansion"):
            primary = primary["expansion"]["span"]
        if Path(primary["file_name"]).resolve() != path.resolve():
            raise ValueError(primary["file_name"])
        sites.append(Site(item["code"]["code"], path.name, primary["line_start"],
                          primary["column_start"]))
    if bool(run.returncode) != bool(sites):
        raise ValueError("driver status inconsistent with diagnostics")
    return sites


def scan(source, *, deny_warnings=True):
    folder = Path(tempfile.mkdtemp(prefix="live.", dir="scratch"))
    print(folder, flush=True)
    shutil.copyfile(source, folder / source.name)
    warnings = '[lints.rust]\nwarnings = "deny"\n' if deny_warnings else ""
    (folder / "Cargo.toml").write_text(f"""
[workspace]
[package]
name = "live"
edition = "2024"
version = "0.1.0"
[[bin]]
name = "live"
path = "{source.name}"
test = false
{warnings}""")
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=folder, check=True)
    run = subprocess.run(["target/release/whippy", folder, "--message-format=json"],
                         stdout=subprocess.PIPE, check=False)
    (folder / "report.json").write_bytes(run.stdout)
    report = json.loads(run.stdout)
    actual = observations(report)
    if run.returncode != {"clean": 0, "findings": 1, "incomplete": 3}[report["outcome"]]:
        raise ValueError("exit mismatch")
    return folder, report, actual
