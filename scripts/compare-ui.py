"""Compare Whippy's primary lint locations against the pinned Clippy UI output.

The retained baseline protects previously matched primary locations.
From the repo root, run `python3 scripts/ui_workspace.py fetch` once, build both binaries
with `cargo build --offline --release -j 2 -p whippy -p whippy-worker`
and run `python3 scripts/compare-ui.py`. Use `--both` to check both profiles with
one selected workspace setup. To propose an update, run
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

from oracle import Site, compare, observations, require_ui_score, write_ui_baseline
from rule_counts import counts as rule_counts, describe
from scan_ui import references as ordinary_references
from ui_cases import read_cases
from ui_coverage_routes import load_routes
from ui_profiles import Profile, run_profiles, scan_workspace
from ui_workspace import prepare


def compare_profile(folder, cases, ordinary, profile, run, write_baseline, report_file, comparison_file):
    compat = profile is Profile.CLIPPY
    report = json.loads(run.stdout)
    actual = observations(report)
    status = {"clean": 0, "findings": 1, "incomplete": 3}[report["outcome"]]
    if compat:
        status = int(any(d.get("severity") != "warning" for d in report["diagnostics"]))
    if run.status != status:
        raise ValueError("exit mismatch")
    report_file.write_bytes(run.stdout)
    registry = {row["name"]: row for row in report["coverage"]}
    names = {name for name in registry if name.startswith("clippy::")}
    routes = load_routes(names, cases, ordinary)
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
    comparison_file.write_text(json.dumps(result, indent=2) + "\n")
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
        wrappers = Counter(Site("clippy::redundant_closure", "ui/eta.rs", line, column)
                           for line, column in ((443, 19), (589, 16), (606, 16), (658, 38)))
        if wrappers - left or wrappers - right:
            raise ValueError(("Clippy profile forwarding", wrappers - left, wrappers - right))
        output = Site("clippy::default_numeric_fallback", "ui/default_numeric_fallback_i32.rs", 95, 29)
        if left[output] != 1 or right[output] != 1:
            raise ValueError(("Clippy profile closure output", output, left[output], right[output]))
        casts = Counter(Site("clippy::" + name, "ui/cast.rs", line, 5)
                        for name, lines in (("cast_possible_truncation", (566, 569)),
                                            ("cast_sign_loss", (169, 185))) for line in lines)
        if casts - left or casts - right:
            raise ValueError(("Clippy profile cast regression", casts - left, casts - right))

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

    if write_baseline is not None:
        write_ui_baseline(write_baseline, left & right)
        print(f"wrote baseline candidate {write_baseline}")
    return result

def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write-baseline", type=Path, metavar="NEW_FILE",
                        help="write a candidate baseline after all checks pass")
    profiles = parser.add_mutually_exclusive_group()
    profiles.add_argument("--compat", choices=["clippy"], help="check the explicit Clippy profile")
    profiles.add_argument("--both", action="store_true",
                          help="check native and Clippy profiles after one workspace setup")
    args = parser.parse_args(argv)
    if args.compat and args.write_baseline:
        parser.error("the retained UI baseline tracks native behavior")
    if args.both and args.write_baseline:
        parser.error("--both cannot write a native-only baseline")

    os.environ["CARGO_NET_OFFLINE"] = "true"
    os.environ["RAYON_NUM_THREADS"] = "4"
    cases = read_cases()
    control = Site("clippy::unwrap_used", "ui/unwrap_expect_used.rs", 26, 5)
    if control not in cases:
        raise ValueError("missing positive control")
    ordinary = ordinary_references()
    folder = Path(tempfile.mkdtemp(prefix="ui.", dir="scratch"))
    print(folder, flush=True)

    def setup(workspace):
        subprocess.run(["python3", "scripts/clippy-corpus.py"], check=True)
        prepare(workspace)

    if args.both:
        selected = (Profile.NATIVE, Profile.CLIPPY)
    elif args.compat:
        selected = (Profile.CLIPPY,)
    else:
        selected = (Profile.NATIVE,)
    for profile, profile_run in run_profiles(folder, selected, setup, scan_workspace):
        suffix = f".{profile.value}" if args.both else ""
        if args.both:
            print(f"{profile.value} profile:")
        if profile_run.denied is not None:
            (folder / f"denied{suffix}.json").write_bytes(profile_run.denied.stdout)
        result = compare_profile(
            folder, cases, ordinary, profile, profile_run.normal, args.write_baseline,
            folder / f"report{suffix}.json", folder / f"comparison{suffix}.json",
        )


if __name__ == "__main__":
    main()
