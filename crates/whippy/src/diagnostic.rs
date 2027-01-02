use std::path::{Path, PathBuf};
use serde::Serialize;
use whippy_discovery::DiscoveryError;
use whippy_modules::{ModuleError, Visit};
use whippy_source::SourceError;
use whippy_targets::{ConfigError, Mode, Unit};

#[derive(Clone, Copy, Serialize)]
#[serde(into = "WireCode")]
pub enum Code {
    Lint(&'static whippy_levels::Lint<'static>, Severity),
    MissingFields,
    MissingPolicy,
    MissingParent,
    SourceChanged,
    WorkerIo,
    ScannerMetricsIo,
    WorkerJson,
    WorkerMissing,
    WorkerPipes,
    WorkerExtra,
    WorkerFrame,
    WorkerExit,
    BaseRevision,
    UnknownBase,
    BaseLaunch,
    BaseEncoding,
    Native,
    Arguments,
    ManifestRead,
    ManifestPolicy,
    ClippyConfigRead,
    ClippyConfigParse,
    Metadata,
    MissingGraph,
    MissingPackage,
    MissingFeatures,
    Launch,
    Rustc,
    Encoding,
    Predicate,
    Edition,
    Read,
    Parse,
    Cache,
    LintAttribute,
    Attribute,
    InvalidPath,
    Inspect,
    Ambiguous,
    Cycle,
}

impl From<Code> for &'static str {
    fn from(code: Code) -> Self {
        match code {
            Code::Lint(lint, _) => lint.name,
            Code::MissingFields => "E0063",
            Code::MissingPolicy => "missing_policy",
            Code::MissingParent => "missing_parent",
            Code::SourceChanged => "source_changed",
            Code::WorkerIo => "worker_io",
            Code::ScannerMetricsIo => "scanner_metrics_io",
            Code::WorkerJson => "worker_json",
            Code::WorkerMissing => "worker_missing_reply",
            Code::WorkerPipes => "worker_pipes",
            Code::WorkerExtra => "worker_extra_reply",
            Code::WorkerFrame => "worker_frame",
            Code::WorkerExit => "worker_exit",
            Code::BaseRevision => "base_revision",
            Code::UnknownBase => "unknown_base",
            Code::BaseLaunch => "base_launch",
            Code::BaseEncoding => "base_encoding",
            Code::ManifestRead => "manifest_read",
            Code::ManifestPolicy => "manifest_policy",
            Code::ClippyConfigRead => "clippy_config_read",
            Code::ClippyConfigParse => "clippy_config_parse",
            Code::Native => "native_lint",
            Code::Arguments => "arguments",
            Code::Metadata => "metadata",
            Code::MissingGraph => "missing_graph",
            Code::MissingPackage => "missing_package",
            Code::MissingFeatures => "missing_features",
            Code::Launch => "launch",
            Code::Rustc => "rustc",
            Code::Encoding => "encoding",
            Code::Predicate => "predicate",
            Code::Edition => "edition",
            Code::Read => "read",
            Code::Parse => "parse",
            Code::Cache => "cache",
            Code::LintAttribute => "lint_attribute",
            Code::Attribute => "attribute",
            Code::InvalidPath => "invalid_path",
            Code::Inspect => "inspect",
            Code::Ambiguous => "ambiguous",
            Code::Cycle => "cycle",
        }
    }
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Warning,
    Error,
}

#[derive(Serialize)]
struct WireCode {
    code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    severity: Option<Severity>,
}

impl Code {
    pub fn lint_severity(self) -> Option<Severity> {
        if let Self::Lint(_, severity) = self {
            Some(severity)
        } else {
            None
        }
    }
}

impl From<Code> for WireCode {
    fn from(code: Code) -> Self {
        Self {
            code: code.into(),
            severity: code.lint_severity(),
        }
    }
}

#[derive(Serialize)]
pub struct Diagnostic {
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub native_location: Option<Box<NativeLocation>>,
    #[serde(flatten)]
    pub code: Code,
    pub message: String,
    #[serde(flatten)]
    pub site: Option<Site>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub suggestions: Vec<Suggestion>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub primary_spans: Vec<SourceRange>,
}

#[derive(Serialize)]
pub struct Suggestion {
    pub applicability: Applicability,
    pub edits: Vec<Edit>,
}

#[derive(Serialize)]
pub enum Applicability {
    Unspecified,
    MachineApplicable,
    MaybeIncorrect,
    HasPlaceholders,
}

#[derive(Serialize)]
pub struct Edit {
    #[serde(flatten)]
    pub source: SourceRange,
    pub replacement: String,
}

#[derive(Serialize)]
pub struct SourceRange {
    pub path: PathBuf,
    #[serde(flatten)]
    pub start: Position,
    pub end_line: usize,
    pub end_column: usize,
}

#[derive(Serialize)]
pub struct Site {
    pub path: PathBuf,
    pub package: String,
    pub target: String,
    pub mode: &'static str,
    pub module: String,
    #[serde(flatten)]
    pub position: Option<Position>,
}

#[derive(Serialize)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

impl Position {
    pub(crate) fn at(text: &str, offset: usize) -> Self {
        let mut pos = Self { line: 1, column: 1 };
        for (_, c) in text.char_indices().take_while(|(i, _)| *i < offset) {
            if c == '\n' {
                pos.line = pos.line.saturating_add(1);
                pos.column = 1;
            } else {
                pos.column = pos.column.saturating_add(1);
            }
        }
        pos
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SetupError {
    #[error("no package policy for {0}")]
    MissingPolicy(PathBuf),
    #[error("missing module inclusion for {0}")]
    MissingParent(PathBuf),
    #[error("source changed between visits: {0}")]
    SourceChanged(PathBuf),
    #[error("cannot locate worker executable: {0}")]
    Executable(#[source] std::io::Error),
    #[error("cannot write scanner metrics: {0}")]
    ScannerMetricsIo(#[source] std::io::Error),
    #[error(transparent)]
    Worker(#[from] whippy_evidence_client::Error),
    #[error(transparent)]
    Base(#[from] crate::changes::Error),
    #[error(transparent)]
    NagzBaseReference(crate::changes::Error),
    #[error(transparent)]
    NagzBasePrint(#[from] crate::nagz_print::Error),
    #[error("cannot read current source {path}: {source}")]
    NagzBaseRead {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("base comparison source is outside the supported tree: {path}")]
    NagzBaseOutside { path: PathBuf },
    #[error(transparent)]
    Session(#[from] SourceError),
    #[error("cannot read Cargo manifest {path}: {source}")]
    ManifestRead {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid lint policy in {path}: {source}")]
    ManifestPolicy {
        path: PathBuf,
        #[source]
        source: Box<whippy_levels::PolicyError>,
    },
    #[error(transparent)]
    ClippyConfig(Box<whippy_clippy_config::Error>),
    #[error(transparent)]
    Native(#[from] crate::native::Error),
    #[error("unexpected argument {0:?}")]
    Arguments(std::ffi::OsString),
    #[error(transparent)]
    Discovery(#[from] DiscoveryError),
    #[error(transparent)]
    Config(#[from] ConfigError),
}

impl Diagnostic {
    pub fn setup(error: &SetupError) -> Self {
        let code = match error {
            SetupError::MissingPolicy(_) => Code::MissingPolicy,
            SetupError::MissingParent(_) => Code::MissingParent,
            SetupError::SourceChanged(_) => Code::SourceChanged,
            SetupError::Executable(_) => Code::WorkerIo,
            SetupError::ScannerMetricsIo(_) => Code::ScannerMetricsIo,
            SetupError::Worker(source) => match source {
                whippy_evidence_client::Error::Io(_) => Code::WorkerIo,
                whippy_evidence_client::Error::Json(_) => Code::WorkerJson,
                whippy_evidence_client::Error::Missing { .. } => Code::WorkerMissing,
                whippy_evidence_client::Error::Pipes => Code::WorkerPipes,
                whippy_evidence_client::Error::Extra => Code::WorkerExtra,
                whippy_evidence_client::Error::Frame { .. } => Code::WorkerFrame,
                whippy_evidence_client::Error::Exit(_) => Code::WorkerExit,
            },
            SetupError::Base(source) => match source {
                crate::changes::Error::UnknownBase { .. } => Code::UnknownBase,
                crate::changes::Error::Git { .. } => Code::BaseRevision,
                crate::changes::Error::Launch(_) => Code::BaseLaunch,
                crate::changes::Error::Encoding(_) => Code::BaseEncoding,
            },
            SetupError::NagzBaseReference(_) => Code::UnknownBase,
            SetupError::NagzBasePrint(source) => match source {
                crate::nagz_print::Error::Source(error) => match error {
                    SourceError::CachePoisoned => Code::Cache,
                    SourceError::Read(_) => Code::Read,
                    SourceError::Parse { .. } => Code::Parse,
                },
                crate::nagz_print::Error::Scope(_) => Code::LintAttribute,
            },
            SetupError::NagzBaseRead { .. } => Code::Read,
            SetupError::NagzBaseOutside { .. } => Code::InvalidPath,
            SetupError::Session(source) => match source {
                SourceError::CachePoisoned => Code::Cache,
                SourceError::Read(_) => Code::Read,
                SourceError::Parse { .. } => Code::Parse,
            },
            SetupError::ManifestRead { .. } => Code::ManifestRead,
            SetupError::ManifestPolicy { .. } => Code::ManifestPolicy,
            SetupError::ClippyConfig(source) => match source.as_ref() {
                whippy_clippy_config::Error::Read { .. } => Code::ClippyConfigRead,
                whippy_clippy_config::Error::Parse { .. } => Code::ClippyConfigParse,
            },
            SetupError::Native(_) => Code::Native,
            SetupError::Arguments(_) => Code::Arguments,
            SetupError::Discovery(source) => match source {
                DiscoveryError::Input { .. } => Code::ManifestRead,
                DiscoveryError::Manifest { .. } => Code::ManifestPolicy,
                DiscoveryError::Launch(_) => Code::Launch,
                DiscoveryError::Rustc { .. } => Code::Rustc,
                DiscoveryError::Encoding(_) => Code::Encoding,
                DiscoveryError::Metadata { .. } => Code::Metadata,
                DiscoveryError::MissingGraph { .. } => Code::MissingGraph,
                DiscoveryError::MissingPackage { .. } => Code::MissingPackage,
                DiscoveryError::MissingFeatures { .. } => Code::MissingFeatures,
            },
            SetupError::Config(source) => match source {
                ConfigError::Launch(_) => Code::Launch,
                ConfigError::Rustc { .. } => Code::Rustc,
                ConfigError::Encoding(_) => Code::Encoding,
                ConfigError::Predicate(_) => Code::Predicate,
                ConfigError::Edition(_) => Code::Edition,
            },
        };
        Self {
            code,
            message: error.to_string(),
            site: None,
            suggestions: Vec::new(),
            native_location: None,
            primary_spans: Vec::new(),
        }
    }
}

pub fn site<F>(root: &Path, visit: &Visit<'_, Unit<'_>, F>, position: Option<Position>) -> Site {
    Site {
        path: if visit.path.starts_with(root) {
            visit
                .path
                .components()
                .skip(root.components().count())
                .collect()
        } else {
            visit.path.to_owned()
        },
        package: visit.target.package.name.to_string(),
        target: visit.target.target.name.to_owned(),
        mode: match visit.target.mode {
            Mode::Normal => "normal",
            Mode::Test => "test",
        },
        module: visit
            .logical
            .iter()
            .map(|name| name.0.as_str())
            .collect::<Vec<_>>()
            .join("::"),
        position,
    }
}

pub fn record<F>(root: &Path, visit: &Visit<'_, Unit<'_>, F>, diagnostics: &mut Vec<Diagnostic>) {
    let Err(error) = &visit.result else { return };
    let site = |position| site(root, visit, position);
    let code = match error {
        ModuleError::Source(SourceError::Parse {
            first,
            remaining,
            text,
        }) => {
            for issue in std::iter::once(first).chain(remaining) {
                diagnostics.push(Diagnostic {
                    code: Code::Parse,
                    suggestions: Vec::new(),
                    native_location: None,
                    primary_spans: Vec::new(),
                    message: issue.to_string(),
                    site: Some(site(Some(Position::at(text, issue.range().start().into())))),
                });
            }
            return;
        },
        ModuleError::Source(SourceError::Read(_)) => Code::Read,
        ModuleError::Source(SourceError::CachePoisoned) => Code::Cache,
        ModuleError::Attribute(_) => Code::Attribute,
        ModuleError::InvalidPath { .. } => Code::InvalidPath,
        ModuleError::Inspect { .. } => Code::Inspect,
        ModuleError::Ambiguous { .. } => Code::Ambiguous,
        ModuleError::Cycle { .. } => Code::Cycle,
    };
    diagnostics.push(Diagnostic {
        code,
        message: error.to_string(),
        site: Some(site(None)),
        suggestions: Vec::new(),
        native_location: None,
        primary_spans: Vec::new(),
    });
}

#[derive(Serialize)]
pub struct NativeLocation {
    pub location_kind: LocationKind,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub related_spans: Vec<SourceRange>,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LocationKind {
    Span,
    Whole,
    Virtual,
}
