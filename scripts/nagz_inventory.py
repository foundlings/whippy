"""Observe only the pinned release binary and documentation on original inputs."""
import argparse
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import tempfile

from clippy_catalog import VERSION, driver, table

RELEASE = "https://github.com/tinkworks/nagz/releases/tag/v0.1.0"
README = "https://raw.githubusercontent.com/tinkworks/nagz/v0.1.0/README.md"
ARCHIVE = "e74b77fe365b7050b2198f12481b5b202250891ddcc0dffd4a8c0616be20580f"
BINARY = "fbe7f72a87793377e0dd3f48264a9ab3983abd2e70d56935052534fc381f3370"
DOCUMENT = "08bf0f6ceb61bda02872c046ad6dc9ee2a70ae8a4828e41cd2cdc088559b4b7c"
LEVELS = {"-A": "allow", "-W": "warn", "-D": "deny", "-F": "forbid",
          "--force-warn": "force warn"}
OPTIONAL = {"--doc-links", "--document-private-items", "--package"}
FLAGS = set(LEVELS) | OPTIONAL | {"--base", "--cache", "--threads", "-V", "--version"}
CONTROL = "clippy::unwrap_used"


def documented(text):
    options = set()
    for line in text.splitlines():
        if line.startswith(("nagz [root]", "nagz --")):
            # Usage comments include short forms and a separate cargo doc example.
            usage = re.sub(r"`cargo doc [^`]+`", "", line)
            options.update(re.findall(r"(?<![\w-])(?:--[\w-]+|-[a-zA-Z])\b", usage))
    if extra := options - FLAGS:
        raise ValueError(f"unclassified option {sorted(extra)}")
    section = text.split("### Last fixtures run")
    if len(section) != 2 or "| **all**" not in section[1]:
        raise ValueError("missing lint table")
    names = set()
    for line in section[1].split("| **all**")[0].splitlines():
        if not line.startswith("|") or line.startswith(("| lint |", "|---", "| ---")):
            continue
        row = re.match(r"^\| `((?:clippy::)?[a-z0-9_]+)` \|", line)
        if not row:
            raise ValueError("malformed lint row")
        if row[1] in names:
            raise ValueError(f"duplicate lint {row[1]}")
        names.add(row[1])
    if CONTROL not in names or "--force-warn" not in options:
        raise ValueError("missing positive lint or option")
    return names, options


def recognition(name, code, output):
    if code == 0 and "files=1 " in output:
        return True
    if code == 2 and output.strip() == f"nagz: -W {name}: not a lint nagz ports, nor a group":
        return False
    raise ValueError(f"unexpected recognition result for {name} ({code}) {output[:180]}")


def candidates():
    if subprocess.check_output(["clippy-driver", "-V"], text=True).strip() != VERSION:
        raise ValueError("unexpected Clippy probe vocabulary")
    text = subprocess.check_output(["clippy-driver", "-W", "help"], text=True)
    levels, membership = driver(text)
    rustc = table(text, "Lint checks provided by rustc:", "Lint groups provided by rustc:",
                  ["name", "default", "meaning"])
    names = {key.replace("-", "_") for key in levels}
    names.update(row.split()[0].replace("-", "_") for row in rustc)
    # rustc lists warnings in both tables. It changes severity across lints.
    selectors = set.union(*membership.values()) | {"clippy::all", "warnings"}
    return names - selectors, selectors


def observe(binary, root, documented_names):
    def run(*args):
        result = subprocess.run([binary, *args], cwd=root, stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT, text=True, timeout=15)
        return result.returncode, result.stdout

    def expect(code, fragment, *args):
        actual, output = run(*args)
        if actual != code or fragment not in output:
            raise ValueError((args, actual, output[:180]))
        return output

    for flag in ("-V", "--version"):
        expect(0, "nagz 0.1.0", flag)
    for flag in ("-h", "--help"):
        expect(2, f"unknown argument {flag}", flag)
    expect(2, "not a lint", "-W", "help")
    expect(2, "not a lint", "-W", "clippy::whippy_negative_control")
    for option in sorted(OPTIONAL):
        args = [] if option == "--doc-links" else [option]
        if option == "--package":
            args.append("probe")
        expect(2, "features types", "--doc-links", *args)
    expect(0, "changed=0 ", "--base", "HEAD")
    expect(0, "findings=0", "--threads", "1")
    expect(0, "threads=1 ", "--threads", "1")
    expect(1, "error:", "-W", CONTROL, "-D", "warnings")
    expect(0, "cache_hits=0", "--cache", "probe.cache")
    expect(0, "cache_hits=1", "--cache", "probe.cache")
    for flag in LEVELS:
        error = flag in {"-D", "-F"}
        output = expect(int(error), "findings=0" if flag == "-A" else "findings=1", flag, CONTROL)
        if flag != "-A":
            severity = "error:" if error else "warning:"
            if not all(part in output for part in (CONTROL, "src/lib.rs:1:40", severity)):
                raise ValueError(f"wrong control diagnostic for {flag}")
    names, groups = candidates()
    if documented_names & groups:
        raise ValueError("selector in concrete lint table")
    names.update(documented_names)
    accepted = {n for n in sorted(names | groups) if recognition(n, *run("-W", n))}
    if CONTROL not in accepted:
        raise ValueError("positive control was rejected")
    return names, groups, accepted


def render(names, groups, accepted, documented_names, options, advertised):
    recognized = names & accepted
    extra = ", ".join(f"`{name}`" for name in sorted(recognized - documented_names))
    lines = [
        "# nagz release inventory", "",
        f"[Release 0.1.0]({RELEASE}) for aarch64-apple-darwin and its [README]({README}). "
        "Reproduce with the [inventory instructions](measurements.md#nagz-inventory).", "",
        f"- Archive SHA-256 `{ARCHIVE}`",
        f"- Executable SHA-256 `{BINARY}`",
        f"- README SHA-256 `{DOCUMENT}`", "",
        f"The README claims {advertised} lints. Its main scoreboard names {len(documented_names)}. "
        f"The executable accepted {len(recognized)} of {len(names)} candidate lint names under `-W`. "
        "Candidates combine scoreboard names with Clippy and rustc checks from "
        f"`{VERSION}`. Unlisted names outside this vocabulary remain unknown.", "",
        f"The main scoreboard omits {extra or 'no accepted names'}. "
        "The README discusses `macro_use_imports` separately in its batch 12 notes. "
        "There is no positive finding for that lint in this inventory.", "",
        "Recognition alone does not prove behavior, default level, group membership or parity. "
        "The release rejects `--help`, `-h` and `-W help` with exit 2. It exposes no catalog there.", "",
        "## Options and levels", "",
        "The README usage examples supply the option names. The observations below use an original "
        "one-file Rust package. Only the unwrap control was checked across levels. "
        "It produced no default finding, a warning at warn and an error at deny or forbid.", "",
        "| Option | Observation |", "| --- | --- |",
    ]
    observations = {"--cache": "One warm hit after a cold miss", "--base": "Clean HEAD accepted",
                    "--threads": "One requested thread reported", "-V": "Version 0.1.0",
                    "--version": "Version 0.1.0", **LEVELS}
    for option in sorted(options):
        result = "Unavailable without the types feature" if option in OPTIONAL else observations[option]
        lines.append(f"| `{option}` | {result} |")
    lines.extend(["", "## Group and level selectors", "",
                  "Probed the Clippy driver's group names, `clippy::all` and the special `warnings` selector. "
                  "Acceptance does not establish which members fired.", "",
                  "| Selector | Accepted by `-W` |", "| --- | --- |"])
    for group in sorted(groups):
        lines.append(f"| `{group}` | {'yes' if group in accepted else 'no'} |")
    lines.extend(["", "## Lint names", "", "Names absent from both columns are omitted.", "",
                  "| Name | Main scoreboard | Accepted by `-W` |", "| --- | --- | --- |"])
    for name in sorted(recognized | documented_names):
        listed = "yes" if name in documented_names else "no"
        lines.append(f"| `{name}` | {listed} | {'yes' if name in recognized else 'no'} |")
    return "\n".join(lines) + "\n"


def check_binary(binary):
    if sha256(binary.read_bytes()).hexdigest() != BINARY:
        raise ValueError("wrong release binary")


def inventory(binary, readme):
    check_binary(binary)
    data = readme.read_bytes()
    if sha256(data).hexdigest() != DOCUMENT:
        raise ValueError("wrong README revision")
    text = data.decode()
    names, options = documented(text)
    count = re.search(r"ports (\d+) lints", text)
    if count is None or options != FLAGS:
        raise ValueError("missing release claim or usage option")
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        root = Path(directory)
        (root / "src").mkdir()
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="probe"\nversion="0.1.0"\nedition="2024"\n')
        (root / "src/lib.rs").write_text("pub fn read(input: Option<u8>) -> u8 { input.unwrap() }\n")
        for args in (["init", "-q"], ["add", "Cargo.toml", "src/lib.rs"],
                     ["-c", "user.name=Probe", "-c", "user.email=probe@example.invalid",
                      "-c", "commit.gpgSign=false", "commit", "-qm", "Record initial control"]):
            subprocess.run(["git", "-c", "core.hooksPath=/dev/null", *args], cwd=root, check=True)
        result = observe(binary.resolve(), root, names)
    return render(*result, names, options, int(count[1]))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("readme", type=Path)
    args = parser.parse_args()
    print(inventory(args.binary, args.readme), end="")
