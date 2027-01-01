"""Construct independent UI targets and compare their primary tool diagnostics."""
from collections import Counter
from pathlib import Path
from dataclasses import dataclass
import json
import re
import shutil

from clippy_tree import check_path
from ui_targets import compiler_flags, test_target
from oracle import Site, observations

PACKAGE = "whippy-ui-scan"
AUXILIARY_CRATES = {
    "interior_mutable_const.rs": "interior_mutable_const",
    "non-exhaustive-struct.rs": "non_exhaustive_struct",
}
AUXILIARY_DIRECTIVE = re.compile(
    r"(?m)^[ \t]*//@[ \t]*aux-build:[ \t]*(interior_mutable_const|non-exhaustive-struct)\.rs[ \t]*$"
)
ASYNC_IO_UI = "ui/unused_io_amount.rs"
ASYNC_IO_LOCK = Path(__file__).resolve().parent.parent / "corpus/control/async-io-Cargo.lock"


def isolate_auxiliary(source, paths):
    """Keep auxiliary dependencies out of neighboring fixtures' crate graphs."""
    standalone = []
    for name in paths:
        check_path(name)
        text = (source / name).read_text()
        if name == ASYNC_IO_UI or AUXILIARY_DIRECTIVE.search(text):
            if standalone:
                yield standalone
                standalone = []
            yield [name]
        else:
            standalone.append(name)
    if standalone:
        yield standalone


def attach_auxiliary(source, root, manifest, filename):
    crate = AUXILIARY_CRATES[filename]
    dependency_path = f"auxiliary/{crate}"
    dependency = root / dependency_path
    dependency.mkdir(parents=True)
    shutil.copyfile(source / f"ui/auxiliary/{filename}", dependency / "lib.rs")
    (dependency / "Cargo.toml").write_text(
        f'[package]\nname = "{crate}"\nversion = "0.1.0"\n'
        'edition = "2024"\nbuild = false\n[lib]\npath = "lib.rs"\ntest = false\n'
    )
    manifest.insert(1, f'exclude = ["{dependency_path}"]')
    manifest.extend(["", "[dependencies]",
                     f'{crate} = {{ path = "{dependency_path}" }}'])


def prepare(source, root, paths):
    manifest = ["[workspace]", "[package]", f'name = "{PACKAGE}"', 'edition = "2024"',
                'version = "0.1.0"', "autobins = false", "autotests = false",
                "autoexamples = false", "autobenches = false", "build = false"]
    requirements = Counter()
    auxiliary = None
    async_io = False
    for index, name in enumerate(paths):
        check_path(name)
        if not name.startswith("ui/") or not name.endswith(".rs"):
            raise ValueError(f"unexpected source {name}")
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source / name, path)
        text = path.read_text()
        auxiliary_match = AUXILIARY_DIRECTIVE.search(text)
        if auxiliary_match:
            if len(paths) != 1:
                raise ValueError(f"auxiliary importer must be replayed separately: {name}")
            auxiliary = auxiliary_match[1] + ".rs"
        if name == ASYNC_IO_UI:
            if len(paths) != 1:
                raise ValueError(f"async I/O fixture must be replayed separately: {name}")
            async_io = True
        edition = re.search(r"(?m)^\s*//@\s*edition:\s*(2015|2018|2021|2024)\s*$", text)
        flags = compiler_flags(text)
        harness = test_target(text, flags)
        for feature in ("aux-build", "ignore-target", "only-target", "ignore-bitwidth",
                        "revisions", "needs-asm-support"):
            if re.search(rf"(?m)^\s*//@(?:\[\w+\])?\s*{feature}\b", text):
                requirements[feature] += 1
        if any(flag.strip() != "--test" for flag in flags):
            requirements["additional compiler flags"] += 1
        manifest.extend(["", "[[test]]" if harness else "[[bin]]", f'name = "case_{index}"',
                         f'path = {json.dumps(name)}', f'edition = "{edition[1] if edition else "2024"}"',
                         "test = true" if harness else "test = false"])
    lock = f'version = 4\n\n[[package]]\nname = "{PACKAGE}"\nversion = "0.1.0"\n'
    if auxiliary:
        crate = AUXILIARY_CRATES[auxiliary]
        attach_auxiliary(source, root, manifest, auxiliary)
        lock += (f'dependencies = ["{crate}"]\n\n'
                 f'[[package]]\nname = "{crate}"\nversion = "0.1.0"\n')
    if async_io:
        manifest.extend(["", "[dependencies]", 'futures = "=0.3.34"',
                         'tokio = { version = "=1.55.1", features = ["io-util"] }'])
        shutil.copyfile(ASYNC_IO_LOCK, root / "Cargo.lock")
    (root / "Cargo.toml").write_text("\n".join(manifest) + "\n")
    if not async_io:
        (root / "Cargo.lock").write_text(lock)
    return requirements


def attempt(paths, status, report):
    """Keep only location and accounting data in the public measurement."""
    names = sorted(row["name"] for row in report["coverage"] if row["name"].startswith("clippy::"))
    if not names or len(names) != len(set(names)):
        raise ValueError("missing or repeated registered names")
    outcome = report["outcome"]
    diagnostics = report["diagnostics"]
    result = dict(paths=paths, status=status, outcome=outcome, names=names)
    if outcome == "failed":
        if status != 2 or len(diagnostics) != 1:
            raise ValueError("invalid setup failure")
        return dict(result, failure=diagnostics[0]["code"])
    expected = int(any(row.get("severity") != "warning" for row in diagnostics))
    unread = sorted({r["path"] for r in diagnostics
                     if r["code"] in {"parse", "read"} and r.get("path") in paths})
    if (status != expected or (outcome == "findings") != bool(diagnostics)
            or report["scope"]["units"] != len(paths)
            or report["scope"]["parsed_visits"] < len(paths) - len(unread)):
        raise ValueError(("inconsistent outcome or missing units", outcome, status, paths))
    tool = [row for row in diagnostics if row["code"].startswith("clippy::")]
    spans = observations(dict(report, diagnostics=tool))
    sites = []
    for diagnostic, site in zip(tool, spans, strict=True):
        level = diagnostic["severity"]
        if level not in {"error", "warning"}:
            raise ValueError(f"unexpected severity {level}")
        sites.append([site.lint, site.path, site.line, site.column, level])
    other = Counter(r["code"] for r in diagnostics if not r["code"].startswith("clippy::"))
    gaps = Counter(r["kind"] for r in report["configuration_gaps"])
    return dict(result, sites=sorted(sites), other=dict(other), gaps=dict(gaps), unread=unread)


@dataclass
class Score:
    matches: Counter
    levels: Counter
    missed: Counter
    failed: Counter
    extra: Counter
    untracked: Counter
    other: Counter
    gaps: Counter


def validate_run(run):
    if not run["names"] or run["names"] != sorted(set(run["names"])):
        raise ValueError("invalid saved registry")
    if type(run["status"]) is not int:
        raise ValueError("expected exit status")
    for field in ("requirements", "other", "gaps"):
        if any(type(v) is not int or v < 1 for v in run.get(field, {}).values()):
            raise ValueError(f"invalid counts for {field}")
    if run["outcome"] == "failed":
        if run["status"] != 2 or not run["failure"] or any(k in run for k in ("sites", "other", "gaps")):
            raise ValueError("invalid setup error")
        return
    if run["outcome"] not in {"clean", "incomplete", "findings"} or "failure" in run:
        raise ValueError("invalid outcome")
    if (run["outcome"] == "findings") != bool(run["sites"] or run["other"]):
        raise ValueError("inconsistent findings")
    if (run["unread"] != sorted(set(run["unread"]) & set(run["paths"]))
            or len(run["unread"]) > sum(run["other"].get(k, 0) for k in ("read", "parse"))):
        raise ValueError("inconsistent failed inspections")
    errors = any(level == "error" for *_, level in run["sites"])
    if run["status"] not in (0, 1) or (errors and not run["status"]) or (
            run["status"] and not errors and not run["other"]):
        raise ValueError("inconsistent status")


def compare(expected, runs):
    left = Counter(expected)
    sources = {s.path for s in left}
    seen, failed = set(), set()
    tools = None
    errors, warnings, other, gaps = Counter(), Counter(), Counter(), Counter()
    for run in runs:
        validate_run(run)
        paths = set(run["paths"])
        if not paths or len(paths) != len(run["paths"]) or seen & paths or not paths <= sources:
            raise ValueError("duplicate or unexpected scan input")
        seen.update(paths)
        if tools is None:
            tools = set(run["names"])
        if set(run["names"]) != tools:
            raise ValueError("registry changed within a comparison")
        if run["outcome"] == "failed":
            failed.update(paths)
            continue
        failed.update(run["unread"])
        for name, path, line, column, level in run["sites"]:
            if (name not in tools or path not in paths or path in failed or level not in {"error", "warning"}
                    or type(line) is not int or type(column) is not int or min(line, column) < 1):
                raise ValueError("invalid tool observation")
            counts = errors if level == "error" else warnings
            counts[Site(name, path, line, column)] += 1
        other.update(run["other"])
        gaps.update(run["gaps"])
    if seen != sources or not tools:
        raise ValueError(f"incomplete input set, {len(sources - seen)} missing")
    unavailable = Counter({s: n for s, n in left.items() if s.path in failed})
    remaining = left - unavailable
    matches = remaining & errors
    levels = (remaining - matches) & warnings
    missed = remaining - matches - levels
    extra = errors + warnings - matches - levels
    untracked = Counter({s: n for s, n in missed.items() if s.lint not in tools})
    return Score(matches, levels, missed, unavailable, extra, untracked, other, gaps)
