# whippy-discovery

Workspace discovery uses offline metadata without dependencies to enumerate declared targets. Resolution uses locked offline metadata to filter workspace members and required features. The typed workspace feature selection distinguishes Cargo defaults from `--no-default-features`; each resolved graph cache slot is isolated by selection. Missing or stale lockfiles surface as Cargo errors in resolved mode. The feature set is Cargo's aggregate per package. It cannot distinguish per-unit feature splits. Run `cargo test -p whippy-discovery -- --test-threads=1`.
