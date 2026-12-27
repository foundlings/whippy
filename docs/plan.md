# Plan

## Full parity

Track [epic A](https://github.com/foundlings/whippy/issues/25) with `qew plan status A`. Compare Clippy and nagz independently. The current selected UI suite measures a subset. Never treat its result as catalog parity. Use only release documentation and original black-box controls for nagz.

- [x] Pin the [nagz release inventory](nagz-inventory.md) and [Clippy driver inventory](clippy-catalog.md).
- [ ] Compare conflicting behavior with independent controls for each release.
- [ ] Resolve each Clippy UI miss and verify the corresponding negative cases. Keep per-site multiplicity.
- [ ] Compare nagz lint levels, changed scans and observable CLI behavior on original fixtures.
- [ ] Check independent projects, spans, fixes, configuration, macro behavior and cold and warm equivalence.

The epic groups review decisions. Individual fixtures may cover multiple lints and each lint may use several evidence sources. Retain those links through per-lint observations and jj evidence. Only require another task when an agreed check depends on it.

## Standalone foundation

- [x] Verify standalone fixtures and the issue mirror. Keep private history local.
- [x] Follow local path dependents and newly configured restrictions in changed mode. Files, units, dependencies and policies retain their many-to-many links through explicit visits. A directory tree alone loses cross-package use.
- [x] Compare wildcard enum arms, direct missing fields and pending async expectations against live controls.
- [x] Enforce a floor and reject extra primary locations across the scored UI suite.
- [x] Bound persistent metadata and semantic batches. Preserve per-mode evidence and evaluate lint policy on each scan.

## Remaining limits

Use `qew ready` for the open issues. Improve aliases, generated items and target selection with paired positive and negative controls. Keep duplicate-site comparisons exact. Further performance work should separate cold inference from reuse and include invalidation costs.
