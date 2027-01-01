"""Compare written integer division and remainder with the pinned Clippy fixture."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import (
    check, driver, edits, locations, package, primary_ranges, require,
)

LINT = "clippy::integer_division_remainder_used"
NAMES = {LINT}
FIXTURE = Path(
    "../whippy/scratch/clippy-f000020be5b8b2c7531889d6ddf3d0807440dff1/ui/"
    "integer_division_remainder_used.rs"
)
SOURCE = FIXTURE.read_text()
SOURCE = SOURCE.split(
    "    // should not trigger if from expansion in external macro", maxsplit=1
)[0] + "    let issue17048 = mac!(a, b);\n}\n"


def written_sites(report):
    return Counter({(site, message): count for (site, message), count in report.items()
                    if site.line != 60})


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        pinned = driver(directory, SOURCE, NAMES)
        expanded = Counter({(site, message): count
                            for (site, message), count in pinned.items() if site.line == 60})
        require("expanded local macro control at line 60", 1, locations(expanded).total())
        baseline = written_sites(pinned)
        starts = Counter((site.line, site.column) for site in locations(baseline))
        wanted = Counter({(10, 14): 1, (18, 14): 1, (27, 13): 1,
                          (29, 13): 1, (31, 13): 1, (33, 13): 1,
                          (35, 13): 1, (37, 13): 1, (39, 13): 1,
                          (44, 5): 1, (46, 5): 1})
        require("pinned original written operator sites", wanted, starts)
        require("written operator sites excluding macro expansion", 11, starts.total())
        edited = SOURCE.replace("let c = a / b;", "let c = a + b;", 1)
        references = [written_sites(driver(directory, state, NAMES))
                      for state in (SOURCE, edited)]
        reports = []
        for state, reference in zip((SOURCE, edited), references, strict=True):
            report = check(root, state, NAMES, reference, messages=True)
            require("complete primary ranges", primary_ranges(reference, NAMES),
                    primary_ranges(report, NAMES))
            reports.append(report)
        edits(root, (SOURCE, reports[0]), (edited, reports[1]))


if __name__ == "__main__":
    main()
