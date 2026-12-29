"""Measure gaps between two existing reports without linting or compiling anything."""
from collections import Counter, defaultdict

from project_diagnostics import MODES, cargo_evidence, scan_evidence
from project_edits import edit_totals

SITE_COLUMNS = ("matched", "wrong_level", "missing", "unobserved", "unregistered", "extra",
                "unspecified_mode")
COLUMNS = SITE_COLUMNS + ("multiple_primary", "matched_primary_sequences",
                          "missing_primary_sequences", "extra_primary_sequences",
                          "suggested_edits", "matched_edits", "missing_edits", "extra_edits")


def require_primary_matches(result, expected):
    """Require every primary site, including its target, level and multiplicity."""
    counts = result["counts"]
    if (not result["cargo_success"] or result["whippy_outcome"] == "failed"
            or result["unlocated"] or result["whippy_issues"]
            or counts["matched"] != expected
            or any(counts[key] for key in ("wrong_level", "missing", "extra", "unobserved"))):
        raise ValueError(f"expected {expected} exact primary matches, observed {counts}")


def reconcile(reference, actual, registry, failed):
    left = reference.copy()
    right = actual.copy()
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
    for (site, _, mode, _), count in reference.items():
        if mode is None:
            rows[site.lint]["unspecified_mode"] += count
        if site.lint not in registry and site.lint != "E0063":
            rows[site.lint]["unregistered"] += count
    for (site, _, _, _), count in left.items():
        rows[site.lint]["unobserved" if failed else "missing"] += count
    for (site, _, _, _), count in right.items():
        rows[site.lint]["extra"] += count
    return rows


def summarize(rows, columns, reference_size, observed_size):
    lints = {lint: {key: row[key] for key in columns} for lint, row in sorted(rows.items())}
    counts = {key: sum(row[key] for row in lints.values()) for key in columns}
    common = counts["matched"] + counts["wrong_level"]
    if (reference_size != common + counts["missing"] + counts["unobserved"]
            or observed_size != common + counts["extra"]):
        raise ValueError("inconsistent comparison totals")
    return dict(counts=counts, lints=lints)


def compare_primary_sequences(rows, reference, actual):
    remaining = actual.primary_sequences.copy()
    for lint, count in reference.multi.items():
        rows[lint]["multiple_primary"] = count
        rows[lint]["missing_primary_sequences"] = count
    for known in (True, False):
        for ((site, target, mode, level), spans), count in reference.primary_sequences.items():
            if (mode is not None) != known:
                continue
            for observed_mode in ((mode,) if known else MODES):
                key = (site, target, observed_mode, level), spans
                matched = min(count, remaining[key])
                count -= matched
                remaining[key] -= matched
                rows[site.lint]["matched_primary_sequences"] += matched
                rows[site.lint]["missing_primary_sequences"] -= matched
    for ((site, _, _, _), _), count in remaining.items():
        rows[site.lint]["extra_primary_sequences"] += count


def occurrences(reference, actual, registry, failed):
    rows = reconcile(reference.sites, actual.sites, registry, failed)
    compare_primary_sequences(rows, reference, actual)
    for lint, counts in edit_totals(reference, actual, MODES).items():
        rows[lint].update(counts)
    return summarize(rows, COLUMNS, reference.sites.total(), actual.sites.total())


def distinct(reference, actual, registry, failed):
    """Keep the recorded mode in each key. Missing modes remain unresolved."""
    left = Counter(reference.sites.keys())
    right = Counter(actual.sites.keys())
    rows = reconcile(left, right, registry, failed)
    return dict(reference=len(left), observed=len(right),
                **summarize(rows, SITE_COLUMNS, len(left), len(right)))


def compare_project(lines, report, root):
    success, reference = cargo_evidence(lines, root)
    try:
        registry, gaps, actual = scan_evidence(report, root)
    except (KeyError, AttributeError, TypeError, ValueError) as error:
        raise ValueError("invalid Whippy diagnostic data") from error
    failed = report["outcome"] == "failed"
    return dict(cargo_success=success, whippy_outcome=report["outcome"],
                distinct=distinct(reference, actual, registry, failed), gaps=dict(sorted(gaps.items())),
                coverage=dict(sorted(Counter(registry.values()).items())),
                unlocated=dict(sorted(reference.unlocated.items())),
                whippy_issues=dict(sorted(actual.issues.items())),
                **occurrences(reference, actual, registry, failed))
