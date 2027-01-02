"""Exercise the actual Whippy process with synthetic native libraries only."""
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from rule_controls import BINARY, package

TARGET = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
LIB = {"darwin": "lib{}.dylib", "linux": "lib{}.so", "win32": "{}.dll"}[sys.platform]
FIRST, SECOND = "demo::marker", "example::marker"
SOURCE = """#![warn(clippy::dbg_macro)]
fn main() {
    // TODO
    dbg!(1);
}
"""


def record(name, code, level="warn", options=""):
    path = TARGET / "debug" / LIB.format("whippy_fixture_" + name)
    return {"path": str(path), "sha256": sha256(path.read_bytes()).hexdigest(),
            "rules": [{"id": code, "level": level, "options": options}]}


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        source = root / "main.rs"
        source.write_text(SOURCE)
        sentinel = root / "ran-build"
        (root / "build.rs").write_text('fn main(){std::fs::write("ran-build", "yes").unwrap();}')
        manifest = folder / "plugins.json"
        log = folder / "callbacks"
        env = dict(os.environ, WHIPPY_FIXTURE_LOG=str(log))

        def scan(records, serve=False, trust=manifest, extra=()):
            trust.write_text(json.dumps({"libraries": records}))
            log.unlink(missing_ok=True)
            args = [BINARY, root, "--message-format=json", "--plugin-manifest", trust, *extra]
            if serve:
                args.append("--serve")
            with subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env) as child:
                output, _ = child.communicate("scan\nscan\n" if serve else "", timeout=180)
            reports = [json.loads(line) for line in output.splitlines()]
            assert len(reports) == (2 if serve else 1) and reports[0] == reports[-1], reports
            calls = log.read_text().splitlines() if log.exists() else []
            assert all(int(line.split()[0]) == child.pid for line in calls) and not sentinel.exists()
            paths = sorted(line.split()[1] for line in calls)
            if calls:
                assert paths == sorted(["main.rs", "build.rs"] * len(records)), paths
            return reports[0], len(calls)

        baseline, calls = scan([])
        assert baseline["outcome"] != "failed" and calls == 0, baseline["diagnostics"]
        first = record("good", FIRST)
        second = record("other", SECOND, "deny")
        for records in [[], [first], [second], [second, first]]:
            expected = sorted(r["rules"][0]["id"] for r in records)
            for serve in (False, True):
                report, count = scan(records, serve)
                assert report["scope"]["parsed_visits"] == 2
                assert count == 2 * len(expected), (count, expected)
                rows = report["diagnostics"]
                assert any(d["code"] == "clippy::dbg_macro" for d in rows), rows
                selected = [d for d in rows if d["code"] in (FIRST, SECOND)]
                assert [d["code"] for d in selected] == expected, selected
                for d in selected:
                    assert d["severity"] == ("warning" if d["code"] == FIRST else "error")
                    assert (d["path"], d["line"], d["column"]) == ("main.rs", 3, 8)
                    assert d["suggestions"][0]["edits"][0]["replacement"] == "DONE"
                    assert d["suggestions"][0]["applicability"] == "MachineApplicable"
        source.write_text(SOURCE.replace("fn main", "#[allow(demo::marker)]\nfn main"))
        report, _ = scan([first, second])
        assert [d["code"] for d in report["diagnostics"] if d["code"] in (FIRST, SECOND)] == [SECOND]
        source.write_text(SOURCE)
        for records, trust in [([dict(first, sha256="0" * 64)], manifest), ([first, first], manifest),
                               ([first], root / "plugins.json"), ([record("good", FIRST, options="bad-span")], manifest)]:
            report, count = scan(records, trust=trust)
            assert report["outcome"] in ("failed", "incomplete"), report
            assert count == (2 if records[0]["rules"][0]["options"] == "bad-span" else 0)
        print("Native library selection, process, levels, fixes, trust and warm reuse verified")


if __name__ == "__main__":
    main()
