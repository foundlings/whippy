"""Identify the verification population for each registered Clippy lint."""
import ast
from dataclasses import dataclass
import json
from pathlib import Path
import shlex


@dataclass(frozen=True)
class CoverageRoutes:
    selected: set[str]
    ordinary: set[str]
    independent: dict[str, Path]


def coverage_routes(registered, selected, ordinary, controls, scheduled):
    selected = registered & selected
    ordinary = (registered & ordinary) - selected
    remaining = registered - selected - ordinary
    if stale := controls.keys() - remaining:
        raise ValueError(f"stale independent control: {sorted(stale)}")
    if missing := remaining - controls.keys():
        raise ValueError(f"missing verification route: {sorted(missing)}")
    if unscheduled := set(controls.values()) - scheduled:
        raise ValueError(f"control is outside the combined gate: {sorted(unscheduled)}")
    return CoverageRoutes(selected, ordinary, controls)


def scheduled_driver_controls(gate):
    """Read the direct Python commands in the full-gate section."""
    _, separator, full = gate.partition("rust_checks --clippy --workspace")
    if not separator:
        raise ValueError("combined gate entry point missing")
    controls = set()
    for line in full.splitlines():
        words = shlex.split(line, comments=True)
        if words[:4] == ["nice", "-n", "15", "python3"] and len(words) == 5:
            path = Path(words[4])
            if path.parent == Path("scripts") and path.name.startswith("check-"):
                controls.add(path)
    return controls


def load_routes(registered, selected_sites, ordinary_sites):
    pairs = json.loads(Path("corpus/control/ui-independent-controls.json").read_text())
    controls = {}
    declarations = {}
    for name, script in pairs:
        path = Path(script)
        if name in controls or not path.is_file():
            raise ValueError(f"duplicate or missing independent control: {name}, {path}")
        if path not in declarations:
            tree = ast.parse(path.read_text(), filename=str(path))
            declarations[path] = {
                node.value for node in ast.walk(tree)
                if isinstance(node, ast.Constant) and isinstance(node.value, str)
            }
        if name not in declarations[path] and name.removeprefix("clippy::") not in declarations[path]:
            raise ValueError(f"independent control does not name its rule: {name}, {path}")
        controls[name] = path
    return coverage_routes(
        registered, {site.lint for site in selected_sites},
        {site.lint for site in ordinary_sites}, controls,
        scheduled_driver_controls(Path("scripts/gate.sh").read_text()),
    )
