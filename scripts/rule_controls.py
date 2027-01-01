"""Compare original, generated Rust controls with a separate locked Whippy scan."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess

from edit_observations import compare_served
from project_edits import cargo_groups
from nagz_differential import Finding, parse_whippy, require

BINARY = Path("target/release/whippy").resolve()


def package(directory, *, edition=2024):
    root = directory / "sample"
    root.mkdir()
    (root / "Cargo.toml").write_text(
        f'[workspace]\n[package]\nname="control"\nversion="0.1.0"\nedition="{edition}"\n'
        '[[bin]]\nname="control"\npath="main.rs"\ntest=false\n')
    (root / "Cargo.lock").write_text('version = 4\n[[package]]\nname="control"\nversion="0.1.0"\n')
    return root


def driver(directory, text, names, *, paired_primary=None, companion_count=1, test_target=None, modules=(), edition=2024, externs=(), suggestions=None, primary_ranges=None, ordered_ranges=None, options=(), compiler="clippy-driver"):
    source = directory / "main.rs" if test_target is None else Path(test_target)
    input_file = source if test_target is None else directory / source
    input_file.write_text(text)
    inputs = {source: test_target or 'main.rs'}
    for module in modules:
        inputs[directory / module] = module
    process = subprocess.run(
        [compiler, *options, f"--edition={edition}", "--emit=metadata", "--error-format=json",
         "--out-dir", directory, *[f"--extern={item}" for item in externs], *(["--test"] if test_target else []), source],
        timeout=180, capture_output=True, cwd=directory if test_target else None,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(directory)))
    findings = Counter()
    for message in map(json.loads, process.stderr.splitlines()):
        code = message["code"]
        if code and code["code"] in names:
            primary_spans = [s for s in message["spans"] if s["is_primary"]]
            if paired_primary is not None and code["code"] == paired_primary[0]:
                primary, *companions = primary_spans
                if isinstance(companion_count, set):
                    if len(companions) not in companion_count:
                        raise ValueError(primary_spans)
                else:
                    require("paired primary count", companion_count, len(companions))
                for companion in companions:
                    if Path(companion["file_name"]) != source:
                        raise ValueError(companion)
                    paired_primary[1][(companion["line_start"], companion["column_start"])] += 1
            else:
                primary, = primary_spans
            filename = inputs.get(Path(primary["file_name"]))
            if filename is None:
                raise ValueError(primary)
            site = Finding(code["code"], filename, primary["line_start"],
                           primary["column_start"], message["level"])
            findings[(site, message["message"])] += 1
            if primary_ranges is not None:
                primary_ranges[site, primary["line_end"], primary["column_end"]] += 1
            if ordered_ranges is not None:
                ordered_ranges[site, tuple(
                    (inputs[Path(span["file_name"])], span["line_start"], span["column_start"],
                     span["line_end"], span["column_end"]) for span in primary_spans
                )] += 1
            if suggestions is not None:
                for group in cargo_groups(message, lambda name: inputs[Path(name)]):
                    suggestions[(site, group)] += 1
        elif message["level"] == "error" and not message["message"].startswith("aborting due to "):
            raise ValueError(message)
    if process.returncode != int(any(s.level == "error" for s, _ in findings)):
        raise ValueError(("driver status", process.returncode))
    return findings


def locations(messages):
    counts = Counter()
    for (site, _), count in messages.items():
        counts[site] += count
    return counts


def primary_ranges(report, names):
    return Counter(
        (Finding(row["code"], row["path"], row["line"], row["column"], row["severity"]),
         span["end_line"], span["end_column"])
        for row in report["diagnostics"] if row["code"] in names
        for span in row.get("primary_spans", [])
        if (span["path"], span["line"], span["column"]) == (row["path"], row["line"], row["column"])
    )


def check(root, text, names, expected, *, messages=False, clippy=False, nagz=False, options=()):
    if clippy and nagz:
        raise ValueError("select one compatibility profile")
    profile = "clippy" if clippy else "nagz" if nagz else None
    (root / "main.rs").write_text(text)
    process = subprocess.run(
        [BINARY, root, "--message-format=json", *options,
         *([f"--compat={profile}"] if profile else [])], capture_output=True, timeout=180,
        env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"))
    findings = parse_whippy(process.returncode, process.stdout, profile=profile is not None)
    actual = Counter({s: count for s, count in findings.items() if s.lint in names})
    require("primary locations and levels", locations(expected), actual)
    report = json.loads(process.stdout)
    if messages:
        observed = Counter((Finding(d["code"], d["path"], d["line"], d["column"], d["severity"]),
                            d["message"]) for d in report["diagnostics"] if d["code"] in names)
        require("messages", expected, observed)
    if (root / "target").exists():
        raise ValueError("unexpected build output")
    return report


def edits(root, *states, clippy=False, nagz=False):
    if clippy and nagz:
        raise ValueError("select one compatibility profile")
    if len(states) < 2:
        raise ValueError("served edit control needs at least two states")
    if len(states) == 2:
        states = (states[0], states[1], states[0])
    compare_served(BINARY, root, root.parent / "cache", root / "main.rs",
                   list(states),
                   profile="clippy" if clippy else "nagz" if nagz else None)
    if (root / "target").exists():
        raise ValueError("unexpected served build output")
