//! Turns the questions of all files into one worker conversation.
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    process::Command,
};
use serde::Serialize;
use whippy_evidence::{Answer, Ask, Fact, Facts, Query, Response, Targets, Unit};
use crate::{diagnostic::SetupError, policy::Gap};

#[derive(Clone, Copy)]
pub enum Mode {
    Automatic,
    Observe,
}

pub type Observations = BTreeMap<PathBuf, Facts>;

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

/// Every question is asked once, in the normal compilation where one has it.
fn plan<'a>(
    root: &Path,
    demands: impl Iterator<Item = Demand<'a>>,
    members: &mut BTreeSet<&'a str>,
) -> Result<Vec<Query>, SetupError> {
    let mut files = BTreeMap::<PathBuf, (blake3::Hash, Targets, BTreeMap<Ask, Unit>)>::new();
    for demand in demands {
        members.extend(demand.member);
        let path = match demand.file.strip_prefix(root) {
            Ok(relative) => relative,
            Err(_outside) => demand.file,
        };
        let (digest, targets, asks) = files
            .entry(path.to_owned())
            .or_insert_with(|| (demand.key.content, Targets::default(), BTreeMap::new()));
        targets.names.extend(demand.targets.names.iter().cloned());
        targets
            .invoked
            .extend(demand.targets.invoked.iter().cloned());
        targets.unwraps |= demand.targets.unwraps;
        targets.template_casts |= demand.targets.template_casts;
        targets.template_fields |= demand.targets.template_fields;
        targets.listed.extend(demand.targets.listed.iter().cloned());
        if *digest != demand.key.content {
            return Err(SetupError::SourceChanged(path.to_owned()));
        }
        for ask in demand.asks {
            let unit = asks.entry(ask).or_insert_with(|| demand.unit.clone());
            if demand.unit.mode < unit.mode {
                unit.clone_from(&demand.unit);
            }
        }
    }
    let mut queries = BTreeMap::<(whippy_evidence::Mode, PathBuf, Unit), Query>::new();
    for (path, (digest, targets, asks)) in files {
        for (ask, unit) in asks {
            queries
                .entry((unit.mode, path.clone(), unit.clone()))
                .or_insert_with(|| Query {
                    unit,
                    path: path.clone(),
                    digest,
                    targets: targets.clone(),
                    asks: Vec::new(),
                })
                .asks
                .push(ask);
        }
    }
    Ok(queries.into_values().collect())
}

pub fn collect<'a>(
    root: &Path,
    mode: Mode,
    demands: impl Iterator<Item = Demand<'a>>,
    graph: Option<&mut whippy_discovery::cache::GraphCache>,
    gaps: &mut BTreeSet<Gap>,
) -> Result<(Observations, Expansions), SetupError> {
    let mut members = BTreeSet::new();
    let queries = plan(root, demands, &mut members)?;
    if queries.is_empty() {
        return Ok((BTreeMap::new(), Expansions::default()));
    }
    let executable = std::env::current_exe()
        .map_err(SetupError::Executable)?
        .with_file_name(format!("whippy-worker{}", std::env::consts::EXE_SUFFIX));
    if matches!(mode, Mode::Automatic)
        && !executable.try_exists().map_err(SetupError::Executable)?
    {
        gaps.insert(Gap::WorkerMissing);
        return Ok((BTreeMap::new(), Expansions::default()));
    }
    let mut temporary = crate::graph_cache();
    let cache = graph.unwrap_or(&mut temporary);
    let resolved = cache.resolve(root)?;
    if let Some(error) = cache.take_unstored() {
        gaps.insert(Gap::GraphNotStored {
            reason: error.to_string(),
        });
    }
    let data =
        serde_json::to_vec(resolved.as_ref()).map_err(whippy_evidence_client::Error::Json)?;
    let replies = whippy_evidence_client::observe_resolved(
        Command::new(&executable)
            .env(
                "WHIPPY_ANSWER_DIR",
                whippy_discovery::store::user_directory().unwrap_or_default(),
            )
            .arg(root)
            .arg("--graph")
            .args(&members),
        &queries,
        &data,
    )?;
    let mut answered = BTreeMap::<PathBuf, Vec<Fact>>::new();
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
                answered.entry(query.path).or_default().extend(facts);
            },
            Response::Unavailable { gap } => {
                gaps.insert(Gap::Unavailable {
                    path: query.path,
                    reason: gap,
                });
            },
        }
    }
    let observations = answered
        .into_iter()
        .map(|(path, facts)| (path, facts.into_iter().collect()))
        .collect();
    Ok((observations, expansions))
}
