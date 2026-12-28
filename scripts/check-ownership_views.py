"""Compare owned comparisons and optional-view rules with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

SHORT_NAMES = (
    "cmp_owned",
    "useless_asref",
    "needless_option_as_deref",
    "needless_option_take",
    "unnecessary_owned_empty_strings",
    "partialeq_to_none",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::cmp_owned, clippy::useless_asref, clippy::needless_option_as_deref,
    clippy::needless_option_take, clippy::unnecessary_owned_empty_strings,
    clippy::partialeq_to_none)]
fn expects_str(_: &str) {}
struct Borrowed;
#[derive(PartialEq)]
struct Owned;
impl ToOwned for Borrowed {
    type Owned = Owned;
    fn to_owned(&self) -> Owned { Owned }
}
impl std::borrow::Borrow<Borrowed> for Owned {
    fn borrow(&self) -> &Borrowed { static VALUE: Borrowed = Borrowed; &VALUE }
}
impl PartialEq<Owned> for Borrowed {
    fn eq(&self, _: &Owned) -> bool { true }
}
fn positives(value: &str, option: Option<&usize>) {
    let _ = value.to_owned() == "value";
    let borrowed = Borrowed;
    let owned = Owned;
    let _ = borrowed.to_owned() == owned;
    expects_str(value.as_ref());
    let _ = option.as_deref();
    let _ = Some(3).as_ref().take();
    expects_str(&String::new());
    let _ = option == None;
}
struct Custom;
impl Custom {
    fn as_ref(&self) -> &Self { self }
    fn take(self) -> Option<()> { None }
}
fn make_custom() -> Custom { Custom }
impl PartialEq<Option<()>> for Custom {
    fn eq(&self, _: &Option<()>) -> bool { true }
}
fn quiet(value: &str, custom: &Custom) {
    let _ = value == "value";
    let _ = custom.as_ref();
    let _ = make_custom().take();
    let _ = Custom == None;
    expects_str("");
}
fn main() {}
'''


def main():
    with TemporaryDirectory() as temporary:
        root = package(Path(temporary))
        oracle = driver(root.parent, SOURCE, NAMES)
        observed = {site.lint for site in locations(oracle)}
        require("each named lint has an original positive", NAMES, observed)
        default = check(root, SOURCE, NAMES, oracle)
        default_clippy = check(root, SOURCE, NAMES, oracle, clippy=True)

        suppressed_source = SOURCE.replace("#![warn(", "#![allow(", 1)
        suppressed_oracle = driver(root.parent, suppressed_source, NAMES)
        require("all original findings suppressed", Counter(), locations(suppressed_oracle))
        suppressed = check(root, suppressed_source, NAMES, suppressed_oracle)
        suppressed_clippy = check(root, suppressed_source, NAMES, suppressed_oracle, clippy=True)

        denied_source = SOURCE.replace("#![warn(", "#![deny(", 1)
        denied_oracle = driver(root.parent, denied_source, NAMES)
        if {site.lint for site in locations(denied_oracle)} != NAMES:
            raise ValueError(("deny retains each lint", locations(denied_oracle)))
        if any(site.level != "error" for site in locations(denied_oracle)):
            raise ValueError(("deny severity", locations(denied_oracle)))
        denied = check(root, denied_source, NAMES, denied_oracle)
        denied_clippy = check(root, denied_source, NAMES, denied_oracle, clippy=True)

        clean = r'''#![allow(dead_code)]
fn expects_str(_: &str) {}
struct Custom;
impl Custom { fn as_ref(&self) -> &Self { self } }
impl PartialEq<Option<()>> for Custom {
    fn eq(&self, _: &Option<()>) -> bool { true }
}
fn quiet(value: &str, custom: &Custom) {
    let _ = value == "value";
    let _ = custom.as_ref();
    let _ = Custom == None;
    expects_str("");
}
fn main() {}
'''
        clean_oracle = driver(root.parent, clean, NAMES)
        require("plausible clean negatives", Counter(), locations(clean_oracle))
        clean_report = check(root, clean, NAMES, clean_oracle)
        clean_clippy = check(root, clean, NAMES, clean_oracle, clippy=True)
        edits(root, (SOURCE, default), (clean, clean_report))
        edits(root, (SOURCE, default_clippy), (clean, clean_clippy), clippy=True)
        print("six original positives, clean negatives, suppression, escalation, and edit reversal compared")


if __name__ == "__main__":
    main()
