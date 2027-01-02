"""Check group precedence and expectation counts for independently loaded visitors."""
from collections import Counter
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from rule_controls import BINARY, package

TARGET = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
LIB = TARGET / "debug" / ("libwhippy_fixture_syntax." + ("dylib" if sys.platform == "darwin" else "so"))
ITEM = "fixture_syntax::item_fn"
EXPR = "fixture_syntax::expression_bin_expr"
GROUP = "fixture_syntax::structure"
UNMET = "unfulfilled_lint_expectations"


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        manifest = folder / "plugins.json"
        manifest.write_text(json.dumps({"libraries": [{
            "path": str(LIB), "sha256": sha256(LIB.read_bytes()).hexdigest(),
            "rules": [{"id": ITEM, "level": "warn"}, {"id": EXPR, "level": "deny"}]}]}))
        args = [BINARY, root, "--message-format=json", "--plugin-manifest", manifest]

        def scan(attributes, expected, expression="1 + 2"):
            text = "".join(f"#![{level}({selector})]\n" for level, selector in attributes)
            (root / "main.rs").write_text(text + f"fn main() {{ let _ = {expression}; }}\n")
            run = subprocess.run(args, capture_output=True, timeout=90)
            report = json.loads(run.stdout)
            actual = Counter((r["code"], r["severity"]) for r in report["diagnostics"])
            assert actual == Counter(expected), (attributes, actual, expected)
            assert not any(g["kind"] in ("unchecked_expectation", "native_lint")
                           for g in report["configuration_gaps"]), report["configuration_gaps"]

        scan([], [(ITEM, "warning"), (EXPR, "error")])
        scan([("allow", GROUP)], [])
        scan([("deny", GROUP), ("allow", ITEM)], [(EXPR, "error")])
        scan([("forbid", EXPR), ("allow", GROUP)], [(EXPR, "error")])
        scan([("expect", GROUP)], [])
        scan([("expect", EXPR)], [(ITEM, "warning")])
        scan([("expect", EXPR)], [(ITEM, "warning"), (UNMET, "warning")], "7")


if __name__ == "__main__":
    main()
