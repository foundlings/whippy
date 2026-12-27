# Plan

1. Verify standalone fixtures and the issue mirror.
2. Extend changed-file selection to unchanged consumers, keeping the many-to-many links between files, targets, dependencies and lint policies. Nearest-directory ownership alone misses consumers. Use explicit evidence and preserve separate per-visit decisions.
3. Add wildcard enum, field completeness and expectation checks. Compare against Clippy and rustc.
4. Reduce UI misses without new extras. Bound cache storage and measure reuse.
