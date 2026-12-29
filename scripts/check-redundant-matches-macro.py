"""Compare direct standard matches! coverage with pinned Clippy in one module batch."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::redundant_pattern_matching"
FILES = {
    "bool.rs": (
        "redundant_pattern_matching_if_let_true.rs",
        {(38, 5), (40, 5)},
    ),
    "ipaddr.rs": ("redundant_pattern_matching_ipaddr.rs", {(19, 8), (23, 8)}),
    "poll.rs": ("redundant_pattern_matching_poll.rs", {(22, 8), (26, 8)}),
    "option.rs": (
        "redundant_pattern_matching_option.rs",
        {
            (6, 5), (11, 13), (27, 14), (29, 14), (31, 13), (33, 13), (35, 13),
            (37, 13), (39, 8), (41, 13), (43, 13), (45, 25), (204, 13), (207, 13),
            (218, 17),
        },
    ),
    "result.rs": (
        "redundant_pattern_matching_result.rs",
        {(196, 13), (199, 13), (229, 13)},
    ),
}
QUIET = {
    "option.rs": {(211, 13)},
    "result.rs": {(203, 13), (206, 13)},
}
SHADOWED = """#![allow(dead_code, unused_variables)]
#![warn(clippy::redundant_pattern_matching)]
enum Custom { Some(i32) }
fn shadowed(value: Option<i32>) {
    macro_rules! matches { ($value:expr, $pattern:pat) => { false }; }
    let _ = matches!(value, Some(_));
}
fn custom(value: Custom) { let _ = matches!(value, Custom::Some(_)); }
fn main() {}
"""
ORIGINAL_POSITIVES = """#![allow(dead_code)]
#![warn(clippy::redundant_pattern_matching)]
use std::net::IpAddr::{self, V4};
use std::task::Poll::{self, Ready};
fn boolean(value: bool) {
    matches!(value, true);
}
fn option(value: Option<i32>) {
    matches!(value, Some(_));
}
fn result(value: Result<i32, i32>) {
    matches!(value, Err(_));
}
fn poll(value: Poll<i32>) {
    matches!(value, Ready(_));
}
fn ip(value: IpAddr) {
    matches!(value, V4(_));
}
fn guarded(value: Option<i32>, guard: bool) {
    matches!(value, None if guard);
}
fn raw(pointer: *const Option<i32>) {
    unsafe {
        matches!(*pointer, None);
    }
}
fn main() {}
"""
ORIGINAL_POSITIVE_SITES = Counter(
    Finding(LINT, "main.rs", line, column, "warning")
    for line, column in ((6, 5), (9, 5), (12, 5), (15, 5), (18, 5), (21, 5), (25, 9))
)
BATCH = """#![allow(dead_code)]
#[path = "bool.rs"] mod bool_cases;
#[path = "ipaddr.rs"] mod ipaddr_cases;
#[path = "poll.rs"] mod poll_cases;
#[path = "option.rs"] mod option_cases;
#[path = "result.rs"] mod result_cases;
fn main() {}
"""


def target_sites() -> Counter:
    return Counter(
        Finding(LINT, module, line, column, "warning")
        for module, (_, coordinates) in FILES.items()
        for line, column in coordinates
    )


def write_modules(directory: Path, changed_option: str | None = None) -> None:
    for module, (fixture, _) in FILES.items():
        text = Path("corpus/clippy/ui") / fixture
        text = text.read_text()
        if module == "option.rs" and changed_option is not None:
            text = changed_option
        (directory / module).write_text(text)


def filtered_sites(found: Counter, coordinates: Counter) -> Counter:
    return Counter({site: count for site, count in found.items()
                    if coordinates[site] > 0})


def assert_invocation_ends(directory: Path, expected_sites: Counter) -> None:
    source = directory / "main.rs"
    result = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", directory, source],
        timeout=180,
        capture_output=True,
        text=True,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(directory)),
    )
    observed = Counter()
    for line in result.stderr.splitlines():
        message = json.loads(line)
        if not message.get("code") or message["code"]["code"] != LINT:
            continue
        primary, = [span for span in message["spans"] if span["is_primary"]]
        path = Path(primary["file_name"]).name
        site = (path, primary["line_start"], primary["column_start"])
        if expected_sites[site] == 0:
            continue
        text = (directory / path).read_text().splitlines()[site[1] - 1]
        opening = text.find("(", site[2] - 1)
        if opening < 0:
            raise ValueError(("missing macro opening", site, text))
        depth = 0
        closing = None
        for index in range(opening, len(text)):
            if text[index] == "(":
                depth += 1
            elif text[index] == ")":
                depth -= 1
                if depth == 0:
                    closing = index
                    break
        expected_end = None if closing is None else closing + 2
        if primary["line_end"] != site[1] or primary["column_end"] != expected_end:
            raise ValueError(("Clippy primary must span the complete invocation", site,
                              primary["line_end"], primary["column_end"], expected_end))
        observed[site] += 1
    expected = Counter(expected_sites)
    if observed != expected:
        raise ValueError(("pinned invocation span multiplicity", expected - observed,
                          observed - expected))


def main() -> None:
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        write_modules(folder)
        original_driver = driver(folder, BATCH, [LINT], modules=tuple(FILES))
        expected = target_sites()
        actual = locations(original_driver)
        require("24 pinned direct matches! positives", expected, filtered_sites(actual, expected))
        span_sites = Counter(
            (site.path, site.line, site.column)
            for site, count in expected.items()
            for _ in range(count)
        )
        assert_invocation_ends(folder, span_sites)
        for module, quiet_sites in QUIET.items():
            if any(
                actual[Finding(LINT, module, line, column, level)]
                for line, column in quiet_sites
                for level in ("warning", "error")
            ):
                raise ValueError(("pinned quiet controls", module, quiet_sites))

        option_text = Path("corpus/clippy/ui/redundant_pattern_matching_option.rs").read_text()
        changed_option = option_text.replace("matches!(x, Some(_));", "matches!(x, Some(16));", 1)
        changed_option = changed_option.replace(
            "matches!(maybe_some, None if !boolean)",
            "match maybe_some { None if let Some(value) = Some(1) && value > 0 => true, _ => false }",
            1,
        )
        if changed_option == option_text:
            raise ValueError("missing wildcard and nested-let guard edits")
        write_modules(folder, changed_option)
        changed_driver = driver(folder, BATCH, [LINT], modules=tuple(FILES))
        changed_expected = expected.copy()
        for line, column in ((6, 5), (204, 13)):
            site = Finding(LINT, "option.rs", line, column, "warning")
            changed_expected[site] -= 1
            if changed_expected[site] == 0:
                del changed_expected[site]
        changed_actual = locations(changed_driver)
        for line, column in ((6, 5), (204, 13)):
            removed = Finding(LINT, "option.rs", line, column, "warning")
            if changed_actual[removed]:
                raise ValueError(("edited pinned site stayed active", removed))
        require(
            "two pinned sites removed by edits",
            changed_expected,
            filtered_sites(changed_actual, changed_expected),
        )
        original_control_driver = driver(folder, ORIGINAL_POSITIVES, [LINT])
        require("seven independent original driver positives", ORIGINAL_POSITIVE_SITES,
                locations(original_control_driver))
        assert_invocation_ends(folder, Counter(
            ("main.rs", site.line, site.column)
            for site, count in ORIGINAL_POSITIVE_SITES.items()
            for _ in range(count)
        ))
        for clippy in (False, True):
            check(root, ORIGINAL_POSITIVES, [LINT], original_control_driver, clippy=clippy)
            write_modules(root)
            baseline = check(root, BATCH, [LINT], original_driver, clippy=clippy)
            write_modules(root, changed_option)
            edited = check(root, BATCH, [LINT], changed_driver, clippy=clippy)
            compare_served(
                BINARY,
                root,
                folder / ("clippy-cache" if clippy else "native-cache"),
                root / "option.rs",
                [
                    (Path("corpus/clippy/ui/redundant_pattern_matching_option.rs").read_text(), baseline),
                    (changed_option, edited),
                    (Path("corpus/clippy/ui/redundant_pattern_matching_option.rs").read_text(), baseline),
                ],
                clippy=clippy,
            )
        shadowed_driver = driver(folder, SHADOWED, [LINT])
        require("shadowed macros and custom variants stay quiet", Counter(), locations(shadowed_driver))
        check(root, SHADOWED, [LINT], shadowed_driver)
    print("24 pinned matches! positives, quiet controls, both profiles and served reversal matched")


if __name__ == "__main__":
    main()
