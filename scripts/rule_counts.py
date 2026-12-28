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


def require_compiler_controls(expected, actual, registry):
    """Pin the compiler portion of corpus/control/main.rs, including repeated sites."""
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
    ])
    names = {site.lint for site in controls}
    if missing := names - set(registry):
        raise ValueError(("missing compiler coverage", sorted(missing)))
    reference = Counter(site for site in expected if not site.lint.startswith("clippy::"))
    observed = Counter(site for site in actual if not site.lint.startswith("clippy::"))
    if reference != controls:
        raise ValueError(("rustc control drift", controls - reference, reference - controls))
    if observed != controls:
        raise ValueError(("rustc regression", controls - observed, observed - controls))


def require_rustc_only(driver, rustc):
    """The direct compiler does not check the Clippy-specific expectation."""
    builtins = Counter(s for s in driver if not s.lint.startswith("clippy::"))
    standalone = Counter(rustc)
    driver_only = Counter([Site("unfulfilled_lint_expectations", "main.rs", 47, 10)])
    if standalone + driver_only != builtins:
        raise ValueError(("unexpected driver difference", builtins - standalone,
                          standalone - builtins))
