"""Compare configured standard macro exports and their defining paths."""
from collections import Counter
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

from edit_observations import compare_served
from live import reference_levels

source = Path("corpus/macro-reexports/main.rs")
lint = "clippy::disallowed_macros"
expected = Counter((site.line, site.column, level) for site, level in reference_levels(source)
                   if site.lint == lint)
pinned = Counter((line, 13, "error") for line in range(5, 12))
pinned.update((line, 13, "error") for line in (21, 30, 33))
if expected != pinned:
    raise ValueError(("Clippy controls changed", expected))
root = Path(tempfile.mkdtemp(dir="scratch", prefix="macro-exports."))
(root / "src").mkdir()
shutil.copyfile(source, root / "src/main.rs")
shutil.copyfile(source.with_name("clippy.toml"), root / "clippy.toml")
(root / "Cargo.toml").write_text(
    '[workspace]\n[package]\nname="exports"\nversion="0.1.0"\nedition="2024"\n')
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)
for flags in (["--evidence"], []):
    run = subprocess.run(["target/release/whippy", root, "--message-format=json", *flags],
                         stdout=subprocess.PIPE, check=False)
    report = json.loads(run.stdout)
    (root / ("evidence.json" if flags else "report.json")).write_bytes(run.stdout)
    actual = Counter((d["line"], d["column"], d["severity"])
                     for d in report["diagnostics"] if d["code"] == lint)
    print(root, flags, "macro exports", (expected & actual).total(), "matched", flush=True)
    if flags:
        paths = Counter(site["definition"]["macro"]["path"]
                        for fact in report["evidence"]["src/main.rs"]
                        for site in fact["answer"].get("expansion", {}).get("sites", [])
                        if site["written"] == "caller" and "macro" in site["definition"])
        text = source.read_bytes()
        shadow = [(text[:site["at"]["start"]].count(b"\n") + 1,
                   site["definition"]["macro"]["path"])
                  for fact in report["evidence"]["src/main.rs"]
                  for site in fact["answer"].get("expansion", {}).get("sites", [])
                  if site["written"] == "caller" and "macro" in site["definition"]
                  and site["at"]["start"] >= text.index(b"fn shadow")]
        if sorted(shadow) != [(30, "alloc::macros::vec"), (32, "exports::vec"),
                              (33, "alloc::macros::vec")]:
            raise ValueError(("incorrect lexical macro resolution", shadow))
        if paths["alloc::macros::vec"] != 6 or paths["core::macros::builtin::cfg"] != 3:
            raise ValueError(("lost original identities", paths))
    if actual != expected or run.returncode != 1:
        raise ValueError({"missed": expected - actual, "extra": actual - expected})

# Clippy applies the crate level to matches! in this control. Whippy respects
# local attributes on both written macro calls in native mode.
levels = Path("corpus/macro-levels/main.rs")
driver = Counter((s.line, s.column, level) for s, level in reference_levels(levels)
                 if s.lint == lint)
local = Counter((line, col, level) for col in (14, 30)
                for line, level in [(5, "warning"), (9, "error"), (17, "warning"), (19, "error")])
baseline = Counter((line, 14, "warning") for line in (5, 9, 13, 17, 19, 21))
baseline.update(site for site in local.elements() if site[1] == 30)
if driver != baseline:
    raise ValueError(("review upstream macro level behavior", driver))
shutil.copyfile(levels, root / "src/main.rs")
shutil.copyfile(levels.with_name("clippy.toml"), root / "clippy.toml")
run = subprocess.run(["target/release/whippy", root, "--message-format=json"],
                     stdout=subprocess.PIPE, check=False)
observed = Counter((d["line"], d["column"], d["severity"])
                   for d in json.loads(run.stdout)["diagnostics"] if d["code"] == lint)
if observed != local or run.returncode != 1:
    raise ValueError({"local levels missing": local - observed, "extra": observed - local})
print("local macro levels", observed.total(), "Clippy", driver.total(),
      "driver only", driver - observed, "Whippy only", observed - driver)


def check_compatible(flags, expected=baseline):
    run = subprocess.run(
        ["target/release/whippy", root, "--compat=clippy", "--message-format=json", *flags],
        stdout=subprocess.PIPE, check=False, timeout=180,
    )
    report = json.loads(run.stdout)
    actual = Counter((d["line"], d["column"], d["severity"])
                     for d in report["diagnostics"] if d["code"] == lint)
    status = int(any(level == "error" for _, _, level in expected))
    if actual != expected or run.returncode != status:
        raise ValueError({"flags": flags, "compatible missing": expected - actual,
                          "compatible extra": actual - expected, "exit": run.returncode})
    return report


# Add the disallowed paths without editing the Rust source. This exercises
# affected diagnostics on unchanged files as well as full-scan diagnostics.
config = root / "clippy.toml"
config.write_text("")

def git(*args):
    return subprocess.check_output(["git", "-c", "user.name=Whippy Control",
                                    "-c", "user.email=control@example.invalid", *args],
                                   cwd=root, text=True).strip()


git("init", "-q")
git("add", "Cargo.toml", "Cargo.lock", "clippy.toml", "src/main.rs")
base = git("commit-tree", git("write-tree"), "-m", "base")
git("update-ref", "HEAD", base)
shutil.copyfile(levels.with_name("clippy.toml"), config)
check_compatible(["--changed", base])
main = root / "src/main.rs"
original = main.read_text()
clean = check_compatible([])
edits = []
for name, pinned_sites in (
    ("crate_allow.rs", [(4, 35, "error")]),
    ("crate_deny.rs", [(8, 14, "error")]),
):
    path = levels.with_name(name)
    expected = Counter((site.line, site.column, level)
                       for site, level in reference_levels(path) if site.lint == lint)
    if expected != Counter(pinned_sites):
        raise ValueError(("Clippy crate-level controls changed", name, expected))
    main.write_text(path.read_text())
    edits.append((main.read_text(), check_compatible([], expected)))

compare_served("target/release/whippy", root, root / "served-cache", main,
               [(original, clean), *edits, (original, clean)], clippy=True)
print("compatible macro levels match Clippy in full, changed and served scans", flush=True)
