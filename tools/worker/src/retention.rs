//! Admission applies between requests. A scan can itself exceed the RSS budget.
use std::{io::Write, process::Command};
use blake3::Hash;
use crate::{revision::State, snapshot::Snapshot, trace};

pub struct Limits {
    scans: u32,
    rss_kib: u64,
}

fn setting(key: &str, default: u32) -> anyhow::Result<u32> {
    match std::env::var(key) {
        Ok(text) => Ok(text.parse()?),
        Err(std::env::VarError::NotPresent) => Ok(default),
        Err(error) => Err(error.into()),
    }
}

impl Limits {
    pub fn read() -> anyhow::Result<Self> {
        Ok(Self {
            scans: setting("WHIPPY_SESSION_SCANS", 32)?,
            rss_kib: u64::from(setting("WHIPPY_SESSION_RSS_MIB", 2048)?).saturating_mul(1024),
        })
    }
}

fn resident_kib() -> anyhow::Result<u64> {
    let result = Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()?;
    anyhow::ensure!(result.status.success(), "ps failed with {}", result.status);
    let rss = std::str::from_utf8(&result.stdout)?.trim().parse()?;
    anyhow::ensure!(rss > 0, "invalid worker resident size");
    Ok(rss)
}

enum Admission {
    Kept,
    ScanLimit,
    RssLimit,
    Unknown,
}

impl Admission {
    fn name(&self) -> &'static str {
        match self {
            Self::Kept => "kept",
            Self::ScanLimit => "scan_limit",
            Self::RssLimit => "rss_limit",
            Self::Unknown => "rss_unavailable",
        }
    }
}

pub struct Revision {
    pub snapshot: Snapshot,
    project: Hash,
    age: u32,
    state: State,
}

impl Revision {
    pub fn load(
        previous: Option<Self>,
        fresh: Snapshot,
        graph: &[u8],
        members: &[String],
    ) -> anyhow::Result<Self> {
        let mut hash = blake3::Hasher::new();
        crate::reuse::part(&mut hash, graph);
        serde_json::to_writer(&mut hash, members)?;
        let project = hash.finalize();
        let (snapshot, state, age) = match previous {
            None => (fresh, State::Cold, 1),
            Some(old) if old.project != project => (fresh, State::ProjectChanged, 1),
            Some(mut old) => {
                let state = old.snapshot.refresh(fresh);
                let age = match state {
                    State::Reused { .. } => old.age.saturating_add(1),
                    State::Cold | State::ProjectChanged | State::FilesChanged => 1,
                };
                (old.snapshot, state, age)
            },
        };
        Ok(Self {
            snapshot,
            project,
            age,
            state,
        })
    }

    pub fn retain(self, limits: &Limits, sequence: u64) -> anyhow::Result<Option<Self>> {
        let (rss, decision) = match resident_kib() {
            Ok(n) if n > limits.rss_kib => (Some(n), Admission::RssLimit),
            Ok(n) if self.age >= limits.scans => (Some(n), Admission::ScanLimit),
            Ok(n) => (Some(n), Admission::Kept),
            Err(error) => {
                writeln!(
                    std::io::stderr(),
                    "discarding worker database, RSS unknown: {error}"
                )?;
                (None, Admission::Unknown)
            },
        };
        if trace::metrics() {
            let (loads, executed) = trace::take_counts();
            let row = serde_json::json!({
                "sequence": sequence,
                "database": format!("{:?}", self.snapshot.database()),
                "state": self.state.name(),
                "edits": self.state.edits(),
                "source_loads": loads,
                "executed_questions": executed,
                "rss_kib": rss,
                "retention": decision.name(),
            });
            writeln!(std::io::stderr().lock(), "whippy.snapshot.v1 {row}")?;
        }
        Ok(match decision {
            Admission::Kept => Some(self),
            Admission::ScanLimit | Admission::RssLimit | Admission::Unknown => None,
        })
    }
}
