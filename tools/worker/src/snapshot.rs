use std::io::Write;
use std::{collections::BTreeMap, path::Path};
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_load_cargo::{LoadCargoConfig, ProcMacroServerChoice, load_workspace};
use ra_ap_paths::AbsPathBuf;
use ra_ap_project_model::{
    CargoConfig, ProjectManifest, ProjectWorkspace, ProjectWorkspaceKind, RustLibSource,
};
use ra_ap_base_db::{CrateGraphBuilder, CrateBuilderId, SourceDatabase};
use crate::view::View;
use crate::reach::Reach;
use ra_ap_vfs::{FileExcluded, Vfs, VfsPath};
use whippy_evidence::{Gap, Mode, Query, Response, Targets, WorkspaceFeatures};

fn load_config() -> LoadCargoConfig {
    LoadCargoConfig {
        load_out_dirs_from_check: false,
        with_proc_macro_server: ProcMacroServerChoice::None,
        prefill_caches: false,
        num_worker_threads: 4,
        proc_macro_processes: 1,
    }
}

/// One semantic project; the loaded database follows the mode of the question.
pub struct Snapshot {
    root: AbsPathBuf,
    pub(crate) db: RootDatabase,
    pub(crate) vfs: Vfs,
    pub(crate) project: ProjectWorkspace,
    environment: rustc_hash::FxHashMap<String, Option<String>>,
    seed: Option<crate::reuse::Seed>,
}

impl Snapshot {
    pub fn set_cache(
        &mut self,
        seed: Option<&crate::reuse::Seed>,
        graph: &[u8],
        names: &[String],
    ) -> anyhow::Result<()> {
        self.seed = seed
            .map(|it| it.for_request(graph, names, &self.project))
            .transpose()?;
        Ok(())
    }

    pub fn load(root: &Path, members: &[String]) -> anyhow::Result<Self> {
        Self::load_with_features(root, members, WorkspaceFeatures::Default)
    }

    pub fn load_with_features(
        root: &Path,
        members: &[String],
        features: WorkspaceFeatures,
    ) -> anyhow::Result<Self> {
        Self::configured_with_features(root, members, None, features)
    }

    pub fn configured(
        root: &Path,
        members: &[String],
        graph: Option<cargo_metadata::Metadata>,
    ) -> anyhow::Result<Self> {
        Self::configured_with_features(root, members, graph, WorkspaceFeatures::Default)
    }

    pub fn configured_with_features(
        root: &Path,
        members: &[String],
        graph: Option<cargo_metadata::Metadata>,
        features: WorkspaceFeatures,
    ) -> anyhow::Result<Self> {
        let path = root.canonicalize()?;
        let root = AbsPathBuf::try_from(
            path.to_str()
                .ok_or_else(|| anyhow::anyhow!("non UTF-8 root"))?,
        )
        .map_err(|path| anyhow::anyhow!("expected absolute root {path}"))?;
        let manifest = ProjectManifest::from_manifest_file(root.join("Cargo.toml"))?;
        let mut cargo = CargoConfig {
            set_test: false,
            sysroot: Some(RustLibSource::Discover),
            metadata_extra_args: vec!["--offline".into(), "--locked".into()],
            ..CargoConfig::default()
        };
        if features == WorkspaceFeatures::NoDefault {
            cargo
                .metadata_extra_args
                .push("--no-default-features".into());
        }
        let project = if let Some(metadata) = graph {
            crate::subgraph::supplied(manifest.manifest_path(), &cargo, members, metadata)?
        } else if members.is_empty() {
            ProjectWorkspace::load(manifest, &cargo, &|_| {})?
        } else {
            crate::subgraph::project(manifest.manifest_path(), &cargo, members, features)?
        };
        let ProjectWorkspaceKind::Cargo { error, .. } = &project.kind else {
            anyhow::bail!("expected Cargo project")
        };
        if let Some(error) = error {
            anyhow::bail!("incomplete Cargo graph: {error:#}")
        }
        anyhow::ensure!(
            !project.sysroot.is_rust_lib_src_empty(),
            "missing rust-src: {:?}",
            project.sysroot.error()
        );
        let (db, vfs, _server) = load_workspace(project.clone(), &cargo.extra_env, &load_config())?;
        crate::trace::source_load();
        Ok(Self {
            root,
            db,
            vfs,
            project,
            environment: cargo.extra_env,
            seed: None,
        })
    }

    pub fn database(&self) -> ra_ap_base_db::Nonce {
        self.db.nonce_and_revision().0
    }

    /// Reconcile the complete source load before exposing any old inference.
    pub fn refresh(&mut self, fresh: Self) -> crate::revision::State {
        use crate::revision::{Edits, State};
        if self.root != fresh.root
            || self.environment != fresh.environment
            || !self.project.eq_ignore_build_data(&fresh.project)
        {
            *self = fresh;
            return State::ProjectChanged;
        }
        let Some(edits) = Edits::between(self.view(), fresh.view()) else {
            *self = fresh;
            return State::FilesChanged;
        };
        drop(fresh);
        self.enter(Mode::Normal);
        edits.apply(&mut self.db, &mut self.vfs)
    }

    /// Changes the crate graph while keeping the loaded files and source roots.
    fn enter(&mut self, mode: Mode) {
        let set_test = mode == Mode::Test;
        if self.project.set_test == set_test {
            return;
        }
        let start = std::time::Instant::now();
        self.project.set_test = set_test;
        let (graph, proc_macros) = self.crate_graph();
        crate::target_views::apply_graph(&mut self.db, graph, proc_macros);
        crate::trace::phase(
            start,
            match mode {
                Mode::Normal => "switched to normal crate graph",
                Mode::Test => "switched to test crate graph",
            },
        );
    }

    pub(crate) fn crate_graph(&self) -> (CrateGraphBuilder, Vec<CrateBuilderId>) {
        let (graph, proc_macros) = self.project.to_crate_graph(
            &mut |path| match self.vfs.file_id(&VfsPath::from(path.to_path_buf())) {
                Some((file, FileExcluded::No)) => Some(file),
                Some((_, FileExcluded::Yes)) | None => None,
            },
            &self.environment,
        );
        (graph, proc_macros.into_keys().collect())
    }

    pub fn infer(
        &mut self,
        file: &Path,
        digest: blake3::Hash,
    ) -> anyhow::Result<serde_json::Value> {
        self.enter(Mode::Test);
        Ok(ra_ap_hir::attach_db(&self.db, || {
            let sema = Semantics::new(&self.db);
            match self.view().source(&sema, file, digest) {
                Ok((_, source)) => {
                    serde_json::json!({"evidence":crate::inference::candidates(&sema, &source)})
                },
                Err(gap) => serde_json::json!({"gap":gap}),
            }
        }))
    }

    /// Built once from everything any query looks for: reading every source
    /// costs seconds, and a larger set only expands more.
    // Only the union used by Reach can affect answers across modes. Each
    // mode still hashes every field of every query in its own batch.
    fn shared_targets(queries: &[Query]) -> Targets {
        let mut shared = Targets::default();
        for query in queries {
            let Targets {
                names,
                invoked,
                template_casts,
                template_fields,
                template_arithmetic,
                literal_macros: _,
                listed: _,
                unwraps: _,
            } = &query.targets;
            shared.template_casts |= *template_casts;
            shared.template_fields |= *template_fields;
            shared.template_arithmetic |= *template_arithmetic;
            for (source, union) in [(names, &mut shared.names), (invoked, &mut shared.invoked)] {
                for name in source {
                    if !union.contains(name) {
                        union.insert(name.clone());
                    }
                }
            }
        }
        shared
    }

    fn reach(&self, targets: &Targets) -> Reach {
        let texts = self
            .vfs
            .iter()
            .map(|(file, _)| self.db.file_text(file).text(&self.db).clone())
            .collect::<Vec<_>>();
        Reach::build(targets, texts.iter().map(|text| &**text))
    }

    pub(crate) fn view(&self) -> View<'_> {
        View {
            db: &self.db,
            vfs: &self.vfs,
            root: &self.root,
        }
    }

    /// One query on the calling thread.
    #[cfg(test)]
    pub fn observe(&mut self, query: &Query) -> Response {
        self.enter(query.unit.mode);
        let reach = self.reach(&query.targets);
        self.view().respond(query, &reach, &mut Default::default())
    }

    /// Answers in request order. One mode is loaded at a time; its queries are
    /// shared by package among threads that each read their own database handle.
    pub fn observe_all(
        &mut self,
        queries: &[Query],
        threads: usize,
    ) -> anyhow::Result<Vec<Response>> {
        let start = std::time::Instant::now();
        let shared = Self::shared_targets(queries);
        let fingerprint = self
            .seed
            .take()
            .filter(|_| !queries.is_empty())
            .map(|seed| seed.fingerprint(self.view(), &shared))
            .transpose()?;
        let mut reach = None;
        let mut replies = queries.iter().map(|_| None).collect::<Vec<_>>();
        for mode in [Mode::Normal, Mode::Test] {
            let mut packages = BTreeMap::<&str, Vec<(usize, &Query)>>::new();
            for (index, query) in queries.iter().enumerate() {
                if query.unit.mode == mode {
                    packages
                        .entry(query.unit.package.as_str())
                        .or_default()
                        .push((index, query));
                }
            }
            if packages.is_empty() {
                continue;
            }
            let batch = fingerprint
                .as_ref()
                .map(|fingerprint| fingerprint.batch(self.view(), mode, &packages))
                .transpose()?;
            use crate::{reply_cache::Lookup, reuse::WriteOutcome};
            let lookup = match &batch {
                Some(entry) => match entry.read() {
                    Ok(lookup) => lookup,
                    Err(error) => {
                        writeln!(std::io::stderr(), "semantic cache read failed {error}")?;
                        Lookup::ReadError
                    },
                },
                None => Lookup::Disabled,
            };
            let metric = crate::trace::semantic_batch(mode, &lookup, &packages, queries);
            let complete = matches!(lookup, Lookup::Hit(_));
            lookup.restore(&mut replies);
            let write = if complete {
                crate::trace::phase(start, "semantic cache hit");
                WriteOutcome::FullHit
            } else {
                self.enter(mode);
                let reach = &*reach.get_or_insert_with(|| self.reach(&shared));
                let work = packages
                    .into_values()
                    .filter_map(|mut group| {
                        group.retain(|(index, _)| replies.get(*index).is_some_and(Option::is_none));
                        (!group.is_empty()).then_some(group)
                    })
                    .collect::<Vec<_>>();
                crate::trace::phase(start, "crate graph and reachability ready");
                for (index, reply) in crate::parallel::answer(self.view(), reach, &work, threads) {
                    if let Some(slot) = replies.get_mut(index) {
                        *slot = Some(reply);
                    }
                }
                crate::target_views::retry(self, reach, &work, &mut replies);
                match batch {
                    Some(entry) => match entry.write(&replies) {
                        Ok(outcome) => outcome,
                        Err(error) => {
                            writeln!(std::io::stderr(), "semantic cache write failed {error}")?;
                            WriteOutcome::Error
                        },
                    },
                    None => WriteOutcome::Disabled,
                }
            };
            if let Some(metric) = metric {
                metric.emit(write)?;
            }
            crate::trace::phase(start, "queries of one mode answered");
            crate::trace::questions();
        }
        // A thread that could not start or finish leaves its questions unanswered.
        Ok(replies
            .into_iter()
            .map(|reply| reply.unwrap_or(Response::Unavailable { gap: Gap::Failed }))
            .collect())
    }
}
#[cfg(test)]
#[path = "tests/snapshot.rs"]
mod tests;
