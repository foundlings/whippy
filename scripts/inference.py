"""Score raw type candidates on exact captured revisions, independently of lint verdicts."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tomllib

from oracle import Site, compare

NAMES = {"clippy::" + name for name in (
    "arithmetic_side_effects", "default_numeric_fallback", "needless_pass_by_value")}


def location(raw, offset):
    if not 0 <= offset < len(raw):
        raise ValueError(offset)
    text = raw[:offset].decode()
    return text.count("\n") + 1, len(text.rsplit("\n", 1)[-1]) + 1


def package(root, relative):
    for directory in Path(relative).parents:
        manifest = root / directory / "Cargo.toml"
        if manifest.is_file():
            return tomllib.loads(manifest.read_text())["package"]["name"]
    raise ValueError(relative)


def sites(logs):
    return {site for _, findings in logs for site in findings if site.lint in NAMES}


def probe(root, logs, worker):
    expected = sites(logs)
    paths = sorted({site.path for site in expected})
    packages = sorted({package(root, path) for path in paths})
    if not paths:
        return {"packages": [], "gaps": {}, "counts": {}, "missed": [], "extra": []}
    run = subprocess.run([worker, root, "--inference", *packages],
                         input="".join(json.dumps(path) + "\n" for path in paths),
                         stdout=subprocess.PIPE, text=True, check=True,
                         env=dict(os.environ, CARGO_NET_OFFLINE="true"))
    gaps = {}
    actual = set()
    for path, line in zip(paths, run.stdout.splitlines(), strict=True):
        response = json.loads(line)
        if "gap" in response:
            gaps[path] = response["gap"]
            continue
        raw = (root / path).read_bytes()
        for lint, offset in response["evidence"]:
            actual.add(Site("clippy::" + lint, path, *location(raw, offset)))
    return {"packages": packages, "gaps": gaps, "counts": compare(expected, actual, NAMES),
            "missed": [vars(site) for site in sorted(expected - actual)],
            "extra": [vars(site) for site in sorted(actual - expected)]}


def summarize(reports):
    packages = set()
    totals = {name: Counter() for name in NAMES}
    gaps = Counter()
    for report in reports:
        packages.update(report["packages"])
        gaps.update(report["gaps"].values())
        for name, counts in report["counts"].items():
            totals[name].update(counts)
    print("Inference", len(packages), "packages", gaps, flush=True)
    for name in sorted(totals):
        print(name, totals[name], flush=True)
    if len(packages) < 20 or any(not c["found"] for c in totals.values()):
        raise ValueError("insufficient inference controls")
