"""Exercise independent native item and expression visitors against host syntax facts."""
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
ITEM, BINARY_EXPR = "fixture_syntax::item_fn", "fixture_syntax::expression_bin_expr"
SOURCE = '''// fn fake() {} and a + b are trivia
mod outer {
    /* nested trivia */
    fn actual() { let raw = r###"fn impostor() {} x + y"###; let café = 1 + 2; }
}
'''


def record():
    path = TARGET / "debug" / LIB.format("whippy_fixture_syntax")
    return {"path": str(path), "sha256": sha256(path.read_bytes()).hexdigest(),
            "rules": [{"id": ITEM, "level": "warn"},
                      {"id": BINARY_EXPR, "level": "warn"}]}


def main():
    from edit_observations import response

    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        source = root / "main.rs"
        manifest = folder / "plugins.json"
        metrics = folder / "metrics.jsonl"
        manifest.write_text(json.dumps({"libraries": [record()]}))
        args = [BINARY, root, "--message-format=json", "--plugin-manifest", manifest]
        env = dict(os.environ, WHIPPY_CACHE_DIR="", WHIPPY_PLUGIN_METRICS=str(metrics))
        original = "#![warn(clippy::dbg_macro)]\n" + SOURCE.replace("let raw", "dbg!(42); let raw")
        changed = original.replace("1 + 2", "123")
        malformed = "mod broken { fn f( {"
        foreign = "// probe foreign handle\nfn f() {}"
        enormous = "fn f() {\n" + "let _ = 1;\n" * 80 + "}"
        with subprocess.Popen([*args, "--serve"], stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, env=env) as child:
            try:
                for text, parses, callbacks in [
                    (original, 1, 2), (original, 0, 0), (changed, 1, 2),
                    (changed, 0, 0), (original, 1, 0),
                    (malformed, 1, 0), (malformed, 1, 0),
                    (enormous, 1, 1), (enormous, 0, 1),
                    (foreign, 1, 1), (foreign, 0, 1), (original, 1, 0),
                ]:
                    source.write_text(text)
                    child.stdin.write(b"scan\n")
                    child.stdin.flush()
                    report = json.loads(response(child.stdout, 180))
                    latest = json.loads(metrics.read_text().splitlines()[-1])
                    assert latest == {"syntax_parses": parses, "callbacks": callbacks}, (text[:30], latest, parses, callbacks)
                    fresh = subprocess.run(args, capture_output=True, timeout=180,
                                           env=dict(os.environ, WHIPPY_CACHE_DIR=""))
                    assert report == json.loads(fresh.stdout), report
                    if text == malformed:
                        assert report["outcome"] == "findings"
                        assert {row["code"] for row in report["diagnostics"]} == {"parse"}
                        continue
                    if text in (enormous, foreign):
                        assert report["outcome"] == "incomplete", report["outcome"]
                        status = "Limit" if text == enormous else "Invalid"
                        gap, = [g for g in report["configuration_gaps"] if g["kind"] == "native_lint"]
                        assert Path(gap["path"]) == source and gap["message"].endswith(status), gap
                        assert [row["code"] for row in report["diagnostics"]] == ["dead_code"]
                        continue
                    rows = report["diagnostics"]
                    assert any(d["code"] == "clippy::dbg_macro" for d in rows), rows
                    selected = [d for d in rows if d["code"] in (ITEM, BINARY_EXPR)]
                    line = text.splitlines()[4]
                    # The parser attaches the preceding comment to the function.
                    expected = [(ITEM, 4, 5, 5, len(line) + 1)]
                    if text == original:
                        start = line.index("1 + 2") + 1
                        expected.insert(0, (BINARY_EXPR, 5, start, 5, start + 5))
                    actual = []
                    for row in selected:
                        span, = row["primary_spans"]
                        assert row["severity"] == "warning" and span["path"] == "main.rs"
                        assert (row["line"], row["column"]) == (span["line"], span["column"])
                        actual.append((row["code"], span["line"], span["column"],
                                       span["end_line"], span["end_column"]))
                    assert actual == expected, (actual, expected)
            finally:
                child.stdin.close()
                child.wait(timeout=180)
        print("Independent visitors, served parse counts, failures and recovery verified")


if __name__ == "__main__":
    main()
