use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
};
use thiserror::Error;
use serde::Serialize;
use whippy_modules::Visit;
use whippy_targets::{Mode, Unit};

#[derive(Debug, Error)]
pub enum Error {
    #[error("unknown base {base}: Git has no such commit here")]
    UnknownBase { base: String },
    #[error("cannot start Git for base comparison: {0}")]
    Launch(#[from] std::io::Error),
    #[error("git {action} exited with {status}: {stderr}")]
    Git {
        action: &'static str,
        status: ExitStatus,
        stderr: String,
    },
    #[error("invalid UTF-8 in Git response: {0}")]
    Encoding(#[from] std::string::FromUtf8Error),
}

fn git(root: &Path, action: &'static str, args: &[&str]) -> Result<String, Error> {
    let output = Command::new("git")
        .current_dir(root)
        .arg("--no-optional-locks")
        .arg("--literal-pathspecs")
        .arg(action)
        .args(args)
        .output()?;
    if !output.status.success() {
        return Err(Error::Git {
            action,
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    Ok(String::from_utf8(output.stdout)?)
}

#[derive(PartialEq, Eq)]
pub struct Changes {
    commit: String,
    paths: BTreeSet<PathBuf>,
}

impl Error {
    /// Quiet verification exits 1 exactly when there is no such commit.
    pub fn naming(self, base: &str) -> Self {
        match self {
            Self::Git {
                action: "rev-parse",
                status,
                ..
            } if status.code() == Some(1_i32) => Self::UnknownBase {
                base: base.to_owned(),
            },
            other @ (Self::Git { .. }
            | Self::Launch(_)
            | Self::Encoding(_)
            | Self::UnknownBase { .. }) => other,
        }
    }
}

impl Changes {
    pub fn read(root: &Path, base: &str) -> Result<Self, Error> {
        let commit = git(
            root,
            "rev-parse",
            &[
                "--verify",
                "--quiet",
                "--end-of-options",
                &format!("{base}^{{commit}}"),
            ],
        )?
        .trim()
        .to_owned();
        Self::read_commit(root, commit)
    }

    pub(crate) fn merge_base(root: &Path, reference: &str) -> Result<Self, Error> {
        let revision = git(
            root,
            "rev-parse",
            &[
                "--verify",
                "--quiet",
                "--end-of-options",
                &format!("{reference}^{{commit}}"),
            ],
        )
        .map_err(|error| error.naming(reference))?;
        let commit = git(root, "merge-base", &[revision.trim(), "HEAD"])?
            .trim()
            .to_owned();
        Self::read_commit(root, commit)
    }

    pub(crate) fn paths(&self) -> impl Iterator<Item = &Path> {
        self.paths.iter().map(PathBuf::as_path)
    }

    pub(crate) fn commit(&self) -> &str {
        &self.commit
    }

    pub(crate) fn old_file(&self, root: &Path, path: &str) -> Result<OldFile, Error> {
        let entry = git(root, "ls-tree", &["-z", &self.commit, "--", path])?;
        if entry.is_empty() {
            return Ok(OldFile::Absent);
        }
        let Some((fields, _name)) = entry.split_once('\t') else {
            return Ok(OldFile::Unsupported);
        };
        let mut fields = fields.split_whitespace();
        let (Some("100644" | "100755"), Some("blob"), Some(oid), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Ok(OldFile::Unsupported);
        };
        git(root, "cat-file", &["blob", oid]).map(OldFile::Text)
    }

    fn read_commit(root: &Path, commit: String) -> Result<Self, Error> {
        let tracked = git(
            root,
            "diff",
            &[
                "--relative",
                "--name-only",
                "-z",
                "--no-renames",
                "--no-ext-diff",
                "--no-textconv",
                &commit,
                "--",
                ".",
            ],
        )?;
        let added = git(
            root,
            "ls-files",
            &["--others", "--exclude-standard", "-z", "--", "."],
        )?;
        let paths = [tracked, added]
            .iter()
            .flat_map(|text| text.split_terminator('\0'))
            .map(|path| root.join(path))
            .collect();
        Ok(Self { commit, paths })
    }
}

pub(crate) enum OldFile {
    Absent,
    Unsupported,
    Text(String),
}

#[derive(Serialize)]
pub struct Comparison {
    pub commit: String,
    pub changed_paths: usize,
    pub selected_units: usize,
    pub strategy: Strategy,
}
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Strategy {
    Full,
    Local,
    Changed,
    DiagnosticCounts,
}

pub enum Selection<'a> {
    Full,
    Local(BTreeSet<(&'a Path, Mode)>),
    /// Only these files are checked; the units walked are those that can hold them.
    Files(BTreeSet<PathBuf>),
}

fn key<'a>(unit: &Unit<'a>) -> (&'a Path, Mode) {
    (unit.target.src_path.as_std_path(), unit.mode)
}

impl Selection<'_> {
    pub fn includes(&self, unit: &Unit<'_>) -> bool {
        match self {
            Self::Full | Self::Files(_) => true,
            Self::Local(keys) => keys.contains(&key(unit)),
        }
    }

    /// Whether findings in this file are wanted.
    pub fn checks(&self, file: &Path) -> bool {
        match self {
            Self::Full | Self::Local(_) => true,
            Self::Files(files) => files.contains(file),
        }
    }
}

/// What a changed-files scan leaves out, by name.
pub struct Unchecked {
    /// Changed sources that no walked unit compiles.
    pub not_compiled: Vec<PathBuf>,
    /// Changed inputs other than Rust sources, which can affect unchanged files.
    pub inputs: usize,
}

fn rust(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "rs")
}

impl Changes {
    pub fn base_configs(&self, root: &Path) -> Result<Option<whippy_clippy_config::Search>, Error> {
        let mut overlay = std::collections::HashMap::new();
        for file in self.paths.iter().filter(|p| {
            matches!(
                p.file_name().and_then(|n| n.to_str()),
                Some("clippy.toml" | ".clippy.toml")
            )
        }) {
            let Some(relative) = file.strip_prefix(root).ok().and_then(Path::to_str) else {
                continue;
            };
            let tracked = git(
                root,
                "ls-tree",
                &[
                    "-z",
                    "--name-only",
                    &self.commit,
                    "--",
                    &format!(":(literal){relative}"),
                ],
            )?;
            let original = if tracked.is_empty() {
                None
            } else {
                Some(git(
                    root,
                    "show",
                    &[&format!("{}:./{relative}", self.commit)],
                )?)
            };
            overlay.insert(file.clone(), original);
        }
        Ok((!overlay.is_empty()).then(|| {
            whippy_clippy_config::Search::new(
                std::env::var_os("CLIPPY_CONF_DIR").map(PathBuf::from),
            )
            .with_base(overlay)
        }))
    }

    /// Changed Rust sources that still exist.
    fn sources(&self) -> impl Iterator<Item = &PathBuf> {
        self.paths
            .iter()
            .filter(|path| rust(path) && path.is_file())
    }

    /// The units of every package that holds a changed source: the one with the
    /// nearest manifest directory above it.
    pub fn owners(&self, manifests: &[&Path]) -> BTreeSet<usize> {
        let owners = self
            .sources()
            .filter_map(|path| {
                manifests
                    .iter()
                    .filter_map(|manifest| manifest.parent())
                    .filter(|directory| path.starts_with(directory))
                    .max_by_key(|directory| directory.as_os_str().len())
            })
            .collect::<BTreeSet<_>>();
        manifests
            .iter()
            .enumerate()
            .filter(|(_, manifest)| {
                manifest
                    .parent()
                    .is_some_and(|directory| owners.contains(directory))
            })
            .map(|(index, _)| index)
            .collect()
    }

    pub fn only<F>(
        self,
        visits: &[Visit<'_, Unit<'_>, F>],
        selected_units: usize,
    ) -> (Selection<'static>, Comparison, Unchecked) {
        let walked = visits
            .iter()
            .filter_map(|visit| visit.result.as_ref().ok())
            .map(|file| file.physical.as_ref())
            .collect::<BTreeSet<_>>();
        let files = self.sources().cloned().collect::<BTreeSet<_>>();
        let unchecked = Unchecked {
            not_compiled: files
                .iter()
                .filter(|file| !walked.contains(file.as_path()))
                .cloned()
                .collect(),
            inputs: self.paths.iter().filter(|path| !rust(path)).count(),
        };
        let comparison = Comparison {
            commit: self.commit,
            changed_paths: self.paths.len(),
            selected_units,
            strategy: Strategy::Changed,
        };
        (Selection::Files(files), comparison, unchecked)
    }

    pub fn select<'a, F>(
        &self,
        visits: &[Visit<'_, Unit<'a>, F>],
        units: &[Unit<'a>],
    ) -> (Selection<'a>, Comparison) {
        let changed_paths = self.paths.len();
        let mut keys = BTreeSet::new();
        let mut matched = BTreeSet::new();
        let mut requires_full = false;
        for visit in visits {
            let source = match &visit.result {
                Ok(file) => file.physical.as_ref(),
                Err(_) => {
                    requires_full = true;
                    break;
                },
            };
            if !self.paths.contains(source) {
                continue;
            }
            if visit.target.target.is_custom_build()
                || visit.target.target.is_proc_macro()
                || !visit.path.extension().is_some_and(|ext| ext == "rs")
            {
                requires_full = true;
                break;
            }
            keys.insert(key(visit.target));
            matched.insert(source);
        }
        let (selection, strategy) = if !requires_full && matched.len() == changed_paths {
            (Selection::Local(keys), Strategy::Local)
        } else {
            (Selection::Full, Strategy::Full)
        };
        let selected_units = units.iter().filter(|unit| selection.includes(unit)).count();
        (
            selection,
            Comparison {
                commit: self.commit.to_owned(),
                changed_paths,
                selected_units,
                strategy,
            },
        )
    }
}

use std::rc::{Rc, Weak};
use whippy_discovery::resolution::Resolution;
use whippy_targets::Host;

pub struct Observed {
    graph: Weak<Resolution>,
    host: Host,
    changes: Changes,
    roots: BTreeSet<usize>,
}

impl Observed {
    pub fn matching(
        &self,
        graph: &Rc<Resolution>,
        host: &Host,
        changes: &Changes,
    ) -> Option<&BTreeSet<usize>> {
        (self.graph.ptr_eq(&Rc::downgrade(graph)) && &self.host == host && &self.changes == changes)
            .then_some(&self.roots)
    }

    pub fn remember(
        graph: &Rc<Resolution>,
        host: Host,
        changes: Changes,
        units: &[Unit<'_>],
        selection: &Selection<'_>,
    ) -> Option<Self> {
        if matches!(selection, Selection::Full) {
            return None;
        }
        let roots = units
            .iter()
            .enumerate()
            .filter_map(|(i, unit)| selection.includes(unit).then_some(i))
            .collect();
        Some(Self {
            graph: Rc::downgrade(graph),
            host,
            changes,
            roots,
        })
    }
}
