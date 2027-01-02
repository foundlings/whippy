# Native lint ABI v1

This is the binary contract for independently built, trusted Rust lint libraries.
The conformance host only accepts test artifacts. Loading a native library runs
code with the host's privileges, including initializers before symbol checks.
A matching Stabby report verifies layout compatibility and provides no isolation.

Build a same-target cdylib against `whippy-lint-api` and the exact Stabby revision
in the workspace manifest. The SDK's `export_lints!` macro emits four checked
symbols. Load each through `StabbyLibrary::get_stabbied`. Keep the library
mapped while using any function, descriptor or result. Reject unknown majors,
required capability bits and mismatched reports before executing a scan.
Version 1.0 supports zero capability bits. The additive test host recognizes
bit zero to demonstrate negotiation. New operations need separate checked
exports. Changing an existing type requires another major.

1. `whippy_lints_v1(index)` returns a descriptor. Start at zero, then enumerate
   the remaining indices below `rules`. Each rule has its own namespaced ID and
   fact schema. A single-rule library has one descriptor.
2. `whippy_scan_v1` borrows the relative path, source, options and facts as
   immutable UTF-8 for one synchronous invocation. The caller keeps all four
   buffers live. The SDK converts pointer-length pairs to scoped views. Plugin
   code must return typed failures and must never unwind across an export.
3. `whippy_read_v1` copies the message followed by replacement bytes into the
   caller’s exclusive buffer. Both lengths are in bytes. Validate ranges as
   half-open UTF-8 offsets in the same source. A fix replaces that range.
   The current SDK reports both required byte counts on a short buffer.
   It accepts null with length zero and rejects null with a nonzero length.
   For compatibility with older libraries always supply a non-null pointer,
   even for an empty slice, and check status before reading any bytes.
4. `whippy_release_v1` destroys the plugin-owned batch, including empty batches.
   Read and release on the scanning thread. One active batch per thread per
   library is supported. Release on every exit path. Discard partial output
   after any error. A second release or post-release read returns Expired.

Run `python3 scripts/check-lint-abi.py` after fetching dependencies. It builds
two cdylibs separately, checks their digests across two host builds, compares a
multibyte span and replacement, and checks rejection, panic containment, busy
state, release and expiry. Panic containment requires unwinding. An abort or a
native memory error can terminate the host.

## Per-rule contracts

Set bit 1 (value 2) in a rule's descriptor to require the separately checked
`whippy_contract_v1(index: u32) -> Contract` export. Older hosts reject the
required bit. The original four signatures remain unchanged. A legacy rule
uses file scope, schema 1, path and source inputs and no groups.

The loader checks every pack member before selection. The contract must agree
with the descriptor on rule ID and schema. It declares scope, required bits,
comma-separated input names and group IDs, and baseline eligibility.
File rules use schema 1. Crate, manifest and workspace declarations use
schema 2. Workspace declarations without bit 32 and unit declarations without bit 16
are inspectable only. File callbacks refuse all three scopes. File rules use the declared groups for source selectors. Baseline comparison is opt-in.

Run `python3 scripts/check-native-contract.py` for selection, negotiation and
incompatible library controls.

### Workspace callbacks

On Unix, select an explicit source inventory and declare schema 2,
scope `Workspace` and required bits 2 and 32 (34) in both exports.
The host sends JSON in `Request.facts`. Use `sources` for full scans or
`sources,facts.v1` for a join. Replace 1 with a positive decimal u32
when the fact format changes.

- `{"action":"full","sources":{"src/a.rs":"..."}}` supplies the sorted inventory.
- `{"action":"extract","version":1}` supplies one path and source in
  the ordinary request fields. Return one message containing
  `{"status":"ready","version":1,"data":[97]}` or `{"status":"cancelled"}`.
- `{"action":"join","version":1,"facts":{"src/a.rs":[97]}}` supplies
  all current paths and byte arrays. Full and join requests have empty
  path and source fields. Each diagnostic message contains JSON such as
  `{"path":"src/a.rs","start":0,"end":2,"message":"missing definition"}`.

All outer rows use zero offsets, no fix and an empty replacement.
Inner ranges are half-open UTF-8 byte ranges in an inventory file.
Whippy validates the entire batch before reporting any row. Missing or
incompatible facts and declined joins trigger a full scan. Cancellation,
invalid diagnostics or failed fallback leave explicit incomplete coverage.

The session caches facts by rule, version, relative path and content digest
up to 32,768 entries and 32 MiB of accounted data. A complete inventory
digest identifies the final result per rule. Callback limits are 16 MiB
of input, 1 MiB per output row and 16 MiB total output.
Build `whippy-fixture-join` in debug mode and run
`python3 scripts/check-native-join.py` with the release CLI.

### Crate and manifest callbacks

For schema 2, set required bits 2 and 16 in both the descriptor and
contract. Use exactly `path,source,graph` for manifest rules and
`path,source,graph,sources` for crate rules. The host calls the same
checked v1 entry with a different input contract. Older hosts reject the
required bit. File, auxiliary, inventory and syntax callbacks stay separate.

A manifest callback runs once per distinct member manifest and workspace
root manifest, including a virtual root. A crate callback runs once per
enabled Cargo target and mode. The path and source identify the manifest
or crate root. Byte ranges and replacements apply only to that anchor.
Cargo metadata runs offline and locked. Build scripts are source targets
and never execute.

The facts object contains `graph` with these fields.

- `path`, `package`, `target`, `mode` identify the callback. Manifest
  mode has empty package and target fields. Crate modes are `normal` and `test`.
- `manifests` maps workspace-relative paths to manifest text. `edges`
  contains sorted pairs of dependent and dependency member manifest paths.
  External dependencies are outside this graph.
- `features` maps member manifest paths to resolved feature names.
  `targets` lists the selected target roots, modes, packages, manifests,
  editions, kinds and host cfg descriptions. These describe Whippy's
  source traversal. Build-script-generated configuration remains unknown.

Only crate requests also include `sources`, a map of active physical
Rust source paths to text. Shared modules appear once per consuming
unit. The served cache includes the graph fingerprint and anchor identity.
Only crate keys include source contents. Changed-file scans, unavailable
graph inputs, missing sources and oversized requests produce a native
coverage gap. The facts limit is 16 MiB per callback.

Run `python3 scripts/check-native-units.py` with the debug
`whippy-fixture-units` library and release Whippy binary to check the
graph, ownership, callback counts and clean versus served results.

## Running a trusted file rule

Pass an absolute path with `--plugin-manifest` in CLI or `--serve` mode.
There is no automatic discovery. Keep both the manifest and each library
outside the inspected workspace. For example, replace the sample path and
digest below with an installed library and its lowercase SHA-256 digest.

```json
{
  "libraries": [{
    "path": "/opt/lints/libexample.so",
    "sha256": "<64 lowercase hexadecimal characters>",
    "rules": [{"id": "example::marker", "level": "warn", "options": ""}]
  }]
}
```

Only install trusted code with trusted native dependencies and loader search
paths. The digest covers the library itself. Use a protected installation and
temporary directory. The host maps a private copy of the verified bytes.
A served process pins the selected versions and options until restart.
Run `python3 scripts/check-native-branches.py` with the debug good and
other fixtures to verify path changes, branch switching and restart behavior.
Select multiple descriptors from a pack by listing them in its rules array.
Each ID must be unique. Levels are `allow`, `warn`, `deny` or `forbid`.

Schema 1 supplies source text and workspace-relative paths. Capability bit 0
provides JSON syntax facts. Each entry in `attributes` contains a simple
`path` (null for complex paths), token-tree `identifiers`, and half-open
`start` and `end` byte offsets. These describe written attributes before
conditional selection. File callbacks must be deterministic functions of their
inputs. Undeclared external reads and undeclared semantic queries remain
unsupported. Whippy reuses raw findings by rule, path, content and edition
within one session and applies source policy on each scan.

After building Whippy and the two synthetic libraries, run
`python3 scripts/check-native-lints.py`. The full gate builds these fixtures.

## Borrowed syntax queries

For file rules that need the parsed tree, set required bits 1 and 2 (value 6)
in both the descriptor and contract. Include `source,syntax` in the inputs.
Use `export_syntax_lints!` and `export_contract!` as in
`tools/lint-conformance/syntax`. The loader checks the additional Stabby
entry `whippy_scan_syntax_v1` before invoking the library.

Start at `SyntaxAccess.root`. Call `query` on the callback thread and follow
`first_child` and `next_sibling` in source order, including trivia. An index of
`u32::MAX` ends a chain. Read `kind_name()` and use `text(request.source.as_str())`
for the half-open UTF-8 byte range. Numeric parser discriminants and tree
pointers never cross the boundary.

Handles expire at callback return. Foreign or invalid handles invalidate
the result. Propagate unknown kinds as unsupported. Each invocation permits
128 distinct queries, including tokens. Repeated reads of the same handle
are free. Exceeding the limit reports a gap and skips caching the result.
This limit suits small fixtures and targeted visits. A full walk of a large
file will exceed it.

Run `python3 scripts/check-native-syntax.py` after building the release CLI
and the debug `whippy-fixture-syntax` library. Set `WHIPPY_PLUGIN_METRICS` to
a JSONL path to observe callbacks and host parses per scan.

## Batched semantic queries

File rules can opt into capability bit 6 alongside the contract and syntax
bits (mask 70). Declare the same mask in both descriptors and contracts,
select `source,syntax,semantic`, and use `export_semantic_plan!` to export
`whippy_plan_v1`. This mode excludes auxiliary inputs and inventory scans.

During planning, use `PlanAccess.syntax` to locate written expressions.
Call `ask` with their handles and `Query::Type` or `Query::Definition`.
Return `PlanResult::Submit` to schedule the batch. Returning
`PlanResult::Cancelled` discards that rule's requests and reports a gap.
The session reuses successful request lists for the same rule, source
content and edition. Planning sees only the rule index and syntax, so it
must be deterministic for those inputs. Cancelled or rejected plans are
retried on the next request. The cache holds up to 8,192 plans and
8 MiB of request payloads. No syntax handles or answers are stored in it.
Each scan callback receives fresh syntax handles.

With `WHIPPY_PLUGIN_METRICS` enabled, semantic plugins report
`planning_callbacks` separately from scan `callbacks`. A dependency
edit can require a new scan while leaving the request list valid.

Whippy combines identical requests within a file and compilation unit
with built-in queries. The `semantic_v1` array in the scan's JSON facts
contains each requested `ask` (span and want) and its typed `answer`.
Missing answers produce a coverage gap. The findings cache includes a
digest of the answers so a dependency edit can change the result even
when the file text stays identical.

Build `whippy-fixture-semantic` in debug mode and run
`python3 scripts/check-native-semantic.py` with a release CLI and worker.

## Opt-in source inventory

On Unix, a trusted manifest can select whole files for a syntax rule.
Add an `inventory` object to the selected rule, for example

```json
{
  "id": "example::structure",
  "level": "warn",
  "inventory": {
    "roots": ["src", "tools/src"],
    "exclude": ["src/generated"],
    "edition": "2024"
  }
}
```

Each root is a directory relative to the workspace. Use `.` for the
workspace itself. Exclusions match a path and its descendants. The host
refuses absolute paths, parent traversal and explicit symlink roots.
It skips symlinks encountered while walking. Inventory requires a syntax
contract and an explicit Rust edition. Other platforms reject the option.

With this option the rule visits each eligible `.rs` file once in relative
path order, including files outside the module graph. A file uses its
relative path as its identity. Its syntax root is the file handle for the
current callback. Use the same borrowed query API and expiry rules as for
module visits. The rule sees no sibling file contents. Inventory diagnostics
use mode `inventory`, the manifest level and empty Cargo context fields.

The daemon pins the manifest at startup and checks membership and bytes
on every request. Identical contents and edition share parse slots with
module traversal. Cached findings also require the same rule and path.
An unreadable file makes the inventory incomplete. Per selection, the
limits are 100,000 directory entries, depth 64, 4 MiB per file and 64 MiB
of source in total. Use narrow roots for large trees. To check mutations
and reuse, run `python3 scripts/check-inventory.py` with the same binaries
as the syntax controls.

## Declared file and directory inputs

On Unix, a trusted manifest can give a file rule read-only data from
workspace-relative paths. Set bit 8 alongside the contract bit 2 in
both descriptors and contracts. List `source,auxiliary` among the
inputs. The host requires an explicit selection for each such rule.

```json
{
  "id": "fixture_aux::policy",
  "level": "warn",
  "auxiliary": {"files": ["policy.txt"], "directories": ["rules"]}
}
```

Read `facts.auxiliary.files` as a map from declared paths to UTF-8 text.
Each entry in `facts.auxiliary.directories` contains sorted direct names
only. Membership includes symlink names without following their targets.
The host rejects symlinks along declared paths, parent traversal, missing
inputs, duplicates and invalid UTF-8. An unavailable snapshot makes the
scan incomplete. A rule that cannot find required data must return
`Status::Invalid`. Native code remains trusted and runs in-process.
The declarations constrain what the host supplies and tracks for caching.
They cannot sandbox a library that performs its own I/O.

Each scan rereads distinct selections. The host shares encoded tables by
content and includes that identity only in dependent verdict keys.
The limits are 64 components per path, 100,000 declarations and 100,000
direct names per selection, 4 MiB per file and 64 MiB of file contents
per selection. The host retains at most 128 encoded tables totaling
16 MiB, and limits the complete facts buffer to 16 MiB per invocation.
The optional metrics file reports newly encoded tables as
`auxiliary_tables` when this feature is selected.

Run `python3 scripts/check-native-auxiliary.py` with the release CLI
and debug `whippy-fixture-auxiliary` library. It compares fresh and
served reports, callback counts, unavailable inputs and recovery.

## Workspace locations

A full inventory rule can set capability 128 alongside 32 and 2 in both
the descriptor and contract. Use schema 2, workspace scope and the sole
input `sources`. Keep the ordinary v1 exports and add
`export_target_lints!(scan)`. The two extra checked symbols are
`whippy_scan_targets_v1` and `whippy_read_target_v1`.

The callback receives the full source map and a revision valid for that
call. File IDs are zero-based positions in ascending workspace-relative
path order. Return `Target::Span` with half-open UTF-8 byte offsets,
`Target::Whole` with a file ID, or `Target::Virtual` without a file.
Only a span may carry an edit. Related locations must be spans.
The location reader uses index zero for the primary and one through
`related` for additional locations. Text reads and release use the v1
batch handle. Releasing it expires all associated locations.

JSON emits `location_kind` and optional `related_spans` on these results.
Invalid locations, stale revisions and conflicting edits reject the entire
batch. Other rules continue. Successful batches share the native cache
budget and are reused only for the same rule and inventory content.

Build `cargo build --locked -p whippy-fixture-join` and run
`python3 scripts/check-native-targets.py` with a release CLI to compare
clean, repeated, edited and reversed scans.

## Optional comparison of native findings

The host exposes `Rule::baseline_key` and `Rule::baseline_decision` for
consumers that keep their own baseline. The CLI never suppresses a finding
by default. Keys use the rule ID, a caller-provided logical owner, the
subject kind, exact construct content and its occurrence among identical
constructs in source order. Use a stable package, target and logical item
name as the owner. Do not use a checkout path, byte offset or diagnostic
message as the owner. For a virtual finding supply a stable resource name.

Create an `identity::Index` from the saved and current keys. Suppress only
on `Decision::Suppress`. A protected rule always returns `Protected`.
Duplicate keys on either side, missing current entries and incompatible
versions cannot authorize suppression. An owner rename or construct edit
produces a new key. If stable ownership or occurrence order is unknown,
leave the finding visible.

File rules inherit their contract groups during source level resolution.
An outstanding expectation becomes a warning only when the host can
establish that the selected callbacks covered the file. Missing evidence,
incomplete module coverage and failed callbacks remain visible as gaps.
