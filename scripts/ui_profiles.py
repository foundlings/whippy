"""Compare receipts for the same selected inputs under different lint levels."""
from collections import Counter
import json

from oracle import Site


def compatible_only():
    # These are the profile-specific controls in the pinned selected corpus.
    return Counter(
        Site("clippy::" + name, "ui/" + fixture + ".rs", line, column)
        for name, fixture, column, lines in (
            ("redundant_closure", "eta", 19, (443,)),
            ("redundant_closure", "eta", 16, (589, 606)),
            ("redundant_closure", "eta", 38, (658,)),
            ("default_numeric_fallback", "default_numeric_fallback_i32", 29, (95,)),
            ("cast_possible_truncation", "cast", 5, (566, 569)),
            ("cast_sign_loss", "cast", 5, (169, 185)),
        )
        for line in lines
    )


def require_context(first, second):
    for key in ("scope", "outcome", "coverage"):
        if first[key] != second[key]:
            raise ValueError(f"selected profile changed {key}")


def require_profiles(native, compatible, native_routes, compatible_routes):
    require_context(native, compatible)
    if native_routes != compatible_routes:
        raise ValueError("selected profile changed verification routes")

    def levels(report):
        return Counter((Site(d["code"], d["path"], d["line"], d["column"]), d["severity"])
                       for d in report["diagnostics"])

    expected = levels(native)
    expected.update((site, "warning") for site in compatible_only().elements())
    actual = levels(compatible)
    if actual != expected:
        raise ValueError(("unexpected profile sites or levels", expected - actual, actual - expected))


def require_denied(compatible, strict, status):
    require_context(compatible, strict)
    if status != 1 or not strict["diagnostics"] or any(
            d["severity"] != "error" for d in strict["diagnostics"]
            if d["code"].startswith("clippy::")):
        raise ValueError(("expected all Clippy sites at error level", status))
    expected = Counter(json.dumps(dict(row, severity="error"), sort_keys=True)
                       for row in compatible["diagnostics"])
    actual = Counter(json.dumps(row, sort_keys=True) for row in strict["diagnostics"])
    if expected != actual:
        raise ValueError("denied warnings changed diagnostic records")
