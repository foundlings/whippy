"""Check selector precedence against the pinned driver on original examples."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, package, require


def main():
    conversion = "clippy::useless_conversion"
    nursery = "clippy::needless_collect"
    names = {conversion, nursery}
    source = """fn check(n: u8, xs: &[u8]) {
    let _ = u8::from(n);
    let _ = xs.iter().collect::<Vec<_>>().len();
}
fn main() {}
"""
    with TemporaryDirectory(dir="scratch") as tmp:
        folder = Path(tmp).resolve()
        root = package(folder)
        for levels, expected in (
            ((), [(conversion, "warning")]),
            (("allow(clippy::default)",), []),
            (("deny(clippy::default)",), [(conversion, "error")]),
            (("allow(clippy::all)",), []),
            (("deny(clippy::all)",), [(conversion, "error")]),
            (("deny(clippy::default)", "allow(clippy::useless_conversion)"), []),
            (("allow(clippy::default)", "warn(clippy::nursery)"), [(nursery, "warning")]),
        ):
            text = "".join(f"#![{level}]\n" for level in levels) + source
            reference = driver(folder, text, names)
            require(str(levels), Counter(expected),
                    Counter((site.lint, site.level) for site, _ in reference.elements()))
            check(root, text, names, reference, clippy=True)


if __name__ == "__main__":
    main()
