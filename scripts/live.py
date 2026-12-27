"""Run the installed Clippy driver on a synthetic control."""
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

from oracle import Site


def reference(path):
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
        while primary.get("expansion"):
            primary = primary["expansion"]["span"]
        if Path(primary["file_name"]).resolve() != path.resolve():
            raise ValueError(primary["file_name"])
        sites.append(Site(item["code"]["code"], path.name, primary["line_start"],
                          primary["column_start"]))
    if bool(run.returncode) != bool(sites):
        raise ValueError("driver status inconsistent with diagnostics")
    return sites
