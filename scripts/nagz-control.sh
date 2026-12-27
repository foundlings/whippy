#!/bin/sh
set -eu
mkdir -p scratch
case_dir=$(mktemp -d scratch/nagz-control.XXXXXX)
mkdir "$case_dir/src"
cat > "$case_dir/Cargo.toml" <<'MANIFEST'
[package]
name = "control"
version = "0.1.0"
edition = "2024"
[lints.clippy]
todo = "deny"
unwrap_used = "deny"
MANIFEST
cat > "$case_dir/src/lib.rs" <<'RUST'
pub fn direct() { todo!() }
macro_rules! later { () => { todo!() } }
pub fn indirect() { later!() }
pub fn take(x: Option<u8>) -> u8 { x.unwrap() }
RUST
result=0
"$1" "$case_dir" --threads 1 > "$case_dir/report" 2>&1 || result=$?
cat "$case_dir/report"
test "$result" = 1
rg -q 'src/lib.rs:1:19' "$case_dir/report"
rg -q 'src/lib.rs:4:36' "$case_dir/report"
rg -q 'findings=2 ' "$case_dir/report"
