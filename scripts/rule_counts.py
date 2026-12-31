"""Keep independent rule names and matched diagnostic occurrences distinct."""
from collections import Counter

from oracle import Site


def counts(rows, family):
    if family not in {"rustc", "clippy"}:
        raise ValueError(f"unknown lint family {family}")
    selected = [row for name, row in rows.items()
                if name.startswith("clippy::") == (family == "clippy")]
    found = sum(row["found"] for row in selected)
    missed = sum(row["missed"] for row in selected)
    return dict(names=sum(row["found"] + row["missed"] > 0 for row in selected),
                expected=found + missed, matched=found, missed=missed,
                extras=sum(row["false"] for row in selected))


def describe(family, score):
    return (f"{family} reference names {score['names']}, expected occurrences {score['expected']}, "
            f"matched {score['matched']}, missed {score['missed']}, extras {score['extras']}")


def require_live_controls(expected, actual, registry):
    """Pin compiler sites and the Clippy warning overlapping unused_braces."""
    controls = Counter([
        Site("unexpected_cfgs", "main.rs", 7, 7),
        Site("unused_variables", "main.rs", 28, 25),
        Site("unfulfilled_lint_expectations", "main.rs", 14, 10),
        Site("unused_imports", "main.rs", 5, 5),
        Site("unsafe_code", "main.rs", 12, 1),
        Site("unreachable_patterns", "main.rs", 37, 9),
        Site("dropping_copy_types", "main.rs", 43, 5),
        Site("unfulfilled_lint_expectations", "main.rs", 47, 10),
        Site("dead_code", "main.rs", 10, 4),
        Site("dead_code", "main.rs", 12, 11),
        Site("dead_code", "main.rs", 59, 8),
        Site("while_true", "main.rs", 63, 5),
        Site("redundant_semicolons", "main.rs", 66, 15),
        Site("non_camel_case_types", "main.rs", 69, 12),
        Site("non_upper_case_globals", "main.rs", 70, 11),
        Site("non_snake_case", "main.rs", 72, 8),
        Site("non_shorthand_field_patterns", "main.rs", 73, 20),
        Site("unused_parens", "main.rs", 74, 8),
        Site("unused_braces", "main.rs", 75, 8),
        Site("clippy::blocks_in_conditions", "main.rs", 75, 8),
        Site("unused_labels", "main.rs", 76, 5),
        Site("unused_doc_comments", "main.rs", 77, 5),
        Site("path_statements", "main.rs", 79, 5),
        Site("dropping_references", "main.rs", 87, 5),
        Site("forgetting_copy_types", "main.rs", 88, 5),
        Site("forgetting_references", "main.rs", 89, 5),
        Site("unused_must_use", "main.rs", 90, 5),
        Site("unused_allocation", "main.rs", 94, 5),
        Site("unreachable_code", "main.rs", 99, 5),
        Site("unused_mut", "main.rs", 103, 9),
        Site("irrefutable_let_patterns", "main.rs", 104, 8),
        Site("unused_comparisons", "main.rs", 105, 13),
        Site("for_loops_over_fallibles", "main.rs", 106, 17),
        Site("double_negations", "main.rs", 109, 34),
        Site("async_fn_in_trait", "main.rs", 112, 5),
        Site("missing_abi", "main.rs", 115, 5),
        Site("deprecated_where_clause_location", "main.rs", 122, 19),
        Site("drop_bounds", "main.rs", 125, 19),
        Site("dyn_drop", "main.rs", 127, 24),
        Site("invalid_nan_comparisons", "main.rs", 130, 5),
        Site("special_module_name", "main.rs", 133, 1),
    ])
    names = {site.lint for site in controls}
    if missing := names - set(registry):
        raise ValueError(("missing live coverage", sorted(missing)))

    def selected(sites):
        return Counter(site for site in sites
                       if site.lint in names or not site.lint.startswith("clippy::"))

    reference = selected(expected)
    observed = selected(actual)
    if reference != controls:
        raise ValueError(("live control drift", controls - reference, reference - controls))
    if observed != controls:
        raise ValueError(("live regression", controls - observed, observed - controls))


def require_rustc_only(driver, rustc):
    """The direct compiler does not check the Clippy-specific expectation."""
    builtins = Counter(s for s in driver if not s.lint.startswith("clippy::"))
    standalone = Counter(rustc)
    driver_only = Counter([Site("unfulfilled_lint_expectations", "main.rs", 47, 10)])
    if standalone + driver_only != builtins:
        raise ValueError(("unexpected driver difference", builtins - standalone,
                          standalone - builtins))
