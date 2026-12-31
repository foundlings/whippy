"""Compare Whippy's primary lint locations against the pinned Clippy UI output.

The retained baseline protects previously matched primary locations.
From the repo root, run `python3 scripts/ui_workspace.py fetch` once, build both binaries
with `cargo build --offline --release -j 2 -p whippy -p whippy-worker`
and run `python3 scripts/compare-ui.py`. To propose an update, run
`python3 scripts/compare-ui.py --write-baseline scratch/ui-matches.json`.
The comparison must pass first, and the candidate must be a new file.
Review the candidate against corpus/control/ui-matches.json before replacing
the checked-in baseline. Ordinary comparisons never modify the baseline.
"""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

from oracle import Site, compare, observations, require_ui_score, write_ui_baseline
from rule_counts import counts as rule_counts, describe
from replay_binaries import require_worker, scanner_pair
from replay_directory import replay_directory
from ui_cases import read_cases
from ui_coverage_routes import load_routes
from scan_ui import references as ordinary_references
from ui_profiles import compatible_only, require_denied, require_profiles
from ui_workspace import check_output, prepare


def scan(binary, folder, flags):
    # Metadata can restore existing libraries. No scan inherits another scan's output.
    with tempfile.TemporaryDirectory(dir="scratch") as output:
        target = Path(output).resolve()
        print("selected scan", flags, target, flush=True)
        start = time.time_ns()
        run = subprocess.run([binary, folder, "--message-format=json", *flags],
                             env=dict(os.environ, CARGO_TARGET_DIR=str(target), WHIPPY_CACHE_DIR=""),
                             stdout=subprocess.PIPE, check=False)
        check_output(folder, target, start)
        return run


def score(run, folder, cases, compat):
    (folder / "report.json").write_bytes(run.stdout)
    report = json.loads(run.stdout)
    require_worker(report)
    actual = observations(report)
    status = {"clean": 0, "findings": 1, "incomplete": 3}[report["outcome"]]
    if compat:
        status = int(any(d.get("severity") != "warning" for d in report["diagnostics"]))
    if run.returncode != status:
        raise ValueError("exit mismatch")
    registry = {row["name"]: row for row in report["coverage"]}
    names = {name for name in registry if name.startswith("clippy::")}
    routes = load_routes(names, cases, ordinary_references())
    print("verification routes:", len(routes.selected), "selected,",
          len(routes.ordinary), "ordinary only,", len(routes.independent), "independent driver only")
    # Only score the selected Clippy names. Rustc lints require independent controls.
    left = Counter(site for site in cases if site.lint in names)
    right = Counter(site for site in actual if site.lint in names)
    result = {
        "scope": report["scope"], "outcome": report["outcome"],
        "coverage": registry, "lints": compare(left, right, names),
        "missed": [vars(site) for site in sorted((left - right).elements())],
        "false": [vars(site) for site in sorted((right - left).elements())],
        "unscored_reference": [vars(site) for site in cases if site.lint not in names],
        "outside_set": [vars(site) for site in actual if site.lint not in names],
    }
    result["summary"] = {"clippy": rule_counts(result["lints"], "clippy")}
    (folder / "comparison.json").write_text(json.dumps(result, indent=2) + "\n")
    print(describe("clippy", result["summary"]["clippy"]))
    print(report["scope"], report["outcome"], len(names), "Clippy names")
    unscored = Counter(site["lint"] for site in result["unscored_reference"])
    print("unscored reference sites", unscored.total(), "across", len(unscored), "lints")
    print("found", (left & right).total(), "missed", (left - right).total(),
          "false", (right - left).total())

    for name in ("clippy::unwrap_used", "clippy::expect_used"):
        required = {Site(name, "ui/unwrap_expect_used.rs", line, 5)
                    for line in ({"clippy::unwrap_used": [26, 45, 51],
                                  "clippy::expect_used": [29, 48, 54]}[name])}
        if not required <= set(left):
            raise ValueError(f"incorrect UI positive locations: {required - set(left)}")
        if not required <= set(right) or result["lints"][name]["false"]:
            raise ValueError(f"direct method regression: {required - set(right)}")
    for name in ("clippy::unwrap_used", "clippy::expect_used"):
        if result["lints"][name]["missed"]:
            raise ValueError(f"missed qualified calls for {name}: {result['lints'][name]}")
    for name in ("clippy::as_conversions", "clippy::too_many_arguments"):
        counts = result["lints"][name]
        if not counts["found"] or counts["missed"] or counts["false"]:
            raise ValueError(f"UI regression for {name}: {counts}")
    macro_path = "ui-toml/disallowed_macros/disallowed_macros.rs"
    macro_sites = Counter(Site("clippy::disallowed_macros", macro_path, line, column)
                          for line, column in ((11, 5), (13, 5), (15, 5), (17, 5), (20, 14), (24, 13),
                                               (26, 5), (28, 9), (30, 12), (32, 5), (34, 13),
                                               (40, 1), (46, 5), (51, 5), (56, 5), (60, 10)))
    observed = Counter(site for site in right.elements()
                       if site.path == macro_path and site.lint == "clippy::disallowed_macros")
    if macro_sites - left or observed != macro_sites:
        raise ValueError(f"macro calls missing {macro_sites - observed}, extra {observed - macro_sites}")

    require_ui_score(left, right)
    overlaps = Counter(Site("clippy::match_overlapping_arm", "ui/match_overlapping_arm.rs", line, 9)
                       for line in (9, 16, 54, 80, 86, 99, 109, 124))
    if overlaps - left or overlaps - right:
        raise ValueError(("overlapping arm locations", overlaps - left, overlaps - right))
    field = Site("clippy::redundant_field_names", "ui/redundant_field_names.rs", 77, 25)
    if left[field] != 1 or right[field] != 1:
        raise ValueError(("local field template regression", field, left[field], right[field]))
    if compat:
        required = compatible_only()
        if required - left or required - right:
            raise ValueError(("Clippy profile sites", required - left, required - right))
        output = Site("clippy::default_numeric_fallback", "ui/default_numeric_fallback_i32.rs", 95, 29)
        if left[output] != 1 or right[output] != 1:
            raise ValueError(("Clippy profile closure output", output, left[output], right[output]))

    # Pin direct overloads and borrowed integer operands separately from method calls.
    operators = Counter({site: count for site, count in left.items()
                         if site.lint == "clippy::arithmetic_side_effects"
                         and site.path == "ui/arithmetic_side_effects.rs"
                         and (311 <= site.line <= 489 or 517 <= site.line <= 521)})
    if operators.total() != 92 or operators - right:
        raise ValueError(f"missing arithmetic operators: {(operators - right).total()} of {operators.total()}")

    divisors = Counter({site: count for site, count in left.items()
                        if site.lint == "clippy::arithmetic_side_effects"
                        and site.path == "ui/arithmetic_side_effects.rs"
                        and 493 <= site.line <= 511})
    if divisors.total() != 9 or divisors - right:
        raise ValueError(f"missing method divisors: {(divisors - right).total()} of {divisors.total()}")

    operator_methods = Counter({site: count for site, count in left.items()
                                if site.lint == "clippy::arithmetic_side_effects"
                                and site.path == "ui/arithmetic_side_effects.rs"
                                and site.line in {656, 661, 682, 684}})
    if operator_methods.total() != 4 or operator_methods - right:
        raise ValueError(f"missing operator methods: {operator_methods - right}")

    nested_arithmetic = Counter({site: count for site, count in left.items()
                                 if site.lint == "clippy::arithmetic_side_effects"
                                 and site.path == "ui/arithmetic_side_effects.rs"
                                 and site.line in {523, 537, 539}})
    if nested_arithmetic.total() != 3 or nested_arithmetic - right:
        raise ValueError(f"missing nested arithmetic: {nested_arithmetic - right}")

    arithmetic = "clippy::arithmetic_side_effects"
    expected_arithmetic = Counter({site: count for site, count in left.items() if site.lint == arithmetic})
    observed_arithmetic = Counter({site: count for site, count in right.items() if site.lint == arithmetic})
    if expected_arithmetic.total() != 131 or observed_arithmetic != expected_arithmetic:
        raise ValueError({"expected_count": expected_arithmetic.total(),
                          "missed": expected_arithmetic - observed_arithmetic,
                          "extra": observed_arithmetic - expected_arithmetic})

    for lint, path, lines, count in (
        ("clippy::cast_lossless", "ui/cast_lossless_integer.rs", None, 40),
        ("clippy::useless_conversion", "ui/useless_conversion.rs",
         {9, 11, 24, 138, 140, 142, 144, 150, 156, 163, 166}, 11),
    ):
        required = Counter({site: n for site, n in left.items()
                            if site.lint == lint and site.path == path
                            and (lines is None or site.line in lines)})
        if required.total() != count or required - right:
            raise ValueError(f"missing {lint} sites: {required - right} of {count}")

    # Both casts on line 68 start at the same location.
    for lint, fixture, lines in (
        ("default_numeric_fallback", "default_numeric_fallback_i32",
         [12, 14, 14, 14, 18, 18, 18, 18, 48, 57, 64, 73, 110, 114]),
        ("indexing_slicing", "indexing_slicing_index", [13, 42, 60, 63, 74, 76, 78, 90, 92]),
        ("indexing_slicing", "indexing_slicing_slice",
         [108, 110, 112, 114, 114, 117, 120, 122, 138, 140, 143, 145, 163, 167, 171]),
        ("useless_conversion", "useless_conversion",
         [55, 61, 68, 75, 81, 146, 148, 169, 208, 210, 430, 432, 455, 456, 457, 470]),
        ("integer_division", "integer_division", [9, 12, 15, 21]),
        ("cast_possible_truncation", "cast",
         [45, 48, 52, 55, 58, 61, 64, 68, 68, 74, 77, 80, 83, 104, 108, 113, 132, 538, 549, 602]),
    ):
        selected = Counter({site: n for site, n in left.items()
                            if site.lint == f"clippy::{lint}" and site.path == f"ui/{fixture}.rs"
                            and site.line in lines})
        required = selected
        if required.total() != len(lines) or required - right:
            raise ValueError(f"missing {fixture} sites: {required - right} of {len(lines)}")

    for lint, count in (("clippy::bad_bit_mask", 38), ("clippy::ineffective_bit_mask", 92),
                        ("clippy::map_unwrap_or", 17), ("clippy::string_slice", 4),
                        ("clippy::mod_module_files", 1)):
        required = Counter({site: n for site, n in left.items() if site.lint == lint})
        if required.total() != count or required - right:
            raise ValueError(f"missing {lint} sites: {required - right} of {count}")

    return report, routes, left & right


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--write-baseline", type=Path, metavar="NEW_FILE",
                    help="write a candidate baseline after all checks pass")
profiles = parser.add_mutually_exclusive_group()
profiles.add_argument("--both", action="store_true", help="check native and Clippy on one staged workspace")
profiles.add_argument("--compat", choices=["clippy"], help="check the explicit Clippy profile")
parser.add_argument("--keep-replay", action="store_true",
                    help="print and retain the staged directory for inspection")
args = parser.parse_args()
if (args.compat or args.both) and args.write_baseline:
    parser.error("the retained UI baseline tracks native behavior")

os.environ["CARGO_NET_OFFLINE"] = "true"
os.environ["RAYON_NUM_THREADS"] = "4"
subprocess.run(["python3", "scripts/clippy-corpus.py"], check=True)
cases = read_cases()
control = Site("clippy::unwrap_used", "ui/unwrap_expect_used.rs", 26, 5)
if control not in cases:
    raise ValueError("missing positive control")
with replay_directory("ui.", keep=args.keep_replay) as folder:
    prepare(folder)
    print("prepared selected workspace", folder, flush=True)
    with scanner_pair(Path("target/release/whippy"), folder) as (binary, digests):
        print("Replay binaries", json.dumps(digests, sort_keys=True), flush=True)
        if args.both or not args.compat:
            native = scan(binary, folder, [])
        if args.both or args.compat:
            compatible = scan(binary, folder, ["--compat=clippy"])
            denied = scan(binary, folder, ["--compat=clippy", "-Dwarnings"])

    # Publish receipts only after all scanners have finished reading the fixture.
    if args.both or not args.compat:
        result = folder / "native" if args.both else folder
        result.mkdir(exist_ok=True)
        normal, normal_routes, matched = score(native, result, cases, False)
    if args.both or args.compat:
        result = folder / "clippy" if args.both else folder
        result.mkdir(exist_ok=True)
        (result / "denied.json").write_bytes(denied.stdout)
        profile, profile_routes, _ = score(compatible, result, cases, True)
        strict = json.loads(denied.stdout)
        require_worker(strict)
        require_denied(profile, strict, denied.returncode)
        if Counter(observations(strict)) != Counter(observations(profile)):
            raise ValueError("denied warnings changed diagnostic sites")
    if args.both:
        require_profiles(normal, profile, normal_routes, profile_routes)
    if args.write_baseline is not None:
        write_ui_baseline(args.write_baseline, matched)
        print(f"wrote baseline candidate {args.write_baseline}")
