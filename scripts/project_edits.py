"""Compare entire suggestion groups without exposing source paths or replacement text."""

from collections import Counter, defaultdict

APPLICABILITIES = {"MachineApplicable", "MaybeIncorrect", "HasPlaceholders", "Unspecified"}


def edit(path, start, end, replacement, applicability):
    if (not isinstance(replacement, str)
            or any(type(value) is not int or value < 1 for value in (*start, *end))
            or start > end or applicability not in APPLICABILITIES | {None}):
        raise ValueError("invalid suggested edit")
    return path, start, end, replacement, applicability


def cargo_groups(message, path):
    edits = []
    for span in message["spans"]:
        if (replacement := span.get("suggested_replacement")) is not None:
            edits.append(edit(path(span["file_name"]), (span["line_start"], span["column_start"]),
                              (span["line_end"], span["column_end"]), replacement,
                              span.get("suggestion_applicability")))
    if edits and all(part[0] is not None for part in edits):
        yield tuple(sorted(edits, key=repr))
    for child in message.get("children", []):
        yield from cargo_groups(child, path)


def scan_groups(row, path):
    groups = row.get("suggestions", [])
    if not isinstance(groups, list) or row.get("suggested_replacement") is not None:
        raise ValueError("invalid Whippy suggestions")
    for group in groups:
        applicability = group["applicability"]
        parts = group["edits"]
        if applicability not in APPLICABILITIES or not isinstance(parts, list) or not parts:
            raise ValueError("invalid Whippy suggestion group")
        edits = tuple(edit(path(part["path"]), (part["line"], part["column"]),
                           (part["end_line"], part["end_column"]), part["replacement"],
                           applicability) for part in parts)
        if any(part[0] is None for part in edits):
            raise ValueError("unusable Whippy edit path")
        yield tuple(sorted(edits, key=repr))


def edit_totals(reference, observed, modes):
    """Allocate unknown reference modes after all explicit-mode matches."""
    available = observed.groups.copy()
    totals = defaultdict(Counter)
    for lint, count in reference.edits.items():
        totals[lint]["suggested_edits"] = count
        totals[lint]["missing_edits"] = count
    for known in (True, False):
        for ((site, target, mode, level), group), count in reference.groups.items():
            if (mode is not None) != known:
                continue
            for observed_mode in ((mode,) if known else modes):
                key = (site, target, observed_mode, level), group
                used = min(count, available[key])
                count -= used
                available[key] -= used
                totals[site.lint]["matched_edits"] += used * len(group)
                totals[site.lint]["missing_edits"] -= used * len(group)
    for ((site, _, _, _), group), count in available.items():
        totals[site.lint]["extra_edits"] += count * len(group)
    return totals
