use std::sync::Arc;
use serde::Deserialize;
mod manifest;
use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Allow,
    Warn,
    Deny,
    Forbid,
}

pub struct Lint<'a> {
    pub name: &'a str,
    pub groups: &'a [&'a str],
    pub default: Level,
}

#[derive(Debug, Error)]
pub enum PolicyError {
    #[error("invalid Cargo lint configuration: {0}")]
    Manifest(#[from] toml::de::Error),
    #[error("package inherits missing workspace lint settings")]
    MissingWorkspace,
    #[error("inherited and local lint tables cannot be combined")]
    Mixed,
}

pub struct Workspace(Option<Arc<Directives>>);
pub struct Levels(Arc<Directives>);

struct Directives {
    ordered: Vec<Directive>,
    check_cfg: Vec<String>,
}

struct Directive {
    name: String,
    level: Level,
}

impl Workspace {
    pub fn parse(manifest: &str) -> Result<Self, PolicyError> {
        Ok(Self(manifest::workspace(manifest)?.map(Arc::new)))
    }

    pub fn package(&self, manifest: &str) -> Result<Levels, PolicyError> {
        match manifest::package(manifest)? {
            manifest::Selection::Local(local) => Ok(Levels(Arc::new(local))),
            manifest::Selection::Inherited => self
                .0
                .as_ref()
                .map(Arc::clone)
                .map(Levels)
                .ok_or(PolicyError::MissingWorkspace),
        }
    }
}

pub struct Base {
    pub lint: Level,
    pub warnings: Level,
}

impl Levels {
    pub fn enabled_names(&self) -> impl Iterator<Item = &str> {
        self.0
            .ordered
            .iter()
            .filter(|directive| directive.level != Level::Allow)
            .map(|directive| directive.name.as_str())
    }

    #[must_use]
    pub fn level(&self, lint: &Lint<'_>) -> Level {
        let base = self.base(lint);
        if base.lint == Level::Warn {
            base.warnings
        } else {
            base.lint
        }
    }

    /// Source attributes can override warnings independently of the named lint.
    #[must_use]
    pub fn base(&self, lint: &Lint<'_>) -> Base {
        let mut level = lint.default;
        let mut warnings = Level::Warn;
        for directive in &self.0.ordered {
            if directive.name == "warnings" {
                if warnings != Level::Forbid {
                    warnings = directive.level;
                }
            } else if level != Level::Forbid && lint.matches(&directive.name) {
                level = directive.level;
            }
        }
        Base {
            lint: level,
            warnings,
        }
    }

    #[must_use]
    pub fn check_cfg(&self) -> &[String] {
        &self.0.check_cfg
    }
}

impl Lint<'_> {
    #[must_use]
    pub fn matches(&self, name: &str) -> bool {
        self.name == name || self.groups.contains(&name)
    }
}

#[cfg(test)]
#[path = "tests/manifest.rs"]
mod tests;
