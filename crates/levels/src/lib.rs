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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriorityConflict {
    pub group: String,
    pub group_range: std::ops::Range<usize>,
    pub lint: String,
    pub lint_range: std::ops::Range<usize>,
}

pub fn priority_conflicts(source: &str) -> Result<Vec<PriorityConflict>, PolicyError> {
    manifest::priority_conflicts(source)
}

pub struct Workspace(Option<Arc<Directives>>);
pub struct Levels {
    manifest: Arc<Directives>,
    commands: Overrides,
    default_eligible: Option<fn(&str) -> bool>,
    group_eligible: Option<fn(&str, &str) -> bool>,
    group_forbid: GroupForbid,
}

/// Ordered command-line settings shared by every package in one invocation.
#[derive(Clone, Default)]
pub struct Overrides(Arc<Vec<Directive>>);

impl Overrides {
    pub fn push(&mut self, level: Level, name: &str) {
        Arc::make_mut(&mut self.0).push(Directive {
            name: name.replace('-', "_"),
            level,
        });
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|item| item.name.as_str())
    }
}

struct Directives {
    ordered: Vec<Directive>,
    check_cfg: Vec<String>,
}

#[derive(Clone)]
struct Directive {
    name: String,
    level: Level,
}

impl Workspace {
    pub fn parse(manifest: &str) -> Result<Self, PolicyError> {
        Self::parse_with_conflicts(manifest).map(|(shared, _)| shared)
    }

    pub fn parse_with_conflicts(
        manifest: &str,
    ) -> Result<(Self, Vec<PriorityConflict>), PolicyError> {
        let (workspace, conflicts) = manifest::workspace(manifest)?;
        Ok((Self(workspace.map(Arc::new)), conflicts))
    }

    pub fn package(&self, manifest: &str) -> Result<Levels, PolicyError> {
        self.package_with(manifest, &Overrides::default())
    }

    pub fn package_with(
        &self,
        manifest: &str,
        commands: &Overrides,
    ) -> Result<Levels, PolicyError> {
        self.package_with_conflicts(manifest, commands)
            .map(|(levels, _)| levels)
    }

    pub fn package_with_conflicts(
        &self,
        manifest: &str,
        commands: &Overrides,
    ) -> Result<(Levels, Vec<PriorityConflict>), PolicyError> {
        let (selection, conflicts) = manifest::package(manifest)?;
        let manifest = match selection {
            manifest::Selection::Local(local) => Arc::new(local),
            manifest::Selection::Inherited => self
                .0
                .as_ref()
                .map(Arc::clone)
                .ok_or(PolicyError::MissingWorkspace)?,
        };
        Ok((
            Levels {
                manifest,
                commands: commands.clone(),
                default_eligible: None,
                group_eligible: None,
                group_forbid: GroupForbid::Sticky,
            },
            conflicts,
        ))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GroupForbid {
    Sticky,
    SourceOverridable,
}

#[derive(Clone, Copy)]
enum ConfiguredLevel {
    Set(Level),
    GroupForbid,
}

pub struct Base {
    pub lint: Level,
    pub warnings: Level,
}

impl Levels {
    pub fn restrict_defaults(&mut self, eligible: fn(&str) -> bool) {
        self.default_eligible = Some(eligible);
    }

    pub fn restrict_groups(&mut self, eligible: fn(&str, &str) -> bool) {
        self.group_eligible = Some(eligible);
    }

    /// Match an explicit lint or a group member eligible in the active profile.
    #[must_use]
    pub fn matches_selector(&self, lint: &Lint<'_>, selector: &str) -> bool {
        lint.matches(selector)
            && (lint.name == selector
                || self
                    .group_eligible
                    .is_none_or(|eligible| eligible(selector, lint.name)))
    }

    pub fn set_group_forbid(&mut self, policy: GroupForbid) {
        self.group_forbid = policy;
    }

    /// A fresh forbid can replace the origin of a prior forbid without lowering severity.
    #[must_use]
    pub fn replaces_forbid(&self, next: Level) -> bool {
        self.group_forbid == GroupForbid::SourceOverridable && next == Level::Forbid
    }

    #[must_use]
    pub fn source_forbid(&self, lint: &Lint<'_>, selector: &str) -> Level {
        if self.group_forbid == GroupForbid::SourceOverridable && lint.name != selector {
            Level::Deny
        } else {
            Level::Forbid
        }
    }

    /// Whether any manifest or command directive enabled the group.
    #[must_use]
    pub fn was_group_enabled(&self, group: &str) -> bool {
        self.manifest
            .ordered
            .iter()
            .chain(self.commands.0.iter())
            .any(|directive| directive.name == group && directive.level != Level::Allow)
    }

    pub fn enabled_names(&self) -> impl Iterator<Item = &str> {
        self.manifest
            .ordered
            .iter()
            .filter(|directive| directive.level != Level::Allow)
            .map(|directive| directive.name.as_str())
    }

    #[must_use]
    pub fn level(&self, lint: &Lint<'_>) -> Level {
        match self.configured(lint) {
            (ConfiguredLevel::Set(Level::Warn), warnings) => warnings,
            (ConfiguredLevel::Set(level), _) => level,
            (ConfiguredLevel::GroupForbid, _) => Level::Forbid,
        }
    }

    /// Source attributes can override warnings independently of the named lint.
    #[must_use]
    pub fn base(&self, lint: &Lint<'_>) -> Base {
        let (configured, warnings) = self.configured(lint);
        let lint = match configured {
            ConfiguredLevel::Set(level) => level,
            ConfiguredLevel::GroupForbid => Level::Deny,
        };
        Base { lint, warnings }
    }

    fn configured(&self, lint: &Lint<'_>) -> (ConfiguredLevel, Level) {
        let initial = if self
            .default_eligible
            .is_none_or(|eligible| eligible(lint.name))
        {
            lint.default
        } else {
            Level::Allow
        };
        let mut level = ConfiguredLevel::Set(initial);
        let mut warnings = Level::Warn;
        for directive in self.manifest.ordered.iter().chain(self.commands.0.iter()) {
            if directive.name == "warnings" {
                if warnings != Level::Forbid {
                    warnings = directive.level;
                }
            } else if self.matches_selector(lint, &directive.name)
                && (!matches!(
                    level,
                    ConfiguredLevel::Set(Level::Forbid) | ConfiguredLevel::GroupForbid
                ) || self.replaces_forbid(directive.level))
            {
                level = if directive.level == Level::Forbid
                    && self.source_forbid(lint, &directive.name) == Level::Deny
                {
                    ConfiguredLevel::GroupForbid
                } else {
                    ConfiguredLevel::Set(directive.level)
                };
            }
        }
        (level, warnings)
    }

    #[must_use]
    pub fn check_cfg(&self) -> &[String] {
        &self.manifest.check_cfg
    }
}

impl Lint<'_> {
    #[must_use]
    pub fn matches(&self, name: &str) -> bool {
        self.name == name
            || self.groups.contains(&name)
            || (name == "clippy::all" && self.groups.contains(&"clippy::default"))
            || (name == "clippy::default" && self.groups.contains(&"clippy::all"))
    }
}

#[cfg(test)]
#[path = "tests/manifest.rs"]
mod tests;
