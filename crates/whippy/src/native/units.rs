//! Immutable Cargo snapshots for opt-in native rules. No callback receives live Cargo handles.
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    io::Read,
    path::Path,
    rc::Rc,
};
use serde::Serialize;
use whippy_evidence::WorkspaceFeatures;
use whippy_lint_api::{Finding, Scope};
use whippy_lint_host::Level;
use whippy_modules::{Activation, Visit};
use whippy_targets::{Mode, Unit};
use crate::{
    diagnostic::{Code, Diagnostic, Severity},
    facts::File,
    policy::Gap,
};
use super::{CacheKey, Native, output::diagnostic};

pub(crate) struct Inputs<'a> {
    pub root: &'a Path,
    pub features: WorkspaceFeatures,
    pub units: &'a [Unit<'a>],
    pub visits: &'a [Visit<'a, Unit<'a>, File>],
    pub partial: bool,
}

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("unit callbacks require a complete workspace scan")]
    Partial,
    #[error("missing or unwatchable workspace graph input")]
    Graph,
    #[error("missing crate source or invalid workspace-relative path")]
    Source,
    #[error("unit callback input exceeds the size limit")]
    Size,
    #[error(transparent)]
    Discovery(#[from] whippy_discovery::DiscoveryError),
    #[error(transparent)]
    Read(#[from] std::io::Error),
    #[error(transparent)]
    Encode(#[from] serde_json::Error),
    #[error(transparent)]
    Library(#[from] whippy_lint_host::Error),
}

fn relative<'a>(root: &Path, path: &'a Path) -> Result<&'a str, Error> {
    path.strip_prefix(root)
        .map_err(|_| Error::Source)?
        .to_str()
        .ok_or(Error::Source)
}

#[derive(Serialize)]
struct Target<'a> {
    package: &'a str,
    manifest: &'a str,
    target: &'a str,
    kind: String,
    path: &'a str,
    mode: &'static str,
    cfg: String,
    edition: String,
}

#[derive(Serialize)]
struct Graph<'a> {
    manifests: BTreeMap<&'a str, String>,
    edges: BTreeSet<(&'a str, &'a str)>,
    targets: Vec<Target<'a>>,
    features: BTreeMap<&'a str, BTreeSet<&'a str>>,
}

const LIMIT: usize = 16 * 1024 * 1024;

impl Native {
    pub(crate) fn units(
        &mut self,
        inputs: Inputs<'_>,
        gaps: &mut BTreeSet<Gap>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if !self
            .rules
            .iter()
            .any(|(r, _)| r.needs_unit() && r.level != Level::Allow)
        {
            return;
        }
        match self.evaluate(&inputs) {
            Ok(rows) => diagnostics.extend(rows),
            Err(error) => {
                gaps.insert(Gap::NativeLint {
                    path: inputs.root.to_owned(),
                    message: error.to_string(),
                });
            },
        }
    }

    fn evaluate(&mut self, inputs: &Inputs<'_>) -> Result<Vec<Diagnostic>, Error> {
        if inputs.partial {
            return Err(Error::Partial);
        }
        let root = inputs.root;
        let metadata = self.graph.resolve_with_features(root, inputs.features)?;
        let digest = self.graph.fingerprint().ok_or(Error::Graph)?;
        let members = metadata.workspace_members.iter().collect::<BTreeSet<_>>();
        let mut paths = BTreeMap::new();
        for package in &metadata.packages {
            if members.contains(&package.id) {
                paths.insert(
                    &package.id,
                    relative(root, package.manifest_path.as_std_path())?,
                );
            }
        }
        if paths.len() != members.len() {
            return Err(Error::Graph);
        }
        let mut manifests = BTreeMap::new();
        let mut available = LIMIT;
        for path in std::iter::once("Cargo.toml").chain(paths.values().copied()) {
            if manifests.contains_key(path) {
                continue;
            }
            let mut text = String::new();
            std::fs::File::open(root.join(path))?
                .take((available + 1) as u64)
                .read_to_string(&mut text)?;
            available = available.checked_sub(text.len()).ok_or(Error::Size)?;
            manifests.insert(path, text);
        }
        let mut features = BTreeMap::new();
        let mut edges = BTreeSet::new();
        for node in &metadata.resolve.as_ref().ok_or(Error::Graph)?.nodes {
            if let Some(&owner) = paths.get(&node.id) {
                features.insert(owner, node.features.iter().map(|f| f.as_str()).collect());
                for dependency in &node.dependencies {
                    if let Some(&other) = paths.get(dependency) {
                        edges.insert((owner, other));
                    }
                }
            }
        }
        if features.len() != paths.len() {
            return Err(Error::Graph);
        }
        let mut targets = Vec::new();
        for unit in inputs.units {
            targets.push(Target {
                manifest: *paths.get(&unit.package.id).ok_or(Error::Graph)?,
                package: unit.package.name.as_str(),
                target: &unit.target.name,
                kind: format!("{:?}", unit.target.kind),
                path: relative(root, unit.target.src_path.as_std_path())?,
                mode: match unit.mode {
                    Mode::Normal => "normal",
                    Mode::Test => "test",
                },
                cfg: format!("{:?}", unit.options),
                edition: unit.target.edition.as_str().to_owned(),
            });
        }
        let graph = Graph {
            manifests,
            edges,
            targets,
            features,
        };
        let encoded = serde_json::to_string(&graph)?;
        if encoded.len() > LIMIT {
            return Err(Error::Size);
        }
        let mut fingerprint = blake3::Hasher::new();
        fingerprint.update(digest.as_bytes());
        field(&mut fingerprint, &encoded);
        let mut diagnostics = Vec::new();
        for (&path, source) in &graph.manifests {
            let anchor = Anchor {
                path,
                source,
                target: "",
                package: "",
                mode: "manifest",
                sources: None,
            };
            self.dispatch(&anchor, &encoded, &fingerprint, &mut diagnostics)?;
        }
        if !self
            .rules
            .iter()
            .any(|(r, _)| r.needs_unit() && r.scope == Scope::Crate && r.level != Level::Allow)
        {
            return Ok(diagnostics);
        }
        let mut groups = HashMap::new();
        for visit in inputs.visits {
            let occurrence = visit.result.as_ref().map_err(|_| Error::Source)?;
            if occurrence.activation != Activation::Active {
                continue;
            }
            let path = relative(root, &occurrence.physical)?;
            let source = occurrence
                .facts
                .snapshot
                .as_ref()
                .ok_or(Error::Source)?
                .source
                .as_str();
            groups
                .entry(std::ptr::from_ref(visit.target))
                .or_insert_with(BTreeMap::new)
                .insert(path, source);
        }
        for (unit, target) in inputs.units.iter().zip(&graph.targets) {
            let sources = groups.get(&std::ptr::from_ref(unit)).ok_or(Error::Source)?;
            let source = sources.get(target.path).ok_or(Error::Source)?;
            let anchor = Anchor {
                path: target.path,
                source,
                target: target.target,
                package: target.package,
                mode: target.mode,
                sources: Some(sources),
            };
            self.dispatch(&anchor, &encoded, &fingerprint, &mut diagnostics)?;
        }
        Ok(diagnostics)
    }

    fn dispatch(
        &mut self,
        anchor: &Anchor<'_>,
        graph: &str,
        fingerprint: &blake3::Hasher,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), Error> {
        let mut hash = fingerprint.clone();
        for input in [anchor.path, anchor.package, anchor.target, anchor.mode] {
            field(&mut hash, input);
        }
        let scope = if let Some(sources) = anchor.sources {
            let mut remaining = LIMIT;
            for (&path, &text) in sources {
                remaining = remaining.checked_sub(text.len()).ok_or(Error::Size)?;
                field(&mut hash, path);
                field(&mut hash, text);
            }
            Scope::Crate
        } else {
            Scope::Manifest
        };
        let digest = hash.finalize();
        let mut encoded = None;
        for index in 0..self.rules.len() {
            let (rule, lint) = self.rules.get(index).ok_or(Error::Graph)?;
            if !rule.needs_unit() || rule.scope != scope {
                continue;
            }
            let severity = match rule.level {
                Level::Allow => continue,
                Level::Warn => Severity::Warning,
                Level::Deny | Level::Forbid => Severity::Error,
            };
            let code = Code::Lint(lint, severity);
            let key = CacheKey::Unit(index, digest);
            let rows = if let Some(rows) = self.cache.get(&key) {
                Rc::clone(rows)
            } else {
                let facts = match &encoded {
                    Some(value) => value,
                    None => encoded.insert(anchor.encode(graph)?),
                };
                self.callbacks = self.callbacks.saturating_add(1);
                let rows: Rc<[Finding]> = rule
                    .scan_unit(scope, anchor.path, anchor.source, facts)?
                    .into();
                self.remember(key, &rows, 0);
                rows
            };
            diagnostics.extend(rows.iter().map(|row| {
                diagnostic(
                    code,
                    Path::new(anchor.path),
                    anchor.source,
                    row,
                    anchor.package,
                    anchor.target,
                    anchor.mode,
                )
            }));
        }
        Ok(())
    }
}

fn field(hash: &mut blake3::Hasher, value: &str) {
    hash.update(&(value.len() as u64).to_le_bytes());
    hash.update(value.as_bytes());
}

struct Anchor<'a> {
    path: &'a str,
    source: &'a str,
    package: &'a str,
    target: &'a str,
    mode: &'static str,
    sources: Option<&'a BTreeMap<&'a str, &'a str>>,
}

impl Anchor<'_> {
    fn encode(&self, graph: &str) -> Result<String, Error> {
        // Reuse the serialized graph across units without rebuilding its maps.
        let prefix = graph.strip_suffix('}').ok_or(Error::Graph)?;
        let owner=serde_json::json!({"path":self.path,"package":self.package,"target":self.target,"mode":self.mode}).to_string();
        let suffix = owner.strip_prefix('{').ok_or(Error::Graph)?;
        let mut facts = format!(r#"{{"graph":{prefix},{suffix}"#);
        if let Some(sources) = self.sources {
            facts.push_str(r#","sources":"#);
            facts.push_str(&serde_json::to_string(sources)?);
        }
        facts.push('}');
        if facts.len() > LIMIT {
            return Err(Error::Size);
        }
        Ok(facts)
    }
}
