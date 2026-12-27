"""An unchanged enum grows with a type it holds: --changed against Clippy.

Clippy sees the whole tree, so it also reports `kept.rs`, whose enum was
already lopsided at the base and holds nothing that changed. Whippy must not.
"""
import json
import os
from pathlib import Path
import subprocess
import tempfile

os.environ["CARGO_NET_OFFLINE"] = "true"
root = Path(tempfile.mkdtemp(prefix="changed-types.", dir="scratch")).resolve()


def write(path, text):
    target = root / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text)


def git(*arguments):
    environment = dict(os.environ, GIT_AUTHOR_NAME="control", GIT_COMMITTER_NAME="control",
                       GIT_AUTHOR_EMAIL="control@example.invalid",
                       GIT_COMMITTER_EMAIL="control@example.invalid")
    return subprocess.run(["git", *arguments], cwd=root, env=environment, check=True,
                          stdout=subprocess.PIPE, text=True).stdout.strip()


write("Cargo.toml", '[workspace]\nmembers = ["inner", "outer"]\nresolver = "2"\n')
for name, dependencies in [("inner", ""), ("outer", 'inner = { path = "../inner" }\n')]:
    write(f"{name}/Cargo.toml",
          f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\n'
          f'[dependencies]\n{dependencies}[lints.clippy]\nlarge_enum_variant = "warn"\n')
write("inner/src/lib.rs", "pub struct Payload(pub [u8; 8]);\n")
write("outer/src/lib.rs", "pub mod held;\npub mod kept;\npub mod touched;\npub mod configured;\n")
write("outer/src/held.rs", """use inner::Payload as Load;

pub enum Direct {
    Empty,
    Full(inner::Payload),
}

pub struct Wrapper { pub payload: inner::Payload }
pub fn wrap(payload: inner::Payload) -> Wrapper { Wrapper { payload } }

pub enum Through {
    Empty,
    Full(Wrapper),
}

pub enum Renamed {
    Empty,
    Full(Load),
}
""")
write("outer/src/kept.rs", "pub enum Already {\n    Empty,\n    Full([u8; 4000]),\n}\n")
write("outer/src/touched.rs", "")
write("outer/src/configured.rs", """pub fn call() {
    let _ = std::env::var("COLOR");
    std::thread::sleep(std::time::Duration::ZERO);
}
pub fn consume(_: std::sync::Mutex<u8>) {}
""")
write("clippy.toml", 'disallowed-methods = ["std::thread::sleep"]\n')
subprocess.run(["cargo", "generate-lockfile", "--offline", "-q"], cwd=root, check=True)
git("init", "-q")
git("add", "Cargo.toml", "Cargo.lock", "clippy.toml", "inner", "outer")
base = git("commit-tree", git("write-tree"), "-m", "base")
write("inner/src/lib.rs", "pub struct Payload(pub [u8; 512]);\n")
reference = subprocess.run(["cargo", "clippy", "--offline", "-q", "--workspace",
                            "--message-format=json", "--target-dir", "target"],
                           cwd=root, stdout=subprocess.PIPE, check=True)
reported = set()
for line in reference.stdout.splitlines():
    record = json.loads(line)
    message = record.get("message") or {}
    if (message.get("code") or {}).get("code") == "clippy::large_enum_variant":
        span = next(item for item in message["spans"] if item["is_primary"])
        reported.add((span["file_name"], span["line_start"]))
kept = {item for item in reported if item[0] == "outer/src/kept.rs"}
expected = reported - kept
if not kept or len(expected) != 3:
    raise ValueError(f"missing Clippy control: {sorted(reported)}")

def verify(label, expected):
    scan = subprocess.run([os.path.abspath(os.environ.get("WHIPPY", "target/release/whippy")), root,
                           "--changed", base, "--message-format=json"],
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          env=dict(os.environ, WHIPPY_TRACE="1", WHIPPY_CACHE_DIR=""), check=False)
    if label == "unchanged-consumer" and b"Question(MissingFields)" in scan.stderr:
        failures.append("a change in payload size cannot add a field to Wrapper")
    if label == "missing" and b"Question(MissingFields)" not in scan.stderr:
        failures.append("missing positive field-query control")
    (root / f"{label}.json").write_bytes(scan.stdout)
    report = json.loads(scan.stdout)
    actual = [(d["code"], d["path"], d["line"]) for d in report["diagnostics"]]
    print(label, actual, root, flush=True)
    if scan.returncode != 1 or sorted(actual) != sorted(expected):
        failures.append((label, expected, actual))


failures = []
enums = [("clippy::large_enum_variant", path, line) for path, line in expected]
verify("unchanged-consumer", enums)
write("outer/src/touched.rs", "pub fn touched() {}\n")

verify("changed-consumer", enums)
git("add", "inner", "outer")
base = git("commit-tree", git("write-tree"), "-m", "before restrictions")
write("clippy.toml", 'disallowed-methods = ["std::thread::sleep", "std::env::var"]\n'
      'disallowed-types = ["std::sync::Mutex"]\n')
verify("config-only", [("clippy::disallowed_methods", "outer/src/configured.rs", 2),
                       ("clippy::disallowed_types", "outer/src/configured.rs", 5)])
if failures:
    raise ValueError(failures)

pair = "pub struct Pair { pub x: u8 }\n"
write("inner/src/lib.rs", pair)
write("outer/src/lib.rs", """use inner::Pair;
pub fn make() -> Pair { Pair { x: 1 } }
pub fn update(base: Pair) -> Pair { Pair { x: 2, ..base } }
""")
git("add", "inner", "outer", "clippy.toml")
base = git("commit-tree", git("write-tree"), "-m", "before field")


def check_sites(label, expected, exit_code):
    reference = subprocess.run(["cargo", "clippy", "--offline", "--workspace",
                                "--message-format=json", "--target-dir", "target"],
                               cwd=root, stdout=subprocess.PIPE)
    sites = [(code, span["file_name"], span["line_start"], span["column_start"])
             for record in reference.stdout.splitlines()
             if (msg := json.loads(record).get("message"))
             and (code := (msg.get("code") or {}).get("code")) in {row[0] for row in expected}
             for span in msg["spans"] if span["is_primary"]]
    wanted = [(code, "outer/src/lib.rs", line, column) for code, line, column in expected]
    if reference.returncode != exit_code or sorted(sites) != sorted(wanted):
        raise ValueError((wanted, sites))
    verify(label, [site[:3] for site in wanted])
    diagnostics = json.loads((root / f"{label}.json").read_text())["diagnostics"]
    actual = [(d["code"], d["path"], d["line"], d["column"]) for d in diagnostics]
    if sorted(actual) != sorted(wanted):
        failures.append((label, wanted, actual))


write("inner/src/lib.rs", "pub struct Pair { pub x: u8, pub y: u8 }\n")
check_sites("missing", [("E0063", 2, 25)], 101)
write("inner/src/lib.rs", pair)
write("outer/src/lib.rs", (root / "outer/src/lib.rs").read_text() + """#[expect(clippy::needless_pass_by_value, reason = "ownership")]
pub async fn size(value: String) -> usize { value.len() }
#[expect(clippy::needless_pass_by_value)]
pub fn size_sync(value: String) -> usize { value.len() }
""")
check_sites("pending", [("clippy::needless_update", 3, 52),
                        ("unfulfilled_lint_expectations", 4, 10)], 0)
if failures:
    raise ValueError(failures)
