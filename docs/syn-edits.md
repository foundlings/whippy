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

## Paired observations

All three sessions reused facts on 191 of 191 visits without a change.
Each edit and reversal extracted facts once and reused them on the
other 190 visits. A new process with a seeded disk cache still extracted
facts 80 times on each edited scan. Fact hits include repeated visits
within a scan, so the 111 fresh hits do not establish persistent reuse.

All 18 reports from the three pairs matched their clean counterparts
byte for byte, including 69 diagnostics, 648 coverage records and 37
configuration gaps. The lockfile and build artifact checks passed.

Elapsed times are observations from the shared host. The served process
resource totals cover the entire session. Extraction work can overlap
across threads, so its cumulative time can exceed wall time.

| Pair | Request | Elapsed ms | Visits | Reads | Parses | Extractions | Fact hits | Traversal ms | Extraction ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | seed | 208915.18 | 191 | 191 | 80 | 80 | 111 | 148568.47 | 178310.88 |
| 1 | no-change | 8627.84 | 191 | 191 | 0 | 0 | 191 | 46.55 | 0.0 |
| 1 | body-edit | 34984.88 | 191 | 191 | 1 | 1 | 190 | 2538.54 | 2459.54 |
| 1 | reversal | 28357.13 | 191 | 191 | 1 | 1 | 190 | 4450.81 | 4384.0 |
| 1 | fresh edit | 179476.09 | 191 | 191 | 80 | 80 | 111 | 148445.7 | 196210.69 |
| 2 | seed | 218797.82 | 191 | 191 | 80 | 80 | 111 | 184349.54 | 239283.18 |
| 2 | no-change | 1256.35 | 191 | 191 | 0 | 0 | 191 | 13.45 | 0.0 |
| 2 | body-edit | 6271.64 | 191 | 191 | 1 | 1 | 190 | 464.34 | 453.71 |
| 2 | reversal | 5240.92 | 191 | 191 | 1 | 1 | 190 | 448.5 | 439.38 |
| 2 | fresh edit | 396253.52 | 191 | 191 | 80 | 80 | 111 | 333639.52 | 443126.61 |
| 3 | seed | 202447.61 | 191 | 191 | 80 | 80 | 111 | 183167.52 | 281246.89 |
| 3 | no-change | 2610.7 | 191 | 191 | 0 | 0 | 191 | 34.59 | 0.0 |
| 3 | body-edit | 8984.16 | 191 | 191 | 1 | 1 | 190 | 666.44 | 633.32 |
| 3 | reversal | 7575.3 | 191 | 191 | 1 | 1 | 190 | 1991.15 | 1942.87 |
| 3 | fresh edit | 108833.68 | 191 | 191 | 80 | 80 | 111 | 84913.96 | 125032.18 |

| Pair | Process | User CPU s | System CPU s | Peak RSS bytes |
| --- | --- | --- | --- | --- |
| 1 | served session | 87.34 | 8.13 | 1818017792 |
| 1 | fresh edit | 99.62 | 2.89 | 1185447936 |
| 2 | served session | 110.52 | 5.09 | 1825439744 |
| 2 | fresh edit | 112.37 | 2.51 | 1551106048 |
| 3 | served session | 105.89 | 5.73 | 1827454976 |
| 3 | fresh edit | 74.92 | 1.07 | 1548681216 |

| Input | Diagnostics | Coverage records | Configuration gaps | Report SHA-256 |
| --- | --- | --- | --- | --- |
| baseline | 69 | 648 | 37 | `48f8d07bad293ee3081926118f8dcaea3b7eff12c8a06b133495d7125e69b5c8` |
| edited | 69 | 648 | 37 | `48f8d07bad293ee3081926118f8dcaea3b7eff12c8a06b133495d7125e69b5c8` |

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
