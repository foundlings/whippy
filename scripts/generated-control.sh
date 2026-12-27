#!/bin/sh
# A synthetic reference build runs only after the no-build observations.
set -eu
export CARGO_NET_OFFLINE=true
export RAYON_NUM_THREADS=4
root=$(mktemp -d scratch/generated.XXXXXX)
mkdir -p "$root/src" "$root/derive/src"
cat > "$root/Cargo.toml" <<'TOML'
[workspace]
members = ["derive"]
resolver = "3"
[package]
name = "generated-control"
version = "0.1.0"
edition = "2024"
[dependencies]
control-derive = { path = "derive" }
TOML
cat > "$root/derive/Cargo.toml" <<'TOML'
[package]
name = "control-derive"
version = "0.1.0"
edition = "2024"
[lib]
proc-macro = true
TOML
cat > "$root/derive/src/lib.rs" <<'RUST'
#![allow(clippy::expect_used, reason = "test fixture with literal Rust tokens")]
use proc_macro::TokenStream;
#[proc_macro_derive(Extra)]
pub fn extra(_: TokenStream) -> TokenStream {
    "impl Record { fn derived(&self) {} }".parse().expect("valid control impl")
}
RUST
cat > "$root/build.rs" <<'RUST'
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR")?);
    std::fs::write(out.join("methods.rs"), "impl Record { fn generated(&self) {} }")?;
    Ok(())
}
RUST
cat > "$root/src/lib.rs" <<'RUST'
#[derive(control_derive::Extra)]
pub struct Record;
impl Record { fn handwritten(&self) {} }
include!(concat!(env!("OUT_DIR"), "/methods.rs"));
pub fn use_all(record: Record) {
    record.handwritten();
    record.derived();
    record.generated();
}
RUST
target/release/whippy-probe "$root" > "$root/observations"
cat "$root/observations"
rg -q 'Record::handwritten' "$root/observations"
if rg 'Record::(generated|derived)' "$root/observations"; then
    echo 'Generated definitions visible. Reassess the documented limitation.' >&2
    exit 1
fi
test ! -d "$root/target/debug/build"
cargo check --offline --manifest-path "$root/Cargo.toml" --target-dir "$root/reference"
