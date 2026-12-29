use std::path::Path;

use ra_ap_syntax::{Edition, SourceFile, SyntaxError};
use rayon::prelude::*;
use thiserror::Error;

mod async_capture;
pub mod metrics;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct SyntaxKey {
    pub content: blake3::Hash,
    pub edition: Edition,
}

#[derive(Clone, Copy)]
pub struct Input<'a> {
    pub path: &'a Path,
    pub edition: Edition,
}

#[derive(Debug, Error)]
pub enum SourceError {
    #[error("syntax cache lock poisoned")]
    CachePoisoned,
    #[error("cannot read Rust source: {0}")]
    Read(#[source] std::io::Error),
    #[error("invalid Rust syntax: {first}")]
    Parse {
        first: SyntaxError,
        remaining: Vec<SyntaxError>,
        text: String,
    },
}

pub struct Parsed<'a> {
    pub key: SyntaxKey,
    pub text: &'a str,
    pub file: SourceFile,
}

/// Each result belongs to the input at the same position, including failures.
pub fn scan<T: Send>(
    inputs: &[Input<'_>],
    inspect: impl Fn(Parsed<'_>) -> T + Sync,
) -> Vec<Result<T, SourceError>> {
    read_batch(inputs, None, |key, text| parse(key, text, &inspect))
}

fn read_batch<T: Send>(
    inputs: &[Input<'_>],
    metrics: Option<&metrics::Counters>,
    process: impl Fn(SyntaxKey, String) -> Result<T, SourceError> + Sync,
) -> Vec<Result<T, SourceError>> {
    inputs
        .par_iter()
        .map(|input| {
            use std::sync::atomic::Ordering::Relaxed;
            let read = || -> Result<_, SourceError> {
                let text = std::fs::read_to_string(input.path).map_err(SourceError::Read)?;
                let key = SyntaxKey {
                    content: blake3::hash(text.as_bytes()),
                    edition: input.edition,
                };
                Ok((key, text))
            };
            let (key, text) = if let Some(metrics) = metrics {
                metrics.source_visits.fetch_add(1, Relaxed);
                let result = metrics::measure(&metrics.read_hash_ns, read);
                if result.is_ok() {
                    metrics.reads.fetch_add(1, Relaxed);
                }
                result
            } else {
                read()
            }?;
            process(key, text)
        })
        .collect()
}

fn parse<T>(
    key: SyntaxKey,
    text: String,
    inspect: impl FnOnce(Parsed<'_>) -> T,
) -> Result<T, SourceError> {
    let parsed = SourceFile::parse(&text, key.edition);
    let errors = parsed.errors();
    if !errors.is_empty()
        && let Some(recovered) = async_capture::recover(&text, key.edition, &parsed)
    {
        return Ok(inspect(Parsed {
            key,
            text: &text,
            file: recovered.tree(),
        }));
    }
    let mut errors = errors.into_iter();
    if let Some(first) = errors.next() {
        return Err(SourceError::Parse {
            first,
            remaining: errors.collect(),
            text,
        });
    }
    Ok(inspect(Parsed {
        key,
        text: &text,
        file: parsed.tree(),
    }))
}

#[cfg(test)]
#[path = "tests/scan.rs"]
mod tests;

pub mod cache;
