//! Optional counters for one scanner action, shared by file-reading workers.
use std::{
    sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed},
    time::{Duration, Instant},
};

#[derive(Default)]
pub(crate) struct Counters {
    pub(crate) traversal_ns: AtomicU64,
    pub(crate) source_visits: AtomicUsize,
    pub(crate) reads: AtomicUsize,
    pub(crate) parse_attempts: AtomicUsize,
    pub(crate) fact_extractions: AtomicUsize,
    pub(crate) cache_hits: AtomicUsize,
    pub(crate) read_hash_ns: AtomicU64,
    pub(crate) parse_ns: AtomicU64,
    pub(crate) fact_extraction_ns: AtomicU64,
}

/// Per-action source counts and elapsed time summed across parallel tasks.
pub struct SourceMetrics {
    pub traversal_ns: u64,
    pub source_visits: usize,
    pub reads: usize,
    pub parse_attempts: usize,
    pub fact_extractions: usize,
    pub cache_hits: usize,
    pub read_hash_ns: u64,
    pub parse_ns: u64,
    pub fact_extraction_ns: u64,
}

impl Counters {
    pub(crate) fn snapshot(&self) -> SourceMetrics {
        SourceMetrics {
            traversal_ns: self.traversal_ns.load(Relaxed),
            source_visits: self.source_visits.load(Relaxed),
            reads: self.reads.load(Relaxed),
            parse_attempts: self.parse_attempts.load(Relaxed),
            fact_extractions: self.fact_extractions.load(Relaxed),
            cache_hits: self.cache_hits.load(Relaxed),
            read_hash_ns: self.read_hash_ns.load(Relaxed),
            parse_ns: self.parse_ns.load(Relaxed),
            fact_extraction_ns: self.fact_extraction_ns.load(Relaxed),
        }
    }
}

/// Use u64 in transport records and saturate beyond the representable interval.
#[must_use]
pub fn nanoseconds(elapsed: Duration) -> u64 {
    elapsed
        .as_secs()
        .saturating_mul(1_000_000_000)
        .saturating_add(u64::from(elapsed.subsec_nanos()))
}

pub(crate) fn measure<T>(total: &AtomicU64, run: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = run();
    total.fetch_add(nanoseconds(start.elapsed()), Relaxed);
    result
}
