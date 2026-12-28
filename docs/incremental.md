# Incremental analysis for large Rust workspaces

Track the work in Qew 0470dj4c6 under epic A. The goal is to reduce the time from an edit to a trustworthy finding. A separate [compatibility effort](plan.md) compares those findings with Clippy and nagz. A fast replay of an incomplete answer must retain every coverage gap.

## Decision

Reuse the rust-analyzer database in the isolated worker. First measure the work repeated by a warm scanner. Then preserve the database across requests with the same project identity and update its changed inputs. Test the reuse that Salsa already provides before adding a second dependency tracker. A separate engine would have to capture every semantic read and duplicate rust-analyzer's invalidation and cancellation work.

A caller can keep its inferred types after an ordinary private callee body edit. Its tests may need to run again. Maintain distinct edges for semantic dependencies, compilation, observed behavior, tests and proofs. A directory tree or single owner per file loses shared modules, re-exports, blanket implementations, macro callers and the same file built in several targets. Keep many-to-many edges keyed by unit, configuration, definition and query. Each immutable revision owns its input snapshot. No relationships are dropped to fit a tree.

## What transfers

- [Blood's design](https://github.com/jkindrix/blood/blob/3ceccbd2d0a57d43bf6d45a197fdc90d553eddf2/docs/spec/CONTENT_ADDRESSED.md#13-implementation-status) separates definition identity from a file name and describes partial incremental support. Its [self-hosted compiler](https://github.com/jkindrix/blood/blob/3ceccbd2d0a57d43bf6d45a197fdc90d553eddf2/src/selfhost/main.blood#L5373-L5435) checks module hashes and existing outputs. [Function hashing](https://github.com/jkindrix/blood/blob/3ceccbd2d0a57d43bf6d45a197fdc90d553eddf2/src/selfhost/main.blood#L5999-L6040) and the [bootstrap cache index](https://github.com/jkindrix/blood/blob/3ceccbd2d0a57d43bf6d45a197fdc90d553eddf2/src/bootstrap/bloodc/src/content/build_cache.rs#L301-L349) are separate mechanisms. Use distinct content identities for interfaces and implementations. There is no basis here for assuming end-to-end definition-level reuse or borrowing a speed figure.
- [Rattle keeps per-crate sessions](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/cli/rattle/src/build/kept.rt#L150-L169) and [processes interfaces before objects](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/cli/rattle/src/build/round.rt#L84-L104). Retain state across requests and compare the results a dependent can see. Its [file stamps](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/cli/rattle/src/build/stamp.rt#L10-L11) can miss same-size writes. Whippy must check content or use a complete, versioned edit stream with recovery after gaps.
- [rustc red-green validation](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation-in-detail.html#improving-accuracy-the-red-green-algorithm) re-evaluates a query when necessary and compares its result before invalidating consumers. Record actual dependencies, including negative lookups. Revalidate in read order because an early change can select a different branch. Unknown means validation is required. Green means the result was validated or recomputed unchanged. Red means the result changed. A missing fact stays unavailable.
- [rust-analyzer's architecture](https://rust-analyzer.github.io/book/contributing/architecture.html) already separates item structure from body inference. Whippy pins `ra_ap_ide_db` 0.0.373. Its `RootDatabase::apply_change` in `src/apply_change.rs` cancels outstanding work before applying a change. Use the existing [Salsa validation model](https://salsa-rs.github.io/salsa/reference/algorithm.html) inside a revision-aware worker. A disk hit for a Whippy response and an internal inference hit are different measurements.

## Current boundaries

| Layer | Reuse today | Cost after an edit |
| --- | --- | --- |
| [Source facts](../crates/source/src/cache.rs) | Content and edition, shared across the current and previous traversals | Files are still read and hashed. A changed file is lowered again. |
| [Discovery](../crates/discovery/src/cache.rs) | Session metadata and validated Cargo graph inputs | Workspace selection, target inputs and filesystem membership still matter. |
| [Scanner](../crates/whippy/src/main.rs) | `--serve` retains traversal, graph and change state | Rebuilds demand and applies lint policy per request. |
| [Worker client](../crates/evidence-client/src/session.rs) | One isolated child per served stream, started on demand | A frame includes the current graph, members and every query. Project setup and source loading recur even with cached answers. |
| [Semantic snapshot](../tools/worker/src/snapshot.rs) | One loaded source set, separate normal and test graph configurations | Source-root fingerprints include all target dependencies. Shared inputs include the file list, library text, macro prefilter inputs and targets. |
| [Answer files](../tools/worker/src/reuse.rs) | One bounded, atomically replaced batch per mode | Individual records match by query and input closure. Each record keeps its current path, spans and unit. A private edit still invalidates its root and consumers. |

Run `qew plan status A`, `qew plan status B` and `qew list --state approved` before filing more work. The existing [measurements](measurements.md#mode-local-semantic-targets), [cache matrix](../scripts/check-cache-matrix.py) and [mode replays](../scripts/mode_requests.py) cover disk validity and shared inputs. The [served edit benchmark](measurements.md#served-edits) adds counts for the questions a private edit sends back to analysis. Keep the existing bounded files and mode checks as regression controls.

### Worker lifetime

Run `python3 scripts/check-worker-session.py` for the [framed worker protocol](../tools/worker/README.md). The stream owns one child and accepts one complete response at a time. The graph still expresses many-to-many membership and target dependencies. A stream never defines ownership of crates or sources. Launching another scanner gives it a separate worker. The worker hashes its own executable once for disk identities, and the scanner checks the sibling contents before each batch. If the executable changes, the old child exits before its replacement starts.

### Source-root reuse

Run `python3 scripts/check-query-reuse.py`. The worker follows the [loaded graph](../tools/worker/src/inputs.rs), including target aliases and all dependencies assigned to the same source root. It folds source digests from dependencies to consumers. Incomplete or cyclic closures, unknown files and queries with configured paths use the entire snapshot. The file set, library contents, macro definitions and import aliases remain shared. A [record](../tools/worker/src/reply_cache.rs) uses the full question, including spans. A changed submission index alone does not invalidate it. Every scan still loads and hashes sources. This establishes a crate boundary for reuse. Definition-level inference across edits requires a separate measurement.

## Independently reviewable deliveries

Each row needs a reviewed finishable contract before implementation. Run clean comparisons on the same revision, with the same configuration and cache disabled. A coverage loss, stale answer, extra finding, duplicate, moved site or changed level fails the delivery.

| Delivery | Independent check |
| --- | --- |
| 1. Measure current fan-out | Run `python3 scripts/benchmark-edits.py --consumers 2 --samples 3` in isolation. Capture full reports and per-mode batches. Compare every distinct source state with a fresh process. Count requested and reused semantic questions. Require a cross-crate signature mutation that removes a known diagnostic. |
| 2. Establish dependency boundaries | On generated workspaces with independent branches, change one provider. Retain unaffected branch answers only when all transitive inputs are validated. Show fewer recomputed questions and exact clean equality for edits, reversals, shared dependencies and dependency additions. Fall back for ambiguous dependency ownership. |
| 3. Retain the semantic database | Keep one worker per serve session. Compare same-length edits, shifted spans, repeated failed queries, deletes, cfg switches and changed manifests. Count loads, applied edits and actual recomputations separately. Prove that the worker exits with the session and that a replacement starts clean after failure. Bound retained memory and queue length before enabling concurrent requests. |
| 4. Refine definition dependencies | Measure the Salsa queries that rerun for independent functions, then address only remaining coarse work. A changed ordinary body must refresh its own diagnostics. Demonstrate a caller staying green when its observed signature is unchanged. Verify changes to constants, opaque outputs, bounds, trait impls and macros reach their users. |
| 5. Reuse across revisions | Replay A, B, A and a relocated clean checkout. Require hits on validated portable results, misses for every relevant external input, atomic writes, concurrent readers, bounded totals, eviction and corruption recovery. Keep path-sensitive inputs local. |
| 6. Compare observable interfaces | Check downstream reuse for public body edits with identical observed interface. Invalidate on changes to types, layout, trait selection, associated items, cfg, re-exports, exported macros and callable signatures. Incomplete interfaces require broader validation. |
| 7. Schedule rules and report deltas | Classify every registered rule by actual reads, from tokens through workspace-wide inputs. Re-anchor results against the current parse. Compare added, changed and removed findings to full reports after whitespace, line moves and scoped lint-level edits. Never emit a fix without verified applicability. |
| 8. Optional test impact | Export separate test-selection evidence for nextest. Include integration targets, dispatch, fixtures and recorded runtime coverage. A changed body selects behavior-dependent tests even when callers stay green for linting. Incomplete edges select all affected packages or the full suite. |
| 9. Optional verification impact | Identify affected Kani harnesses and Verus proofs out of process. Change a specification, assumption, invariant, solver setting or tool version in turn. Every affected unit must be selected. Leave execution and proof validity to the verifier. |

### Keys and trust

[Blood normalizes names and strips source positions](https://github.com/jkindrix/blood/blob/3ceccbd2d0a57d43bf6d45a197fdc90d553eddf2/docs/spec/CONTENT_ADDRESSED.md#31-canonicalization-goals) for semantic identity. Whippy can do this only for queries that ignore those inputs. Renaming a binding with the same type can change `redundant_field_names`. A blank line can move the replacement span, and a documentation comment can become an attribute. Verify binding names, exact syntax and current locations wherever a rule observes them.

Separate stable identity from revision-specific content. Keys need the analyzer and schema version, lint and query kind, package and target identity, toolchain, cfg, features, relevant environment and ordered input identities. Keep body, signature, visibility, bounds, type layout, trait impl, constant, macro and lint configuration fingerprints distinct. Store the dependency list and the result fingerprint alongside any persisted answer. Avoid absolute positions as cross-revision identities. Validate or recompute anchors for diagnostics, expansion provenance and suggested replacements.

Treat ambiguous identities, new matching impls, path-sensitive macros, build outputs, unresolved cfg, generic and const bodies, inference and opaque types conservatively. A stable public interface cannot certify a compiled artifact or the behavior of a test. Never execute project build scripts or procedural macros. The default scanner has no test runner, compiler, verifier or network service.

An optional shared store would require a separate trust boundary. Untrusted PRs must not publish trusted results. Authenticate provenance, limit reads and decoding, reject incompatible data and fall back to local computation on any validation failure. Content hashes alone cannot establish who computed an answer. Keep private source, local paths, environment and raw workspace diagnostics out of public artifacts.

### Scale and stopping rules

Measure warm no-change, syntax-only, private body, public body, public signature, foundation, trait impl, macro, feature, revision switch and restored CI checkout separately. Report wall p50, p95, p99, sample count, CPU, peak RSS, disk, hit rate and fan-out. Use at least 100 independent observations before interpreting a p99 as a tail estimate. Small runs are smoke tests. Compare the same geometry and machine in isolation. Record time to the first useful finding separately from time to a complete report.

The proposed warm budgets are 50 ms idle, 100 ms syntax, 250 ms private body, 1 s semantic edit, 500 ms impact analysis and 1 s to the first useful finding. These are targets for a representative workspace around 3,600 crates and 150,000 files. No small fixture establishes them. Keep build artifacts out of traversal and measure the cost of irrelevant directories independently. Retain an optimization only when clean equivalence holds and repeated measurements justify its memory and maintenance cost.
