//! Opt-in scanner-side traversal metrics on stderr.
use std::io::{self, Write};

use whippy_modules::{Extract, Session};

pub(crate) fn start<F: Extract>(session: &mut Session<F>) {
    if std::env::var_os("WHIPPY_METRICS").is_some_and(|value| value == "1") {
        session.begin_metrics();
    }
}

pub(crate) fn emit<F: Extract>(session: &mut Session<F>) -> io::Result<()> {
    let Some(source) = session.end_metrics() else {
        return Ok(());
    };
    let line = serde_json::json!({
        "traversal_ns": source.traversal_ns,
        "source_visits": source.source_visits,
        "reads": source.reads,
        "parse_attempts": source.parse_attempts,
        "fact_extractions": source.fact_extractions,
        "cache_hits": source.cache_hits,
        "read_hash_ns": source.read_hash_ns,
        "parse_ns": source.parse_ns,
        "fact_extraction_ns": source.fact_extraction_ns,
    });
    writeln!(io::stderr().lock(), "whippy.scanner.v1 {line}")
}
