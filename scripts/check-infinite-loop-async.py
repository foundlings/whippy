"""Compare written async infinite loops with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::infinite_loop"
SOURCE = """#![warn(clippy::infinite_loop)]
#![allow(dead_code, unreachable_code, clippy::let_underscore_future)]

fn tick() {}

async fn busy() {
    loop { // warn
        std::future::pending::<()>().await;
    }
}

async fn await_written() {
    let _: () = (async {
        loop { // warn
            tick();
        }
    }).await;
    let _: () = async {
        loop { // warn
            continue;
        }
    }.await;
}

async fn explicitly_never() -> ! {
    loop {
        std::future::pending::<()>().await;
    }
}

fn other_bodies() {
    let _closure = async || -> ! {
        loop { tick(); }
    };
    let _stored = async {
        loop { tick(); }
    };
    std::thread::spawn(|| async {
        loop { tick(); }
    });
}

async fn early(flag: bool) {
    let _: () = async {
        loop {
            if flag { break; }
            tick();
        }
    }.await;
}

fn main() {}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    marked = Counter((number, len(line) - len(line.lstrip()) + 1)
                     for number, line in enumerate(source.splitlines(), 1)
                     if line.endswith("// warn"))
    actual = Counter()
    for site, count in locations(expected).items():
        actual[site.line, site.column] += count
    require("pinned infinite loop locations", marked, actual)
    return expected


def main():
    edited = SOURCE.replace(
        "loop { // warn\n        std::future::pending::<()>().await;",
        "loop {\n        if std::thread::panicking() { break; }\n        std::future::pending::<()>().await;",
        1,
    )
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        edited_expected = expected_at(reference, edited)
        initial = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        changed = check(root, edited, {LINT}, edited_expected, messages=True, clippy=True)
        edits(root, (SOURCE, initial), (edited, changed), clippy=True)
    print("Pinned async infinite loops and served reversal matched.")


if __name__ == "__main__":
    main()
