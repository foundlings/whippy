use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use std::sync::atomic::{AtomicUsize, Ordering};
use once_cell::sync::OnceCell;
use crate::{
    Input, Parsed, SourceError, SyntaxKey,
    metrics::{self, Counters, SourceMetrics},
};

type Slot<T> = Arc<OnceCell<Arc<T>>>;

/// Only syntax-derived facts belong here.
/// A fixed non-capturing extractor keeps path and policy decisions at the call site.
pub struct FactCache<T> {
    parses: AtomicUsize,
    metrics: Option<Counters>,
    previous: HashMap<SyntaxKey, Slot<T>>,
    slots: Mutex<HashMap<SyntaxKey, Slot<T>>>,
    extract: fn(&Parsed<'_>) -> T,
}

impl<T: Send + Sync> FactCache<T> {
    #[must_use]
    pub fn new(extract: fn(&Parsed<'_>) -> T) -> Self {
        Self {
            extract,
            parses: AtomicUsize::new(0),
            metrics: None,
            slots: Mutex::default(),
            previous: HashMap::new(),
        }
    }

    /// Rotate only between complete traversals, never between module batches.
    pub fn advance(&mut self) -> Result<(), SourceError> {
        let slots = self
            .slots
            .get_mut()
            .map_err(|_poison| SourceError::CachePoisoned)?;
        *self.parses.get_mut() = 0;
        self.previous = std::mem::take(slots);
        Ok(())
    }

    #[must_use]
    pub fn parses(&self) -> usize {
        self.parses.load(Ordering::Relaxed)
    }

    pub fn begin_metrics(&mut self) {
        self.metrics = Some(Counters::default());
    }

    pub fn end_metrics(&mut self) -> Option<SourceMetrics> {
        self.metrics.take().map(|metrics| metrics.snapshot())
    }

    pub fn measure_traversal<R>(&self, traverse: impl FnOnce(&Self) -> R) -> R {
        if let Some(metrics) = &self.metrics {
            metrics::measure(&metrics.traversal_ns, || traverse(self))
        } else {
            traverse(self)
        }
    }

    pub fn scan(&self, inputs: &[Input<'_>]) -> Vec<Result<Arc<T>, SourceError>> {
        crate::read_batch(inputs, self.metrics.as_ref(), |key, text| {
            self.cached(key, text)
        })
    }

    /// Share the active parse slot without reopening an approved inventory file.
    pub fn snapshot(
        &self,
        edition: ra_ap_syntax::Edition,
        text: String,
    ) -> Result<Arc<T>, SourceError> {
        let key = SyntaxKey {
            content: blake3::hash(text.as_bytes()),
            edition,
        };
        self.cached(key, text)
    }

    fn cached(&self, key: SyntaxKey, text: String) -> Result<Arc<T>, SourceError> {
        // Release the map lock before parsing. Only identical inputs wait on each other.
        let slot = {
            let mut slots = self
                .slots
                .lock()
                .map_err(|_poison| SourceError::CachePoisoned)?;
            Arc::clone(
                slots
                    .entry(key)
                    .or_insert_with(|| match self.previous.get(&key) {
                        Some(previous) => Arc::clone(previous),
                        None => Arc::default(),
                    }),
            )
        };
        let mut attempted = false;
        let result = slot.get_or_try_init(|| {
            attempted = true;
            self.parses.fetch_add(1, Ordering::Relaxed);
            if let Some(metrics) = &self.metrics {
                metrics.parse_attempts.fetch_add(1, Ordering::Relaxed);
                let start = std::time::Instant::now();
                let mut parsed_ok = false;
                let result = crate::parse(key, text, |parsed| {
                    parsed_ok = true;
                    metrics
                        .parse_ns
                        .fetch_add(metrics::nanoseconds(start.elapsed()), Ordering::Relaxed);
                    metrics.fact_extractions.fetch_add(1, Ordering::Relaxed);
                    metrics::measure(&metrics.fact_extraction_ns, || (self.extract)(&parsed))
                });
                if !parsed_ok {
                    metrics
                        .parse_ns
                        .fetch_add(metrics::nanoseconds(start.elapsed()), Ordering::Relaxed);
                }
                result.map(Arc::new)
            } else {
                crate::parse(key, text, |parsed| (self.extract)(&parsed)).map(Arc::new)
            }
        });
        if let Some(metrics) = &self.metrics
            && result.is_ok()
            && !attempted
        {
            metrics.cache_hits.fetch_add(1, Ordering::Relaxed);
        }
        result.map(Arc::clone)
    }
}

#[cfg(test)]
#[path = "tests/cache.rs"]
mod tests;
