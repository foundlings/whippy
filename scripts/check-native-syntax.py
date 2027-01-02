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
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        source = root / "src" / "lib.rs"
        source.write_text(SOURCE)
        manifest = folder / "plugins.json"
        metrics = folder / "metrics.jsonl"
        manifest.write_text(json.dumps({"libraries": [record()]}))
        env = dict(os.environ, WHIPPY_PLUGIN_METRICS=str(metrics))

        def scan(serve=False):
            metrics.unlink(missing_ok=True)
            args = [BINARY, root, "--message-format=json", "--plugin-manifest", manifest]
            if serve:
                args.append("--serve")
            with subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.PIPE, text=True, env=env) as child:
                output, error = child.communicate("scan\nscan\n" if serve else "", timeout=180)
            assert child.returncode == 0, error
            reports = [json.loads(line) for line in output.splitlines()]
            assert len(reports) == (2 if serve else 1), reports
            assert reports[0] == reports[-1], reports
            return reports[0], [json.loads(line) for line in metrics.read_text().splitlines()]

        report, cold_metrics = scan()
        rows = [row for row in report["diagnostics"] if row["code"] in (ITEM, BINARY_EXPR)]
        item_start = SOURCE.index("fn actual")
        item_end = SOURCE.index("\n}", item_start)
        expr_start = SOURCE.index("1 + 2")
        assert [(row["code"], row["start"], row["end"]) for row in rows] == [
            (ITEM, item_start, item_end), (BINARY_EXPR, expr_start, expr_start + len("1 + 2"))
        ], rows
        assert sum(row["syntax_parses"] for row in cold_metrics) == 1, cold_metrics

        _, warm_metrics = scan(serve=True)
        assert not any(row["syntax_parses"] for row in warm_metrics), warm_metrics
        assert sum(row["callbacks"] for row in warm_metrics) == 4, warm_metrics

        source.write_text(SOURCE.replace("1 + 2", "3 + 4"))
        _, changed_metrics = scan(serve=True)
        assert sum(row["syntax_parses"] for row in changed_metrics) == 1, changed_metrics
        assert sum(row["callbacks"] for row in changed_metrics) == 4, changed_metrics

        source.write_text(SOURCE)
        _, reversed_metrics = scan(serve=True)
        assert sum(row["syntax_parses"] for row in reversed_metrics) == 1, reversed_metrics
        assert sum(row["callbacks"] for row in reversed_metrics) == 4, reversed_metrics
        print("Native syntax visitors verified byte ranges, trivia, raw strings and parse reuse")


if __name__ == "__main__":
    main()
