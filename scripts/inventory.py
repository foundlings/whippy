"""Summarize a full cargo metadata graph and retain target names for inspection."""
from collections import Counter
import json
import sys
from pathlib import Path


def inventory(graph):
    local = set(graph["workspace_members"])
    if not local or not graph["resolve"]:
        raise ValueError("expected full metadata for a nonempty workspace")
    packages = {p["id"]: p for p in graph["packages"]}
    if not local <= packages.keys():
        raise ValueError("missing workspace packages")
    summary = {"workspace": len(local), "packages": len(packages)}
    for kind in ("proc-macro", "custom-build"):
        targets = {
            p["id"]: t["src_path"]
            for p in packages.values()
            for t in p["targets"]
            if kind in t["kind"]
        }
        summary[kind] = {
            "workspace": len(local.intersection(targets)),
            "total": len(targets),
            "workspace_sources": Counter(
                str(Path(path).resolve(strict=True))
                for package, path in targets.items() if package in local
            ),
            "targets": targets,
        }
    return summary


if __name__ == "__main__":
    sample = inventory({
        "workspace_members": ["a"], "resolve": {"nodes": []},
        "packages": [
            {"id": "a", "targets": [{"kind": ["custom-build"], "src_path": __file__}]},
            {"id": "b", "targets": [{"kind": ["proc-macro"], "src_path": "lib.rs"}]},
        ],
    })
    if (sample["custom-build"]["workspace"], sample["proc-macro"]["workspace"],
            sample["proc-macro"]["total"]) != (1, 0, 1):
        raise ValueError("target classification failed")
    shared = inventory({
        "workspace_members": ["first", "second"], "resolve": {"nodes": []},
        "packages": [
            {"id": name, "targets": [{"kind": ["custom-build"], "src_path": str(path)}]}
            for name, path in (
                ("first", Path(__file__).absolute()),
                ("second", Path(__file__).parent.absolute() / ".." / "scripts/inventory.py"),
                ("external", Path(__file__).absolute()),
            )
        ],
    })
    if shared["custom-build"].get("workspace_sources") != {str(Path(__file__).resolve()): 2}:
        raise ValueError("shared script must retain both workspace edges and exclude external use")
    print(json.dumps(inventory(json.loads(Path(sys.argv[1]).read_bytes())), indent=2))
