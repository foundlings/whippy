"""Compare Whippy to direct clippy-driver output for local controls."""
import json
from pathlib import Path

from live import reference, reference_levels, scan
from oracle import Site, compare
from rule_counts import counts, describe, require_live_controls, require_rustc_only

source = Path("corpus/control/main.rs")
expected = reference(source)
rustc = [site for site, level in reference_levels(source, compiler_only=True, deny_warnings=True)
         if level == "error"]
require_rustc_only(expected, rustc)
if Site("clippy::unwrap_used", "main.rs", 30, 17) not in expected:
    raise ValueError("missing live control")
folder, report, actual = scan(source)
names = {row["name"] for row in report["coverage"]}
if not names:
    raise ValueError("missing registry")
edition_source = Path("corpus/control/compiler-editions/main.rs")
edition_sites = [
    Site("array_into_iter", "main.rs", 5, 19),
    Site("boxed_slice_into_iter", "main.rs", 7, 19),
    Site("named_arguments_used_positionally", "main.rs", 8, 21),
    Site("function_casts_as_integer", "main.rs", 9, 18),
    Site("function_item_references", "main.rs", 10, 22),
    Site("c_void_returns", "main.rs", 13, 17),
]
for compiler_only in (False, True):
    observed = reference_levels(edition_source, compiler_only=compiler_only,
                                deny_warnings=True, edition=2018)
    if sorted(observed) != sorted((site, "error") for site in edition_sites):
        raise ValueError(("compiler edition reference changed", compiler_only, observed))
_, edition_report, edition_actual = scan(edition_source, edition=2018)
if (sorted(edition_actual) != sorted(edition_sites)
        or {row["severity"] for row in edition_report["diagnostics"]} != {"error"}):
    raise ValueError(("compiler edition comparison changed", edition_actual))
require_live_controls(expected, actual, names)
result = compare(expected, actual, names)
summary = {family: counts(result, family) for family in ("rustc", "clippy")}
for family, totals in summary.items():
    print(describe(f"clippy-driver {family}", totals))
compiler_actual = [site for site in actual if not site.lint.startswith("clippy::")]
standalone = compare(rustc, compiler_actual, {site.lint for site in rustc})
standalone_score = counts(standalone, "rustc")
print(describe("rustc alone", standalone_score))
(folder / "comparison.json").write_text(json.dumps({
    "lints": result, "summary": summary, "expected": [vars(site) for site in expected],
    "untracked_reference": [vars(site) for site in expected if site.lint not in names],
    "actual": [vars(site) for site in actual], "coverage": report["coverage"],
    "rustc_alone": {"expected": [vars(site) for site in rustc],
                    "lints": standalone, "summary": standalone_score},
}, indent=2) + "\n")
for lint, counts in result.items():
    if any(counts.values()):
        print(lint, counts)
overlap = Site("clippy::match_overlapping_arm", "main.rs", 36, 9)
if expected.count(overlap) != 1 or actual.count(overlap) != 1:
    raise ValueError("missing first duplicated match arm")
for required in ("clippy::match_overlapping_arm", "unused_variables", "dropping_copy_types", "unsafe_code", "unreachable_patterns", "clippy::unwrap_used", "clippy::expect_used"):
    if result[required] != {"found": 1, "missed": 0, "false": 0}:
        raise ValueError(f"live regression for {required}: {result[required]}")
if result["unfulfilled_lint_expectations"] != {"found": 2, "missed": 0, "false": 0}:
    raise ValueError("expected the short signature and the identity parameter expectation")

module = Path("corpus/control/special-module/main.rs")
module_site = Site("special_module_name", "main.rs", 1, 1)
for compiler_only in (False, True):
    if reference_levels(module, compiler_only=compiler_only, deny_warnings=True) != [(module_site, "error")]:
        raise ValueError(("special-module reference changed", compiler_only))
_, module_report, module_sites = scan(module, modules=("lib.rs",))
if module_sites != [module_site] or [row["severity"] for row in module_report["diagnostics"]] != ["error"]:
    raise ValueError(("special-module comparison changed", module_sites))
print("Both drivers and Whippy matched the separate crate-root module control.")
