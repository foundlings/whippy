//! Phase measurements on standard error, only when `WHIPPY_TRACE` is set.
use std::{
    collections::BTreeMap,
    io::Write,
    process::Command,
    sync::{Mutex, OnceLock},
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

/// Adds the time one question took. The first to need a body pays its
/// inference, so shares depend on the order of the questions.
pub fn step<T>(step: Step, answer: impl FnOnce() -> T) -> T {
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
