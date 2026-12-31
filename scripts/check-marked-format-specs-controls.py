"""Verify standard Arguments through an original marked wrapper."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

lint = "clippy::unused_format_specs"
source = """#![warn(clippy::unused_format_specs)]
#[clippy::format_args]
macro_rules! write_when {
    ($enabled:expr, $($pieces:tt)*) => {{
        if $enabled { println!($($pieces)*) }
    }};
}
fn main() {
    write_when!(true, "{:3}", format_args!("ready"));
    write_when!(true, "{:.2}", format_args!("ready"));
    let args = format_args!("constant");
    write_when!(true, "{args:3}");
    write_when!(true, "{}", format_args!("plain"));
    write_when!(true, "{:?}", format_args!("debug"));
    write_when!(true, "{:3}", "padded");
    struct Arguments;
    impl std::fmt::Display for Arguments {
        fn fmt(&self, writer: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            writer.write_str("custom")
        }
    }
    let custom = Arguments;
    write_when!(true, "{custom:3}");
    macro_rules! computed_args { () => { format_args!("generated") }; }
    write_when!(true, "{:3}", computed_args!());
}
"""

def pinned_written(folder, text, intended):
    pinned = driver(folder, text, {lint})
    generated_line = next(
        number for number, line in enumerate(text.splitlines(), 1)
        if "computed_args!());" in line
    )
    starts = Counter((site.line, site.column) for site in locations(pinned).elements())
    require("pinned wrapper sites", intended + Counter({(generated_line, 24): 1}), starts)
    return Counter({entry: count for entry, count in pinned.items()
                    if entry[0].line != generated_line})


def main():
    starts = Counter({(9, 24): 1, (10, 24): 1, (12, 24): 1})
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for level in ("warn", "deny"):
            text = source.replace("#![warn(", f"#![{level}(")
            expected = pinned_written(folder, text, starts)
            for clippy in (False, True):
                check(root, text, {lint}, expected, clippy=clippy)

        allowed = source.replace("#![warn(", "#![allow(")
        require("allow driver sites", Counter(), driver(folder, allowed, {lint}))
        changed = source.replace('"{:.2}"', '"{}"')
        expected = pinned_written(folder, source, starts)
        changed_expected = pinned_written(folder, changed, starts - Counter({(10, 24): 1}))
        for clippy in (False, True):
            check(root, allowed, {lint}, Counter(), clippy=clippy)
            original_report = check(root, source, {lint}, expected, clippy=clippy)
            changed_report = check(root, changed, {lint}, changed_expected, clippy=clippy)
            edits(root, (source, original_report), (changed, changed_report), clippy=clippy)


if __name__ == "__main__":
    main()
