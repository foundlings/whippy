"""Measure gaps between two existing reports without linting or compiling anything."""
from collections import Counter, defaultdict

from project_diagnostics import MODES, cargo_evidence, scan_evidence

COLUMNS = ("matched", "wrong_level", "missing", "unobserved", "unregistered", "extra",
           "multiple_primary", "suggested_edits", "missing_edits", "unspecified_mode")


def require_primary_matches(result, expected):
    """Require every primary site, including its target, level and multiplicity."""
    counts = result["counts"]
    if (not result["cargo_success"] or result["whippy_outcome"] == "failed"
            or result["unlocated"] or result["whippy_issues"]
            or counts["matched"] != expected
            or any(counts[key] for key in ("wrong_level", "missing", "extra", "unobserved"))):
        raise ValueError(f"expected {expected} exact primary matches, observed {counts}")


def reconcile(reference, actual, registry, failed):
    left = reference.sites.copy()
    right = actual.sites.copy()
    rows = defaultdict(Counter)
    # Cargo compiler-message often omits profile.test. Document this separately
    # and consume each such occurrence at most once, after known modes.
    for same_level in (True, False):
        for known_mode in (True, False):
            for key, n in left.items():
                site, target, mode, level = key
                if not n or (mode is not None) != known_mode:
                    continue
                other = "warning" if level == "error" else "error"
                for candidate in ((mode,) if known_mode else MODES):
                    found = site, target, candidate, level if same_level else other
                    used = min(left[key], right[found])
                    right[found] -= used
                    left[key] -= used
                    rows[site.lint]["matched" if same_level else "wrong_level"] += used
    for (site, _, mode, _), count in reference.sites.items():
        if mode is None:
            rows[site.lint]["unspecified_mode"] += count
        if site.lint not in registry and site.lint != "E0063":
            rows[site.lint]["unregistered"] += count
    for (site, _, _, _), count in left.items():
        rows[site.lint]["unobserved" if failed else "missing"] += count
    for (site, _, _, _), count in right.items():
        rows[site.lint]["extra"] += count
    for lint, count in reference.multi.items():
        rows[lint]["multiple_primary"] += count
    for lint, count in reference.edits.items():
        rows[lint]["suggested_edits"] += count
        rows[lint]["missing_edits"] += count
    return {name: {key: counts[key] for key in COLUMNS} for name, counts in sorted(rows.items())}


def compare_project(lines, report, root):
    success, reference = cargo_evidence(lines, root)
    try:
        registry, gaps, actual = scan_evidence(report, root)
    except (KeyError, AttributeError, TypeError, ValueError) as error:
        raise ValueError("invalid Whippy diagnostic data") from error
    rows = reconcile(reference, actual, registry, report["outcome"] == "failed")
    counts = {key: sum(row[key] for row in rows.values()) for key in COLUMNS}
    common = counts["matched"] + counts["wrong_level"]
    if (reference.sites.total() != common + counts["missing"] + counts["unobserved"]
            or actual.sites.total() != common + counts["extra"]):
        raise ValueError("inconsistent comparison totals")
    return dict(cargo_success=success, whippy_outcome=report["outcome"],
                counts=counts, gaps=dict(sorted(gaps.items())),
                coverage=dict(sorted(Counter(registry.values()).items())),
                unlocated=dict(sorted(reference.unlocated.items())),
                whippy_issues=dict(sorted(actual.issues.items())), lints=rows)
