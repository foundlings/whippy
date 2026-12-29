"""Compare generic owned-argument sites with pinned Clippy in both profiles."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, package, require

LINT = "clippy::unnecessary_to_owned"
NAMES = {LINT}
SOURCE = Path("corpus/clippy/ui/unnecessary_to_owned.rs")
EXPECTED = Counter((line, column, "warning") for line, column in [
    (107, 25), (109, 26), (111, 24), (113, 23), (115, 25),
    (118, 30), (120, 31), (122, 29), (124, 28), (126, 30),
    (129, 29), (129, 43), (132, 29), (132, 47),
    (136, 26), (138, 27), (140, 25), (142, 24), (144, 24),
    (146, 26), (148, 26), (150, 26),
    (153, 31), (155, 32), (157, 30), (159, 29), (161, 29),
    (163, 31), (165, 31), (167, 31),
    (170, 30), (170, 44), (173, 30), (173, 44),
    (176, 30), (176, 44), (179, 30), (179, 48),
    (182, 30), (182, 52), (185, 30), (185, 48),
])
DIRECT_SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::unnecessary_to_owned)]
use std::ops::Deref;
fn as_ref<T: AsRef<str>>(_: T) {}
fn deref<T: Deref<Target = str>>(_: T) {}
fn opaque(_: impl AsRef<str>) {}
fn independent<A: AsRef<str>, B: Deref<Target = str>>(_: A, _: B) {}
fn shared<T: AsRef<str>>(_: T, _: T) {}
fn concrete(_: String) {}
struct Custom;
impl Custom { fn to_owned(&self) -> Self { Self } }
impl AsRef<str> for Custom { fn as_ref(&self) -> &str { "custom" } }
fn controls(value: &str, custom: &Custom) {
  as_ref(value.to_owned());
  deref(value.to_owned());
  opaque(value.to_owned());
  independent(value.to_owned(), value.to_owned());
  shared(value.to_owned(), String::new());
  concrete(value.to_owned());
  as_ref(custom.to_owned());
}
fn main() {}
'''
DIRECT_EXPECTED = Counter((line, column, "warning") for line, column in [
    (14, 10), (15, 9), (16, 10), (17, 15), (17, 31),
])


def selected(report):
    return Counter(
        (item["line"], item["column"], item["severity"])
        for item in report["diagnostics"]
        if item["code"] == LINT and 107 <= item["line"] <= 185
    )


def scan(root, text, *, clippy=False):
    return check(root, text, set(), Counter(), clippy=clippy)


def direct_findings(expected):
    return Counter(
        Finding(LINT, "main.rs", line, column, level)
        for (line, column, level), amount in expected.items()
        for _ in range(amount)
    )


def driver_locations(messages):
    return Counter(
        (site.line, site.column, site.level)
        for (site, _message), amount in messages.items()
        for _ in range(amount)
    )


def main():
    text = SOURCE.read_text()
    with TemporaryDirectory() as temporary:
        root = package(Path(temporary))
        original_driver = driver(root.parent, text, NAMES)
        pinned = Counter(
            (site.line, site.column, site.level)
            for (site, _message), amount in original_driver.items()
            if 107 <= site.line <= 185
            for _ in range(amount)
        )
        require("42 pinned primary sites, levels and multiplicities", EXPECTED, pinned)

        suppressed = text.replace(
            "#![warn(clippy::redundant_clone, clippy::unnecessary_to_owned)]",
            "#![warn(clippy::redundant_clone)]\n#![allow(clippy::unnecessary_to_owned)]",
            1,
        )
        suppressed_driver = driver(root.parent, suppressed, NAMES)
        require("pinned quiet suppression control", Counter(),
                Counter((site.line, site.column, site.level)
                        for (site, _message), amount in suppressed_driver.items()
                        if 107 <= site.line <= 185
                        for _ in range(amount)))

        original_direct = driver(root.parent, DIRECT_SOURCE, NAMES)
        require("direct generic driver controls", DIRECT_EXPECTED,
                driver_locations(original_direct))
        edited_direct = DIRECT_SOURCE.replace(
            "as_ref(value.to_owned());", "as_ref(value);", 1)
        if edited_direct == DIRECT_SOURCE:
            raise ValueError("missing direct source edit")
        edited_expected = DIRECT_EXPECTED - Counter([(14, 10, "warning")])
        edited_driver = driver(root.parent, edited_direct, NAMES)
        require("edited direct driver controls", edited_expected,
                driver_locations(edited_driver))

        for clippy in (False, True):
            original_report = scan(root, text, clippy=clippy)
            require("Whippy generic sites", EXPECTED, selected(original_report))
            suppressed_report = scan(root, suppressed, clippy=clippy)
            require("suppressed generic sites", Counter(), selected(suppressed_report))
            edits(
                root,
                (text, original_report),
                (suppressed, suppressed_report),
                clippy=clippy,
            )
            direct_report = check(
                root, DIRECT_SOURCE, NAMES, direct_findings(DIRECT_EXPECTED), clippy=clippy)
            edited_report = check(
                root, edited_direct, NAMES, direct_findings(edited_expected), clippy=clippy)
            edits(
                root,
                (DIRECT_SOURCE, direct_report),
                (edited_direct, edited_report),
                clippy=clippy,
            )
    print("42 pinned sites and independent direct controls matched both profiles and served reversal")


if __name__ == "__main__":
    main()
