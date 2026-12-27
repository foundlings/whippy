"""Compare direct string range indexing with Clippy primary sites."""
from collections import Counter
from pathlib import Path

from live import reference, scan

lint = "clippy::string_slice"
controls = Path("corpus/typed/string_slice.rs")
pinned = Path("corpus/clippy/ui/string_slice.rs")
default = Path("corpus/typed/string_slice_default.rs")

known = {
    controls: Counter((line, 14) for line in range(7, 13)),
    pinned: Counter((line, 6) for line in (7, 11, 15, 19)),
    default: Counter(),
}

for source in (controls, pinned, default):
    expected = Counter(site for site in reference(source) if site.lint == lint)
    if Counter((site.line, site.column) for site in expected.elements()) != known[source]:
        raise ValueError(f"unexpected Clippy controls for {source}: {expected}")
    _, _, sites = scan(source)
    actual = Counter(site for site in sites if site.lint == lint)
    print(source.name, (expected & actual).total(), "matched",
          (expected - actual).total(), "missed", (actual - expected).total(), "extra")
    if actual != expected:
        raise ValueError({"source": str(source), "missed": expected - actual,
                          "extra": actual - expected})
