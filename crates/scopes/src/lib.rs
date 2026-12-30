use ra_ap_cfg::CfgOptions;
use ra_ap_syntax::{TextRange, ast};
use whippy_levels::{Level, Levels, Lint};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Conditional(#[from] whippy_attributes::AttributeError),
    #[error("invalid lint attribute at {0:?}")]
    Invalid(TextRange),
}

impl Error {
    #[must_use]
    pub fn range(&self) -> TextRange {
        match self {
            Self::Invalid(range)
            | Self::Conditional(whippy_attributes::AttributeError::Predicate { range }) => *range,
        }
    }
}
mod parse;
use std::cell::Cell;
use whippy_attributes::{Attributes, Selection};

pub struct Scope(Attributes<Result<Vec<Target>, TextRange>>);
#[derive(Debug, Clone, Copy)]
enum Action {
    Set(Level),
    Expect,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    Pending,
    Met,
}
enum Setting {
    Set(Level),
    Expect(Cell<Hit>),
}
struct Entry<'a> {
    target: &'a Target,
    setting: Setting,
}
pub struct Frame<'a>(Vec<Entry<'a>>);
#[derive(Debug)]
pub struct Target {
    action: Action,
    pub name: String,
    pub range: TextRange,
    pub reason: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Set(Level),
    Expected,
}

impl Scope {
    pub fn lower(attrs: impl Iterator<Item = ast::Attr>) -> Self {
        Self(Attributes::lower(attrs, |meta| parse::extract(&meta)))
    }
    pub fn select(&self, cfg: &CfgOptions) -> Result<Option<Frame<'_>>, Error> {
        self.select_observing(cfg, &mut |_, _, _| {})
    }

    pub fn select_observing(
        &self,
        cfg: &CfgOptions,
        visit: &mut impl FnMut(&str, Option<&str>, TextRange),
    ) -> Result<Option<Frame<'_>>, Error> {
        self.select_applying(cfg, visit, &mut |_| {})
    }

    pub fn select_applying(
        &self,
        cfg: &CfgOptions,
        visit: &mut impl FnMut(&str, Option<&str>, TextRange),
        applied: &mut impl FnMut(TextRange),
    ) -> Result<Option<Frame<'_>>, Error> {
        let Selection::Active(groups) = self.0.select_applying(cfg, visit, applied)? else {
            return Ok(None);
        };
        Self::frame(groups).map(Some)
    }

    pub fn written(&self) -> Result<Frame<'_>, Error> {
        Self::frame(self.0.written())
    }

    fn frame<'a>(
        groups: impl IntoIterator<Item = &'a Result<Vec<Target>, TextRange>>,
    ) -> Result<Frame<'a>, Error> {
        let mut entries = Vec::new();
        for group in groups {
            for target in group.as_ref().map_err(|range| Error::Invalid(*range))? {
                let setting = match target.action {
                    Action::Set(level) => Setting::Set(level),
                    Action::Expect => Setting::Expect(Cell::new(Hit::Pending)),
                };
                entries.push(Entry { target, setting });
            }
        }
        Ok(Frame(entries))
    }
}
impl Frame<'_> {
    pub fn enabled_names(&self) -> impl Iterator<Item = &str> {
        self.0
            .iter()
            .filter(|entry| !matches!(entry.setting, Setting::Set(Level::Allow)))
            .map(|entry| entry.target.name.as_str())
    }
    fn fulfilled(&self, range: TextRange) -> bool {
        self.0.iter().any(|entry| {
            entry.target.range == range
                && matches!(&entry.setting, Setting::Expect(hit) if hit.get() == Hit::Met)
        })
    }

    /// A pending target can be reported only after all its lint inputs were covered.
    pub fn pending(&self) -> impl Iterator<Item = &Target> {
        self.0.iter().filter_map(|entry| match &entry.setting {
            Setting::Expect(hit) if hit.get() == Hit::Pending => Some(entry.target),
            Setting::Expect(_) | Setting::Set(_) => None,
        })
    }
}

/// Pass active frames from the crate root to the site of an actual finding.
#[must_use]
pub fn record(levels: &Levels, lint: &Lint<'_>, frames: &[&Frame<'_>]) -> Decision {
    decide(levels, lint, frames, Operation::Record)
}

#[derive(Clone, Copy)]
enum Operation {
    Preview,
    Record,
}

fn decide(
    levels: &Levels,
    lint: &Lint<'_>,
    frames: &[&Frame<'_>],
    operation: Operation,
) -> Decision {
    let base = levels.base(lint);
    let initial = Setting::Set(base.lint);
    let general = Setting::Set(base.warnings);
    let overridable_forbid = Setting::Set(Level::Deny);
    let mut specific = &initial;
    let mut warnings = &general;
    for entry in frames.iter().flat_map(|frame| &frame.0) {
        let (slot, setting) = if entry.target.name == "warnings" {
            (&mut warnings, &entry.setting)
        } else if levels.matches_selector(lint, &entry.target.name) {
            let setting = if matches!(entry.setting, Setting::Set(Level::Forbid))
                && levels.source_forbid(lint, &entry.target.name) == Level::Deny
            {
                &overridable_forbid
            } else {
                &entry.setting
            };
            (&mut specific, setting)
        } else {
            continue;
        };
        if !matches!(slot, Setting::Set(Level::Forbid))
            || (matches!(entry.setting, Setting::Set(Level::Forbid))
                && levels.replaces_forbid(Level::Forbid))
        {
            *slot = setting;
        }
    }
    let effective = if matches!(specific, Setting::Set(Level::Warn)) {
        warnings
    } else {
        specific
    };
    match effective {
        Setting::Set(level) => Decision::Set(*level),
        Setting::Expect(hit) => {
            if matches!(operation, Operation::Record) {
                hit.set(Hit::Met);
            }
            Decision::Expected
        },
    }
}
#[cfg(test)]
#[path = "tests/scopes.rs"]
mod tests;

pub mod context;
