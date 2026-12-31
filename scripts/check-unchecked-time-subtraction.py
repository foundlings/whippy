"""Compare written time subtraction controls with pinned Clippy and Whippy."""
from collections import Counter
from pathlib import Path
import tempfile

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::unchecked_time_subtraction"
SOURCES = (
    Path("corpus/typed/unchecked_time_subtraction.rs").read_text(),
    Path("corpus/typed/unchecked_time_subtraction_unfixable.rs").read_text(),
)
EXPECTED_COUNTS = (11, 7)


def at_level(source, level):
    if level == "warn":
        return source
    if level == "deny":
        return source.replace(f"#![warn({LINT})]", f"#![deny({LINT})]", 1)
    raise ValueError(level)


def marked(source, level):
    expected = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        marker = line.partition("//")[2].strip()
        if not marker.startswith("hit:"):
            continue
        name = marker.removeprefix("hit:")
        count = 1
        if "*" in name:
            name, raw_count = name.rsplit("*", 1)
            count = int(raw_count)
        needle = "let _ = " if "let _ = " in line else "Duration::ZERO.sub("
        column = line.index(needle) + len(needle) + 1 if needle == "let _ = " else line.index(needle) + 1
        expected[Finding(LINT, "main.rs", number, column, level)] += count
    if not expected:
        raise ValueError("positive controls must not be empty")
    return expected


def require_markers(sources):
    controls = {line.partition("//")[2].strip()
                for source in sources for line in source.splitlines()}
    expected = {
        "clean:generated_operator", "clean:safe_secs", "clean:safe_new",
        "clean:safe_nanos", "clean:safe_float", "clean:safe_minutes",
        "clean:instant_pair", "clean:custom_sub", "clean:unrelated_sub_method",
        "clean:below_msrv", "clean:local_allow", "hit:underflow_millis",
    }
    if not expected <= controls:
        raise ValueError(("missing negative controls", expected - controls))


def replace_underflow(source):
    before = "Duration::from_millis(1) - Duration::from_millis(2)"
    after = "Duration::from_millis(2) - Duration::from_millis(1)"
    if source.count(before) != 1:
        raise ValueError("expected one millisecond underflow control")
    return source.replace(before, after, 1).replace("hit:underflow_millis", "clean:underflow_millis", 1)


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    require_markers(SOURCES)
    for index, source in enumerate(SOURCES):
        edited = replace_underflow(source) if index == 1 else source
        for profile in ("native", "clippy"):
            for level in ("warn", "deny"):
                original_text = at_level(source, level)
                edited_text = at_level(edited, level)
                severity = "warning" if level == "warn" else "error"
                original_marked = marked(original_text, severity)
                edited_marked = marked(edited_text, severity)
                if sum(original_marked.values()) != EXPECTED_COUNTS[index]:
                    raise ValueError(("marker count", index, level, sum(original_marked.values())))
                if sum(edited_marked.values()) != EXPECTED_COUNTS[index] - int(index == 1):
                    raise ValueError(("edited marker count", index, level, sum(edited_marked.values())))
                original_raw = driver(folder, original_text, {LINT})
                edited_raw = driver(folder, edited_text, {LINT})
                require("pinned markers", original_marked, locations(original_raw))
                require("pinned edited markers", edited_marked, locations(edited_raw))
                original = check(root, original_text, {LINT}, original_raw,
                                 messages=True, clippy=profile == "clippy")
                changed = check(root, edited_text, {LINT}, edited_raw,
                                messages=True, clippy=profile == "clippy")
                compare_served(BINARY, root, folder / f"cache-{index}-{profile}-{level}",
                               root / "main.rs", [(original_text, original),
                                                   (edited_text, changed),
                                                   (original_text, original)],
                               clippy=profile == "clippy")
    incomplete = """#![warn(clippy::unchecked_time_subtraction)]
fn main() { let _ = missing() - std::time::Duration::ZERO; }
"""
    for clippy in (False, True):
        report = check(root, incomplete, {LINT}, Counter(), clippy=clippy)
        if not any(gap["kind"] == "unanswered" for gap in report["configuration_gaps"]):
            raise ValueError(("missing unresolved operand gap", clippy))
    print("Unchecked time subtraction controls matched at warn and deny levels.", flush=True)
