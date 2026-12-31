"""Pin recursive formatting positives and balanced-wrapper negatives in Clippy."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from rule_controls import Finding, check, edits, locations, package, require

LINT = "clippy::recursive_format_impl"
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::recursive_format_impl)]
use std::fmt::{self, Debug, Display, Formatter};
struct Text;
impl std::ops::Deref for Text {
    type Target = str;
    fn deref(&self) -> &str { "text" }
}
struct Recursive;
impl std::ops::Deref for Recursive {
    type Target = Self;
    fn deref(&self) -> &Self { self }
}
impl Display for Text {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", **&&*self)?;
        write!(f, "{}", &&**&&*self)?;
        write!(f, "{}", &**self)?;
        write!(f, "{:?}", &*self)?;
        Ok(())
    }
}
impl Debug for Text {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", **&&*self)?;
        write!(f, "{:?}", &&**&&*self)?;
        write!(f, "{:?}", &**self)?;
        write!(f, "{}", &*self)?;
        Ok(())
    }
}
impl Display for Recursive {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", &*self)
    }
}
impl Debug for Recursive {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", &*self)
    }
}
fn other_receiver(value: &Text, f: &mut Formatter<'_>) -> fmt::Result {
    write!(f, "{}", &*value)
}
fn main() {}
'''


def original_driver(folder: Path, source: str) -> Counter:
    path = folder / "main.rs"
    path.write_text(source)
    process = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", str(folder), str(path)],
        capture_output=True,
        timeout=180,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(folder)),
    )
    findings = Counter()
    for line in process.stderr.splitlines():
        message = json.loads(line)
        code = message.get("code")
        if code is None or code["code"] != LINT:
            if message.get("level") == "error" and not message.get("message", "").startswith("aborting due to "):
                raise ValueError(message)
            continue
        primary, = (span for span in message["spans"] if span["is_primary"])
        if Path(primary["file_name"]) != path:
            primary = primary.get("expansion", {}).get("span", primary)
        if Path(primary["file_name"]) != path:
            raise ValueError((code, primary))
        site = Finding(LINT, "main.rs", primary["line_start"], primary["column_start"], message["level"])
        findings[(site, message["message"])] += 1
    if process.returncode != int(any(site.level == "error" for site, _ in findings)):
        raise ValueError(("driver status", process.returncode, process.stderr.decode()))
    return findings


def line_at(source: str, needle: str, start: int = 0) -> Finding:
    offset = source.index(needle, start)
    return Finding(LINT, "main.rs", source.count("\n", 0, offset) + 1,
                   offset - source.rfind("\n", 0, offset), "warning")


def main() -> None:
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        observed = original_driver(folder, SOURCE)
        recursive_debug = SOURCE.index("impl Debug for Recursive")
        expected = Counter({line_at(SOURCE, 'write!(f, "{}", **&&*self)'),
                            line_at(SOURCE, 'write!(f, "{}", &&**&&*self)'),
                            line_at(SOURCE, 'write!(f, "{:?}", **&&*self)'),
                            line_at(SOURCE, 'write!(f, "{:?}", &&**&&*self)'),
                            line_at(SOURCE, 'write!(f, "{}", &*self)', SOURCE.index("impl Display for Recursive")),
                            line_at(SOURCE, 'write!(f, "{:?}", &*self)', recursive_debug)})
        require("balanced self wrappers and overloaded self deref", expected, locations(observed))
        quiet_source = SOURCE.replace(
            'write!(f, "{}", **&&*self)', 'write!(f, "{}", &**self)')
        quiet_source = quiet_source.replace(
            'write!(f, "{}", &&**&&*self)', 'write!(f, "{}", &**self)')
        quiet_source = quiet_source.replace(
            'write!(f, "{:?}", **&&*self)', 'write!(f, "{:?}", &**self)')
        quiet_source = quiet_source.replace(
            'write!(f, "{:?}", &&**&&*self)', 'write!(f, "{:?}", &**self)')
        quiet = original_driver(folder, quiet_source)
        recursive_debug = quiet_source.index("impl Debug for Recursive")
        require("overloaded deref to another type, mismatched trait, and other receiver",
                Counter({line_at(quiet_source, 'write!(f, "{}", &*self)', quiet_source.index("impl Display for Recursive")): 1,
                         line_at(quiet_source, 'write!(f, "{:?}", &*self)', recursive_debug): 1}),
                locations(quiet))
        root = package(folder)
        original = check(root, SOURCE, {LINT}, observed, messages=True)
        quiet_report = check(root, quiet_source, {LINT}, quiet, messages=True)
        edits(root, (SOURCE, original), (quiet_source, quiet_report))
        display_positive = Counter({
            line_at(SOURCE, 'write!(f, "{}", **&&*self)'): 1,
            line_at(SOURCE, 'write!(f, "{}", &&**&&*self)'): 1,
        })
        allowed_source = SOURCE.replace(
            "impl Display for Text {\n    fn fmt",
            "impl Display for Text {\n    #[allow(clippy::recursive_format_impl)] fn fmt",
        )
        allowed = original_driver(folder, allowed_source)
        require("local allow", locations(observed) - display_positive, locations(allowed))
        check(root, allowed_source, {LINT}, allowed, messages=True)
        check(root, allowed_source, {LINT}, allowed, messages=True, clippy=True)
        original_compat = check(root, SOURCE, {LINT}, observed, messages=True, clippy=True)
        quiet_compat = check(root, quiet_source, {LINT}, quiet, messages=True, clippy=True)
        edits(root, (SOURCE, original_compat), (quiet_source, quiet_compat), clippy=True)
        print("pinned Clippy confirms balanced recursive self controls and quiet negatives")


if __name__ == "__main__":
    main()
