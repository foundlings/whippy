//! Phase measurements on standard error, only when `WHIPPY_TRACE` is set.
use std::{
    collections::BTreeMap,
    io::Write,
    process::Command,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
use whippy_evidence::Want;

/// Reports the process's CPU time and resident size at the end of a phase.
pub fn phase(start: Instant, name: &str) {
    if !enabled() {
        return;
    }
    let usage = Command::new("ps")
        .args(["-o", "time=,rss=", "-p", &std::process::id().to_string()])
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned());
    // A trace that cannot be written must not fail the scan it describes.
    #[expect(
        clippy::let_underscore_must_use,
        reason = "standard error is the last channel there is"
    )]
    let _ = writeln!(
        std::io::stderr(),
        "trace {name}: wall {:.1}s, ps cpu and rss KiB {usage:?}",
        start.elapsed().as_secs_f64()
    );
}

fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("WHIPPY_TRACE").is_some())
}

/// What the worker spends its time on.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Step {
    /// Aggregate workspace lookup and source validation.
    Source,
    /// Resolve the requested path to one local module.
    ModuleLookup,
    /// Select the source edition from the owning crate.
    EditionSelection,
    /// Parse the source and validate its digest and syntax.
    ParseValidation,
    /// Resolving the configured paths for its crate.
    Paths,
    Question(Want),
}

static ASKED: Mutex<BTreeMap<Step, (u64, Duration)>> = Mutex::new(BTreeMap::new());

static LOADS: AtomicUsize = AtomicUsize::new(0);
static EXECUTED: AtomicUsize = AtomicUsize::new(0);

pub fn metrics() -> bool {
    static METRICS: OnceLock<bool> = OnceLock::new();
    *METRICS.get_or_init(|| std::env::var_os("WHIPPY_METRICS").is_some_and(|value| value == "1"))
}

pub fn source_load() {
    if metrics() {
        LOADS.fetch_add(1, Ordering::Relaxed);
    }
}

/// The serial worker has joined its answer threads before draining these counts.
pub fn take_counts() -> (usize, usize) {
    (
        LOADS.swap(0, Ordering::Relaxed),
        EXECUTED.swap(0, Ordering::Relaxed),
    )
}

pub fn reset_times() -> std::io::Result<()> {
    if enabled() {
        ASKED
            .lock()
            .map_err(|error| std::io::Error::other(error.to_string()))?
            .clear();
    }
    Ok(())
}

/// Adds the time one question took. The first to need a body pays its
/// inference, so shares depend on the order of the questions.
pub fn step<T>(step: Step, answer: impl FnOnce() -> T) -> T {
    if matches!(step, Step::Question(_)) && metrics() {
        EXECUTED.fetch_add(1, Ordering::Relaxed);
    }
    if !enabled() {
        return answer();
    }
    let start = Instant::now();
    let result = answer();
    if let Ok(mut asked) = ASKED.lock() {
        let (count, time) = asked.entry(step).or_default();
        *count = count.saturating_add(1);
        *time = time.saturating_add(start.elapsed());
    }
    result
}

/// Where the time went so far, summed over the threads.
pub fn questions() {
    let Ok(asked) = ASKED.lock() else {
        return;
    };
    for (step, (count, time)) in asked.iter() {
        // A trace that cannot be written must not fail the scan it describes.
        #[expect(
            clippy::let_underscore_must_use,
            reason = "standard error is the last channel there is"
        )]
        let _ = writeln!(
            std::io::stderr(),
            "trace {step:?}: {count} in {:.1}s",
            time.as_secs_f64()
        );
    }
}

/// Count submitted questions at the response-cache boundary. A miss does not
/// imply that every corresponding rust-analyzer inference ran.
pub struct SemanticBatch {
    mode: whippy_evidence::Mode,
    access: &'static str,
    packages: usize,
    queries: usize,
    questions: usize,
    reused: usize,
}

impl SemanticBatch {
    pub(crate) fn emit(self, write: crate::reuse::WriteOutcome) -> std::io::Result<()> {
        let data = serde_json::json!({
            "mode": self.mode, "access": self.access, "packages": self.packages,
            "queries": self.queries, "questions": self.questions, "reused": self.reused,
            "write": write.as_str(),
        });
        writeln!(std::io::stderr().lock(), "whippy.semantic.v1 {data}")
    }
}

pub fn semantic_batch(
    mode: whippy_evidence::Mode,
    lookup: &crate::reply_cache::Lookup,
    packages: &BTreeMap<&str, crate::parallel::Group<'_>>,
    submitted: &[whippy_evidence::Query],
) -> Option<SemanticBatch> {
    use crate::reply_cache::Lookup;
    if !metrics() {
        return None;
    }
    let queries = packages.values().map(Vec::len).sum::<usize>();
    let questions = packages
        .values()
        .flatten()
        .map(|(_, query)| query.asks.len())
        .sum::<usize>();
    let (access, reused) = match lookup {
        Lookup::Hit(_) => ("hit", questions),
        Lookup::Partial(hits) => (
            "partial",
            hits.iter()
                .filter_map(|(index, _)| submitted.get(*index))
                .map(|query| query.asks.len())
                .sum(),
        ),
        Lookup::Disabled => ("disabled", 0),
        Lookup::Miss => ("miss", 0),
        Lookup::ReadError => ("read_error", 0),
    };
    Some(SemanticBatch {
        mode,
        access,
        packages: packages.len(),
        queries,
        questions,
        reused,
    })
}
