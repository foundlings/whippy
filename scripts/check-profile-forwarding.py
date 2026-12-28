"""Check Clippy-only Deref warnings without proposing a behavior-changing edit."""
from collections import Counter
from pathlib import Path

from profile_controls import compare_profiles

source = Path("corpus/typed/profile_forwarding.rs")
lint = "clippy::redundant_closure"
native = Counter([(lint, 25, 11, "warning")])
added = Counter([(lint, 27, 11, "warning"), (lint, 30, 11, "error"),
                 (lint, 39, 24, "warning"), (lint, 48, 11, "warning")])
report = compare_profiles(source, (lint,), native, native + added)
for diagnostic in report["diagnostics"]:
    if diagnostic["code"] == lint and any(diagnostic.get(key) for key in
                                          ("fix", "fixes", "suggestions", "edits")):
        raise ValueError(("unexpected forwarding rewrite", diagnostic))

regions = Path("corpus/typed/forwarding_regions.rs")
elided = Counter([(lint, 12, 19, "warning")])
mixed = Counter([(lint, 13, 26, "warning"), (lint, 15, 25, "error")])
compare_profiles(regions, (lint,), elided, elided + mixed)
