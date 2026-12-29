"""Compare written naming controls with rustc, clippy-driver and Whippy."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from rule_controls import check, driver, edits, locations, package, require
from nagz_differential import Finding

NAMES = ["non_snake_case", "non_camel_case_types", "non_upper_case_globals", "non_shorthand_field_patterns"]
SOURCE = r'''#![allow(dead_code)]
#![warn(non_snake_case, non_camel_case_types, non_upper_case_globals, non_shorthand_field_patterns)]
struct bad_type { BadField: i32 }
type bad_alias = bad_type;
trait bad_trait {}
enum BadEnum { bad_variant }
fn BadFunction(BadArg: i32) { let BadLocal = BadArg; let _ = BadLocal; }
const bad_const: i32 = 1;
static bad_static: i32 = 2;
struct Point { x: i32 }
fn fields(point: Point) { let Point { x: x } = point; let Point { x: other } = point; }
#[allow(non_snake_case)] fn allowed(BadName: i32) { let _ = BadName; }
#[deny(non_upper_case_globals)] const denied: i32 = 3;
fn main() {}
trait AssociatedNames { type bad_associated_type; const bad_associated_constant: i32 = 4; }
fn lifetime<'Bad>(value: &'Bad str) -> &'Bad str { value }
type Higher = for<'Higher> fn(&'Higher str);
fn conventional<'good_name>(value: &'good_name str) -> &'good_name str { value }
#[allow(non_snake_case)] fn allowed_lifetime<'Allowed>(_: &'Allowed str) {}
#[deny(non_snake_case)] fn denied_lifetime<'bad__name>(_: &'bad__name str) {}
'''


def expected(text):
    result = Counter()
    lines = text.splitlines()
    for line_number, line in enumerate(lines, 1):
        specs = {
            3: [("non_camel_case_types", "bad_type"), ("non_snake_case", "BadField")],
            4: [("non_camel_case_types", "bad_alias")],
            5: [("non_camel_case_types", "bad_trait")],
            6: [("non_camel_case_types", "bad_variant")],
            7: [("non_snake_case", "BadFunction"), ("non_snake_case", "BadArg"), ("non_snake_case", "BadLocal")],
            8: [("non_upper_case_globals", "bad_const")],
            9: [("non_upper_case_globals", "bad_static")],
            11: [("non_shorthand_field_patterns", "x: x")],
            13: [("non_upper_case_globals", "denied")],
            15: [("non_camel_case_types", "bad_associated_type"),
                 ("non_upper_case_globals", "bad_associated_constant")],
            16: [("non_snake_case", "'Bad")],
            17: [("non_snake_case", "'Higher")],
            20: [("non_snake_case", "'bad__name")],
        }.get(line_number, [])
        for lint, spelling in specs:
            level = "error" if line_number in (13, 20) else "warning"
            column = line.index(spelling) + 1
            result[Finding(lint, "main.rs", line_number, column, level)] += 1
    return result


def main():
    wanted = expected(SOURCE)
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        for executable in ("rustc", "clippy-driver"):
            source = directory / "main.rs"
            source.write_text(SOURCE)
            process = subprocess.run(
                [executable, "--edition=2024", "--emit=metadata", "--error-format=json",
                 "--out-dir", directory, source], capture_output=True, timeout=180,
                env=dict(os.environ, CLIPPY_CONF_DIR=str(directory)))
            observed = Counter()
            for line in process.stderr.splitlines():
                message = json.loads(line)
                code = message.get("code")
                if code and code["code"] in NAMES:
                    primary, = [span for span in message["spans"] if span["is_primary"]]
                    observed[Finding(code["code"], "main.rs", primary["line_start"],
                                     primary["column_start"], message["level"])] += 1
            require(executable, wanted, observed)
        wanted_messages = Counter({(site, ""): count for site, count in wanted.items()})
        require("original clippy-driver controls", wanted, locations(driver(directory, SOURCE, NAMES)))
        original = check(root, SOURCE, NAMES, wanted_messages)
        changed_text = SOURCE.replace("BadLocal", "bad_local").replace("x: x", "x")
        changed_text = changed_text.replace("'Bad", "'bad").replace("'Higher", "'higher")
        changed_text = changed_text.replace("'bad__name", "'bad_name")
        changed_expected = Counter({site: count for site, count in wanted.items()
                                    if not ((site.line == 7 and site.column == 35) or site.line in (11, 16, 17, 20))})
        for executable in ("rustc", "clippy-driver"):
            source = directory / "main.rs"
            source.write_text(changed_text)
            process = subprocess.run(
                [executable, "--edition=2024", "--emit=metadata", "--error-format=json",
                 "--out-dir", directory, source], capture_output=True, timeout=180,
                env=dict(os.environ, CLIPPY_CONF_DIR=str(directory)))
            observed = Counter()
            for line in process.stderr.splitlines():
                message = json.loads(line)
                code = message.get("code")
                if code and code["code"] in NAMES:
                    primary, = [span for span in message["spans"] if span["is_primary"]]
                    observed[Finding(code["code"], "main.rs", primary["line_start"],
                                     primary["column_start"], message["level"])] += 1
            require(f"edited {executable}", changed_expected, observed)
        changed_messages = Counter({(site, ""): count for site, count in changed_expected.items()})
        changed = check(root, changed_text, NAMES, changed_messages)
        edits(root, (SOURCE, original), (changed_text, changed))


if __name__ == "__main__":
    main()



# Bare patterns can resolve to unit variants and constants.
PATTERN_NAMES = r'''#![allow(dead_code)]
#![warn(non_snake_case)]
mod flags { pub const STOP: u8 = 4; }
enum Mode { Ready, Pending(u8) }
fn inspect(mode: Mode, choice: Option<u8>, number: u8) {
    use flags::STOP;
    use Mode::Ready;
    match mode { Ready => (), Mode::Pending(Payload) => { let _ = Payload; } }
    match choice { None => (), Some(SomeValue) => { let _ = SomeValue; } }
    match number { STOP => (), LastValue => { let _ = LastValue; } }
}
fn local(Ready: u8) { let STOP = Ready; let _ = STOP; }
fn main() {}
'''
with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    names = ["non_snake_case"]
    sample = PATTERN_NAMES
    expected = driver(folder, sample, names)
    require("positive lines for pattern_names", [8, 9, 10, 12, 12],
            sorted(site.line for site in locations(expected).elements()))
    rustc = subprocess.run(
        ["rustc", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", folder, folder / "main.rs"],
        capture_output=True, timeout=180, check=True)
    observed = Counter()
    for message in map(json.loads, rustc.stderr.splitlines()):
        if message["code"] and message["code"]["code"] in names:
            span, = [span for span in message["spans"] if span["is_primary"]]
            observed[Finding(names[0], "main.rs", span["line_start"],
                             span["column_start"], message["level"])] += 1
    require("rustc binding sites", locations(expected), observed)
    for profile in (False, True):
        check(root, sample, names, expected, clippy=profile)
    print("pattern_names matched in both profiles")
