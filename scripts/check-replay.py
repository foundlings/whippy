"""Replay exact primary-site multisets and compare an independent licensed control."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from oracle import Site, observations
from project_comparison import compare_project, require_primary_matches
from replay import (arrayvec_library, exact, mutation_cases, report, require_exact,
                    validate_arrayvec_holdout, validate_holdout)


ROOT = Path(__file__).resolve().parents[1]
LINT = "clippy::integer_division"


def show_mutations():
    cases = mutation_cases()
    for name, (expected, actual) in cases.items():
        differences = {lint: counts for lint, counts in report(expected, actual).items()
                       if counts["missed"] or counts["false"]}
        print(f"mutation {name}: {'PASS' if exact(expected, actual) else differences}")
        if (name == "exact") != exact(expected, actual):
            raise ValueError(f"unexpected mutation result for {name}")
        if name != "exact" and not differences:
            raise ValueError(f"mutation escaped exact replay: {name}")


def clippy_output(package, selection):
    run = subprocess.run(["cargo", "clippy", "--offline", "--locked", "--quiet", selection,
                          "--message-format=json"], cwd=package,
                         stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                         text=True, check=False)
    if run.returncode:
        raise ValueError(f"Clippy control failed: {run.stderr[-1500:]}")
    return run.stdout


def clippy_sites(source, work, name):
    package = work / name
    if source.is_file():
        (package / "src").mkdir(parents=True)
        shutil.copyfile(source, package / "src" / "lib.rs")
    else:
        shutil.copytree(source, package / "src")
    (package / "Cargo.toml").write_text(
        f'[workspace]\n[package]\nname="{name}"\nversion="0.1.0"\n'
        'edition="2018"\n[features]\ndefault=[]\nserde=[]\nzeroize=[]\n'
        'borsh=[]\n[lints.clippy]\ninteger_division="warn"\n')
    subprocess.run(["cargo", "generate-lockfile", "--offline", "--quiet"],
                   cwd=package, check=True)
    inspected = work / (name + "-scan")
    shutil.copytree(package, inspected)
    stream = clippy_output(package, "--lib")
    sites = []
    for raw in stream.splitlines():
        record = json.loads(raw)
        message = record.get("message") or {}
        if record.get("reason") != "compiler-message" or not message.get("code"):
            continue
        if message["code"]["code"] != LINT:
            continue
        primary = [span for span in message["spans"] if span["is_primary"]]
        if not primary:
            raise ValueError("Clippy integer_division diagnostic has no primary span")
        span = primary[0]
        source_path = Path(span["file_name"])
        if not source_path.is_absolute():
            source_path = package / source_path
        try:
            relative = source_path.resolve().relative_to(package.resolve()).as_posix()
        except ValueError as error:
            raise ValueError(f"unexpected holdout diagnostic source: {span['file_name']}")
        sites.append(Site(LINT, relative, span["line_start"], span["column_start"]))
    if not sites:
        raise ValueError(f"licensed holdout has no positive controls: {sites}")
    return sites, inspected, package, stream


def whippy_sites(package, cache):
    binary = Path(os.environ.get("WHIPPY", "target/release/whippy"))
    if not binary.is_absolute():
        binary = ROOT / binary
    options = dict(cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                   check=False, timeout=300, env=dict(os.environ, CARGO_NET_OFFLINE="true",
                                                     WHIPPY_CACHE_DIR=str(cache)))
    command = [str(binary), str(package), "--message-format=json"]
    run = subprocess.run(command, **options)
    try:
        report_json = json.loads(run.stdout)
    except json.JSONDecodeError as error:
        raise ValueError(f"Whippy returned invalid JSON: {run.stderr[-1000:]}") from error
    expected_codes = {"clean": 0, "findings": 1, "incomplete": 3}
    if run.returncode != expected_codes.get(report_json.get("outcome")):
        raise ValueError(f"Whippy exit status did not match its report: {run.returncode}")
    warm = subprocess.run(command, **options)
    served = subprocess.run([*command, "--serve"], input="scan\nscan\n", **options)
    if (warm.returncode != run.returncode or served.returncode != run.returncode
            or json.loads(warm.stdout) != report_json
            or list(map(json.loads, served.stdout.splitlines())) != [report_json, report_json]):
        raise ValueError("cold, warm and served holdout reports differ")
    if (package / "target").exists():
        raise ValueError("inspected holdout has build output")
    return report_json, observations(report_json)


def check_features(name, scanned, result):
    pinned = {
        "itoa_replay": [("lib", 1, 7), ("lib", 6, 12), ("lib", 33, 12)],
        "arrayvec_replay": [
            ("lib", 23, 17), ("lib", 28, 11), ("arrayvec", 14, 7), ("arrayvec", 1333, 7),
            ("array_string", 8, 7), ("array_string", 503, 7), ("errors", 2, 7),
            ("errors", 4, 7), ("errors", 34, 7),
        ],
    }
    expected = Counter(("unexpected_cfgs", f"src/{path}.rs", line, col, "warning")
                       for path, line, col in pinned[name])
    builtin = Counter((d["code"], d["path"], d["line"], d["column"], d["severity"])
                      for d in scanned["diagnostics"] if not d["code"].startswith("clippy::"))
    row = result["lints"]["unexpected_cfgs"]
    if row["matched"] != expected.total() or row["missing"] or row["wrong_level"] or row["extra"]:
        raise ValueError((name, "unexpected feature warning comparison", row))
    if builtin != expected:
        raise ValueError((name, "built-in warnings", expected - builtin, builtin - expected))


def require_arrayvec_clone_from_edit(comparison):
    edit = comparison["lints"]["clippy::non_canonical_clone_impl"]
    if (edit["matched_edits"], edit["missing_edits"], edit["extra_edits"]) != (1, 0, 0):
        raise ValueError(f"arrayvec clone_from deletion changed: {edit}")


def main():
    show_mutations()
    integer_source = validate_holdout(ROOT)
    arrayvec_source = validate_arrayvec_holdout(ROOT)
    scratch = ROOT / "scratch"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="replay.", dir=scratch) as directory:
        work = Path(directory)
        holdouts = (
            (integer_source, "itoa_replay", [("src/lib.rs", 38, 9), ("src/lib.rs", 44, 28)]),
            (arrayvec_source, "arrayvec_replay", [("src/arrayvec.rs", 1218, 30)]),
        )
        for source, name, pinned in holdouts:
            expected, package, oracle, stream = clippy_sites(source, work, name)
            if Counter((site.path, site.line, site.column) for site in expected) != Counter(pinned):
                raise ValueError(f"unexpected {name} Clippy locations: {expected}")
            scanned, actual = whippy_sites(package, work / (name + "-cache"))
            library = arrayvec_library(scanned) if name == "arrayvec_replay" else scanned
            result = compare_project(stream.splitlines(), library, oracle)
            if (not result["cargo_success"]
                    or result["lints"][LINT]["matched"] != len(pinned)
                    or result["unlocated"] or result["whippy_issues"]):
                raise ValueError(f"invalid project comparison for {name}")
            print(name, "library diagnostics", json.dumps(result["counts"], sort_keys=True))
            require_primary_matches(result, {"itoa_replay": 5, "arrayvec_replay": 17}[name])
            if name == "arrayvec_replay":
                require_arrayvec_clone_from_edit(result)
                # Only the reference package needs the upstream tests' macro dependency.
                with (oracle / "Cargo.toml").open("a") as manifest:
                    manifest.write('\n[dev-dependencies]\nmatches="=0.1.10"\n')
                subprocess.run(["cargo", "generate-lockfile", "--offline", "--quiet"],
                               cwd=oracle, check=True)
                tests = clippy_output(oracle, "--tests")
                combined = compare_project(tests.splitlines(), scanned, oracle)
                print(name, "test diagnostics", json.dumps(combined["counts"], sort_keys=True))
                require_primary_matches(combined, 18)
                require_arrayvec_clone_from_edit(combined)
            names = {entry["name"] for entry in scanned["coverage"]}
            if LINT not in names:
                raise ValueError(f"Whippy registry does not contain {LINT}")
            actual_for_lint = [site for site in actual if site.lint == LINT]
            print(name, LINT, report(expected, actual_for_lint, [LINT])[LINT])
            require_exact(expected, actual_for_lint, [LINT])
            check_features(name, scanned, result)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"replay check failed: {error}", file=sys.stderr)
        raise SystemExit(1) from error
