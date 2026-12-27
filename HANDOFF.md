# Whippy handoff

The goal is type-aware Rust diagnostics and macro expansion without compiling inspected packages. Work is tracked in qew. Read CLAUDE.md and docs/plan.md.

The standalone import is under review. Use only synthetic controls and the pinned upstream UI corpus. No legacy history belongs on the remote.

The scanner joins syntax, package policy and evidence by unit and source range. The worker loads a project per mode and evaluates queries on separate database handles. See tools/worker/README.md and docs/measurements.md. The disk cache holds metadata, never lint verdicts. Test on a fresh clone with sh scripts/gate.sh.

Open work starts with qew 046wzsxne, 046wzsxpg, 046y1xsef and 046y1xsfk. The location-only typed control can collapse duplicate sites. The UI comparison needs a global extra-site assertion. Keep semantic inference out of the scanner and do not execute proc macros during a scan.
