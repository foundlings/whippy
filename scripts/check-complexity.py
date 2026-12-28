"""Compare original complexity, size, and collection priority controls."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package


NAMES = {
    "clippy::too_many_lines",
    "clippy::type_complexity",
    "clippy::cognitive_complexity",
    "clippy::large_const_arrays",
    "clippy::vec_box",
}


def controls(edited):
    rows = []
    expected = Counter()

    def line(source, code=None, prefix="", level="warning"):
        rows.append(source)
        if code is not None:
            expected[Finding("clippy::" + code, "main.rs", len(rows), len(prefix) + 1, level)] += 1

    def function(name, lint, count, statement, setting=None, diagnostic=None):
        if setting is not None:
            line(f"#[{setting}(clippy::{lint})]")
        prefix = "fn " if lint == "cognitive_complexity" else ""
        line(f"fn {name}(mut value: u32) -> u32 {{", lint if diagnostic else None,
             prefix, diagnostic)
        line("    /* one comment")
        line("       across two lines */")
        line("")
        for _ in range(count):
            line(statement)
        line("    value")
        line("}")

    line("#![allow(dead_code, clippy::all)]")
    line("#![warn(clippy::too_many_lines, clippy::type_complexity, clippy::cognitive_complexity,")
    line("        clippy::large_const_arrays, clippy::vec_box)]")
    function("many_lines", "too_many_lines", 99 if edited else 100,
             "    value = value.wrapping_add(1); // code with a comment",
             diagnostic=None if edited else "warning")
    function("line_boundary", "too_many_lines", 99, "    value = value.wrapping_add(1);")
    function("allowed_lines", "too_many_lines", 100, "    value = value.wrapping_add(1);",
             setting="allow")
    function("denied_lines", "too_many_lines", 100, "    value = value.wrapping_add(1);",
             setting="deny", diagnostic="error")
    function("many_branches", "cognitive_complexity", 24 if edited else 25,
             "    if value == 1 { value = 2; }", diagnostic=None if edited else "warning")
    function("branch_boundary", "cognitive_complexity", 24,
             "    if value == 1 { value = 2; }")
    function("allowed_branches", "cognitive_complexity", 25,
             "    if value == 1 { value = 2; }", setting="allow")
    function("denied_branches", "cognitive_complexity", 25,
             "    if value == 1 { value = 2; }", setting="deny", diagnostic="error")
    complex_type = "Vec<Vec<Box<(u8, u16, u32, u64)>>>"
    small_type = "Vec<Box<u32>>"
    line("struct Shapes {")
    prefix = "    measured: "
    line(prefix + (small_type if edited else complex_type) + ",",
         "vec_box" if edited else "type_complexity", prefix)
    prefix = "    small: "
    line(prefix + small_type + ",", "vec_box", prefix)
    line("    #[allow(clippy::type_complexity)]")
    line("    allowed: " + complex_type + ",")
    line("    #[deny(clippy::type_complexity)]")
    prefix = "    denied: "
    line(prefix + complex_type + ",", "type_complexity", prefix, "error")
    line("}")
    line(f"type Alias = {complex_type};")
    length = "8_192" if edited else "8_193"
    line(f"pub const TABLE: [u16; {length}] = [0; {length}];",
         None if edited else "large_const_arrays")
    line("const BOUNDARY: [u16; 8_192] = [0; 8_192];")
    line("static STATIC: [u16; 8_193] = [0; 8_193];")
    line("#[allow(clippy::large_const_arrays)]")
    line("const ALLOWED: [u16; 8_193] = [0; 8_193];")
    line("#[deny(clippy::large_const_arrays)]")
    line("const DENIED: ([u16; 2 * 4_097],) = ([0; 2 * 4_097],);",
         "large_const_arrays", level="error")
    line("fn main() {}")
    return "\n".join(rows) + "\n", expected


Path("scratch").mkdir(exist_ok=True)
with TemporaryDirectory(dir="scratch") as folder:
    directory = Path(folder).resolve()
    root = package(directory)
    original, initial_expected = controls(False)
    changed, changed_expected = controls(True)
    initial_reference = driver(directory, original, NAMES)
    changed_reference = driver(directory, changed, NAMES)
    require("initial driver controls", initial_expected, locations(initial_reference))
    require("edited driver controls", changed_expected, locations(changed_reference))
    print(f"Pinned driver matched {initial_expected.total()} initial and {changed_expected.total()} edited sites")
    initial_report = check(root, original, NAMES, initial_reference)
    changed_report = check(root, changed, NAMES, changed_reference)
    edits(root, (original, initial_report), (changed, changed_report))
    print("Whippy matched both controls and complete served reports through edit and reversal")
