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
4. `whippy_release_v1` destroys the plugin-owned batch, including empty batches.
   Read and release on the scanning thread. One active batch per thread per
   library is supported. Release on every exit path. Discard partial output
   after any error. A second release or post-release read returns Expired.

Run `python3 scripts/check-lint-abi.py` after fetching dependencies. It builds
two cdylibs separately, checks their digests across two host builds, compares a
multibyte span and replacement, and checks rejection, panic containment, busy
state, release and expiry. Panic containment requires unwinding. An abort or a
native memory error can terminate the host.
