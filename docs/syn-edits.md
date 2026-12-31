# Private function edits in Syn

This benchmark compares a running Whippy process with a new process
that has access to a disk cache seeded on the unchanged source. It
measures the pinned scanner below. Later lint additions can change
the amount of work per scan.

## Inputs

| Input | Revision or SHA-256 |
| --- | --- |
| Syn 3.0.10, published source | `97ec37dda8a893a460066da694fd1eb7cb30538a` |
| Syn Cargo.lock | `a520598f761ea734d76b2f256a5a44d5116018c3b5ea86ee6aee8f6c00e83b77` |
| Whippy | `671e50ac22708b86b722a053676ef9efef5843bc` |
| Whippy Cargo.lock | `c76d10419a91c63a8d6a45fbc772729eb063e3116c14559c9c2875e1526d5522` |
| Scanner binary | `cf3972cc3826b68aee2dc196a2cc3545e23590bd5788ef3098273db22473e5a6` |
| Worker binary | `9585ce7148ce58dea1ae4e8923767321bf1e6590c8086652e87e95043cdb8a72` |

The workload is one package with 29 scan units. The edit replaces
`Span::call_site()` with `Span::mixed_site()` in the private
`tokens_to_parse_buffer` function in `src/parse.rs`. The helper
copies the published package outside any enclosing Cargo workspace.
It checks the lock digest and rejects a target directory in the copy.

## Replay

Use the same build directory throughout. Build both tools from the pinned
Whippy revision using Rust 1.100, then return to the revision containing
the benchmark script without rebuilding. The following commands assume
a clean jj checkout, an available local dependency cache and one copy
of the published Syn package in the Cargo registry.

```sh
set -eu
export RUSTUP_TOOLCHAIN=1.100 CARGO_BUILD_JOBS=4 CARGO_NET_OFFLINE=true
export CARGO_TARGET_DIR="$PWD/target"
helper=$(jj log --no-graph -r @- -T commit_id)
jj new 671e50ac22708b86b722a053676ef9efef5843bc
cargo build --release --locked -p whippy -p whippy-worker
shasum -a 256 Cargo.lock target/release/whippy target/release/whippy-worker
jj new "$helper"
python3 -m unittest discover -s scripts -p test_benchmark_syn_edits.py
python3 scripts/benchmark-syn-edits.py --samples 3 \
  --binary target/release/whippy \
  --binary-sha256 "$(shasum -a 256 target/release/whippy | awk '{print $1}')" \
  --worker-sha256 "$(shasum -a 256 target/release/whippy-worker | awk '{print $1}')"
```

Record the build digests for each replay. Different build environments
can produce different binaries. The first output line gives the local
results directory. Keep that directory for verification. It contains
absolute paths and copies of the input.

## Reading the measurements

The helper runs two clean scans with disk caching disabled. Each of
three independent pairs gets a new source copy and separate cache
directories. A served session receives four requests in order, starting
with a seed, followed by an unchanged scan, the edit and a reversal.
A separate process seeds the second cache, then exits. A fresh process
sees the edited source and that second cache.

Elapsed time for served requests starts immediately before sending
`scan` and ends when the reply arrives. It excludes the source write.
Fresh edit time includes process launch and exit. Peak RSS and CPU
time from `/usr/bin/time` describe the whole process invocation.
The served figures cover all four requests together.

Scanner counters come from `whippy.scanner.v1` on stderr. Visits may
repeat across targets. A hit reuses an in-memory source fact, including
reuse within a single scan. Extraction time accumulates across parallel
tasks and may exceed traversal wall time. These counters do not measure
semantic query reuse.

## Clean reference scans

The two clean scans produced the same report bytes. The body edit
changes the source but leaves the observed diagnostics unchanged.
Report equality alone cannot distinguish correct reuse from returning a
stale report on this input. Check the source extraction counters as well.
This experiment does not establish correctness for edits that add or
remove diagnostics.

The benchmark ran sequentially on a shared Apple Silicon machine.
An unrelated Cargo process ran during the edited clean scan. A Whippy
debug build and lint controls also overlapped the paired samples. The
release binaries stayed fixed. Wall times include host contention. The paired samples describe reuse on this workload. They cannot
establish a general latency guarantee.

| Clean input | Elapsed s | User CPU s | System CPU s | Peak RSS bytes | Visits | Fact hits | Extractions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Original | 78.33 | 73.73 | 1.05 | 1,572,274,176 | 191 | 111 | 80 |
| Edited | 128.03 | 75.59 | 1.70 | 1,603,862,528 | 191 | 111 | 80 |

## Independent report check

Set `RUN` to the results directory printed by the helper. The following
check compares the complete report bytes, including coverage and
configuration gaps. It verifies the stored lockfile and rejects any
inspected target directory. Run it before discarding the staged sources.

```sh
python3 - "$RUN" <<'PY'
import hashlib
import json
from pathlib import Path
import sys

root = Path(sys.argv[1])
results = json.loads((root / "results.json").read_text())
lock = "a520598f761ea734d76b2f256a5a44d5116018c3b5ea86ee6aee8f6c00e83b77"
baseline = (root / "clean-baseline.json").read_bytes()
edited = (root / "clean-edited.json").read_bytes()
assert [r["sample"] for r in results["runs"]] == [1, 2, 3]
for run in results["runs"]:
    folder = root / f"sample-{run['sample']}"
    for phase in ("seed", "no-change", "reversal", "fresh-seed"):
        assert (folder / f"{phase}.json").read_bytes() == baseline, phase
    for phase in ("body-edit", "fresh-edit"):
        assert (folder / f"{phase}.json").read_bytes() == edited, phase
    rows = [run["warmup"], *run["requests"]]
    assert [r["phase"] for r in rows] == ["seed", "no-change", "body-edit", "reversal"]
    seed, unchanged, edit, restored = [r["scanner"] for r in rows]
    assert unchanged["cache_hits"] > 0
    assert 0 < edit["fact_extractions"] < seed["fact_extractions"]
    assert 0 < restored["fact_extractions"] < seed["fact_extractions"]
    for log, frames in [
        ("session", [r["scanner"] for r in rows]),
        ("fresh-seed", [run["fresh_seeded_cache_edit"]["seed_scanner"]]),
        ("fresh-edit", [run["fresh_seeded_cache_edit"]["scanner"]]),
    ]:
        lines = (folder / f"{log}.stderr").read_text().splitlines()
        prefix = "whippy.scanner.v1 "
        assert [json.loads(s[len(prefix):]) for s in lines if s.startswith(prefix)] == frames
    source = folder / "syn"
    assert hashlib.sha256((source / "Cargo.lock").read_bytes()).hexdigest() == lock
    assert not any(path.is_dir() for path in source.rglob("target"))
print("Three pairs verified")
PY
```
