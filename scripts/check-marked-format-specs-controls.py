"""Compare marked unused format specs with pinned Clippy and served edits."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::unused_format_specs"


def source(level):
    lines = [
        f"#![{level}({LINT})]",
        "#![allow(dead_code)]",
        "macro_rules! format_args_from_macro {",
        "    () => { format_args!(\"generated\") };",
        "}",
        "#[clippy::format_args]",
        "macro_rules! usr_println {",
        "    ($enabled:expr, $($pieces:tt)*) => {{",
        "        if $enabled { println!($($pieces)*) }",
        "    }};",
        "}",
        "fn main() {",
    ]
    lines.extend("    // stable source line" for _ in range(len(lines) + 1, 48))
    lines.extend([
        '    usr_println!(true, "{:3}", format_args!("ready"));',
        "    // negative: plain format_args has no unused spec",
        "    // negative: plain format_args has no unused spec",
        "    // negative: plain format_args has no unused spec",
        '    usr_println!(true, "{:.2}", format_args!("ready"));',
        "    // negative: named capture requires Arguments evidence",
        "    // negative: named capture requires Arguments evidence",
        "    // negative: named capture requires Arguments evidence",
        "    // negative: named capture requires Arguments evidence",
        "    // negative: named capture requires Arguments evidence",
        '    let args = format_args!("constant");',
        '    usr_println!(true, "{args:3}");',
        '    usr_println!(true, "{:3}", format_args_from_macro!());',
        '    usr_println!(true, "{}", format_args!("plain"));',
        '    usr_println!(true, "{:?}", format_args!("debug"));',
        '    usr_println!(true, "{:3}", "padded");',
        "}",
        "",
    ])
    return "\n".join(lines)


def verify(folder, root, text):
    pinned = driver(folder, text, {LINT})
    starts = Counter((site.line, site.column) for site in locations(pinned).elements())
    require("pinned marked wrapper starts", Counter({(48, 25): 1, (52, 25): 1, (59, 25): 1}), starts)
    normal = check(root, text, {LINT}, pinned)
    clippy = check(root, text, {LINT}, pinned, clippy=True)
    return normal, clippy


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for level in ("warn", "deny"):
            verify(folder, root, source(level))

        allowed = source("allow")
        pinned = driver(folder, allowed, {LINT})
        require("allow driver sites", Counter(), locations(pinned))
        check(root, allowed, {LINT}, pinned)
        check(root, allowed, {LINT}, pinned, clippy=True)

        original = source("warn")
        changed = original.replace('"{:.2}"', '"{}"')
        states = [(text, verify(folder, root, text)[0]) for text in (original, changed, original)]
        edits(root, *states)
        clippy_states = [(text, verify(folder, root, text)[1]) for text in (original, changed, original)]
        edits(root, *clippy_states, clippy=True)


if __name__ == "__main__":
    main()
