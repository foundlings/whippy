//! Turns the questions of all files into one worker conversation.
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};
use serde::Serialize;
use whippy_evidence::{Answer, Ask, Facts, Query, Response, Targets, Unit};
use crate::{diagnostic::SetupError, policy::Gap};

#[derive(Clone, Copy)]
pub enum Mode {
    Automatic,
    Observe,
}

#[derive(Default)]
pub struct Observations(BTreeMap<PathBuf, BTreeMap<Unit, Facts>>);

impl Observations {
    pub(crate) fn get(&self, path: &Path, unit: &Unit) -> Option<&Facts> {
        self.0.get(path)?.get(unit)
    }

    /// Keep the existing path-keyed observation report, with normal mode first.
    pub(crate) fn into_path_report(self) -> BTreeMap<PathBuf, Vec<whippy_evidence::Fact>> {
        self.0
            .into_iter()
            .map(|(path, units)| {
                let mut units: Vec<_> = units.into_iter().collect();
                units.sort_by_key(|(unit, _)| unit.mode);
                let mut reported = BTreeMap::new();
                for (_, facts) in units {
                    for fact in facts.into_vec() {
                        reported.entry(fact.ask).or_insert(fact);
                    }
                }
                (path, reported.into_values().collect())
            })
            .collect()
    }
}

/// How many asked invocations had to be expanded.
#[derive(Clone, Copy, Default, Serialize)]
pub struct Expansions {
    pub expanded: usize,
    pub cannot_reach_a_rule: usize,
}

impl Expansions {
    fn count(&mut self, answer: &Answer) {
        let Answer::Expansion(expansion) = answer else {
            return;
        };
        let count = if expansion.pruned {
            &mut self.cannot_reach_a_rule
        } else {
            &mut self.expanded
        };
        *count = count.saturating_add(1);
    }
}

/// One compilation's questions about one file.
pub struct Demand<'a> {
    pub file: &'a Path,
    pub key: whippy_source::SyntaxKey,
    pub unit: Unit,
    pub member: Option<&'a str>,
    pub targets: Targets,
    pub asks: Vec<Ask>,
}

/// Deduplicate only within an identical compilation unit.
fn plan<'a>(
    root: &Path,
    demands: impl Iterator<Item = Demand<'a>>,
    members: &mut BTreeSet<&'a str>,
) -> Result<Vec<Query>, SetupError> {
    type Pending = BTreeMap<Unit, (Targets, BTreeSet<Ask>)>;
    let mut files = BTreeMap::<PathBuf, (blake3::Hash, Pending)>::new();
    for demand in demands {
        members.extend(demand.member);
        let path = match demand.file.strip_prefix(root) {
            Ok(relative) => relative,
            Err(_outside) => demand.file,
        };
        let (digest, units) = files
            .entry(path.to_owned())
            .or_insert_with(|| (demand.key.content, BTreeMap::new()));
        if *digest != demand.key.content {
            return Err(SetupError::SourceChanged(path.to_owned()));
        }
        let (targets, asks) = units.entry(demand.unit).or_default();
        targets.names.extend(demand.targets.names);
        targets.invoked.extend(demand.targets.invoked);
        targets.listed.extend(demand.targets.listed);
        targets.unwraps |= demand.targets.unwraps;
        targets.template_casts |= demand.targets.template_casts;
        targets.template_fields |= demand.targets.template_fields;
        targets.literal_macros.extend(demand.targets.literal_macros);
        targets.template_arithmetic |= demand.targets.template_arithmetic;
        asks.extend(demand.asks);
    }
    let mut queries = Vec::new();
    for (path, (digest, units)) in files {
        queries.extend(units.into_iter().map(|(unit, (targets, asks))| Query {
            unit,
            path: path.clone(),
            digest,
            targets,
            asks: asks.into_iter().collect(),
        }));
    }
    queries.sort_by(|a, b| (a.unit.mode, &a.path, &a.unit).cmp(&(b.unit.mode, &b.path, &b.unit)));
    Ok(queries)
}

pub struct Session {
    graph: whippy_discovery::cache::GraphCache,
    worker: whippy_evidence_client::Session,
}

impl Session {
    pub fn new() -> Self {
        Self {
            graph: crate::graph_cache(),
            worker: whippy_evidence_client::Session::default(),
        }
    }

    pub fn finish(&mut self) -> Result<(), whippy_evidence_client::Error> {
        self.worker.finish()
    }
}

pub fn collect<'a>(
    root: &Path,
    features: whippy_evidence::WorkspaceFeatures,
    mode: Mode,
    demands: impl Iterator<Item = Demand<'a>>,
    session: Option<&mut Session>,
    gaps: &mut BTreeSet<Gap>,
) -> Result<(Observations, Expansions), SetupError> {
    let mut members = BTreeSet::new();
    let queries = plan(root, demands, &mut members)?;
    if queries.is_empty() {
        return Ok((Observations::default(), Expansions::default()));
    }
    let executable = std::env::current_exe()
        .map_err(SetupError::Executable)?
        .with_file_name(format!("whippy-worker{}", std::env::consts::EXE_SUFFIX));
    if matches!(mode, Mode::Automatic)
        && !executable.try_exists().map_err(SetupError::Executable)?
    {
        gaps.insert(Gap::WorkerMissing);
        return Ok((Observations::default(), Expansions::default()));
    }
    let mut temporary;
    let (cache, worker) = match session {
        Some(session) => (&mut session.graph, Some(&mut session.worker)),
        None => {
            temporary = crate::graph_cache();
            (&mut temporary, None)
        },
    };
    let resolved = cache.resolve_with_features(root, features)?;
    if let Some(error) = cache.take_unstored() {
        gaps.insert(Gap::GraphNotStored {
            reason: error.to_string(),
        });
    }
    let data =
        serde_json::to_vec(resolved.as_ref()).map_err(whippy_evidence_client::Error::Json)?;
    let answer_dir = whippy_discovery::store::user_directory().unwrap_or_default();
    let launch = whippy_evidence_client::Launch {
        executable: &executable,
        root,
        answer_dir: &answer_dir,
    };
    let replies = match worker {
        Some(worker) => worker.observe(&launch, &members, &data, &queries)?,
        None => whippy_evidence_client::observe_resolved(
            launch.command().arg("--graph").args(&members),
            &queries,
            &data,
        )?,
    };
    let mut observations = Observations::default();
    let mut expansions = Expansions::default();
    for (query, reply) in queries.into_iter().zip(replies) {
        match reply {
            Response::Facts { facts } => {
                for fact in &facts {
                    expansions.count(&fact.answer);
                    if let Answer::Unavailable(reason) = fact.answer {
                        gaps.insert(Gap::Unanswered {
                            path: query.path.clone(),
                            reason,
                        });
                    }
                }
                observations
                    .0
                    .entry(query.path)
                    .or_default()
                    .insert(query.unit, facts.into_iter().collect());
            },
            Response::Unavailable { gap } => {
                gaps.insert(Gap::Unavailable {
                    path: query.path,
                    reason: gap,
                });
            },
        }
    }
    Ok((observations, expansions))
}
