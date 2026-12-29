use std::{cmp::Reverse, collections::BTreeMap};
use serde::Deserialize;
use crate::{Directives, Directive, Level, PolicyError};

#[derive(Deserialize, Default)]
#[serde(default)]
struct Manifest {
    workspace: Root,
    lints: Tables,
}

#[derive(Deserialize, Default)]
struct Root {
    lints: Option<Tables>,
}

// Wire shape of Cargo's [lints] and [workspace.lints].
#[derive(Default, Deserialize)]
#[serde(default)]
struct Tables {
    workspace: bool,
    rust: BTreeMap<toml::Spanned<String>, Setting>,
    clippy: BTreeMap<toml::Spanned<String>, Setting>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Setting {
    Short(Level),
    Detailed {
        level: Level,
        #[serde(default)]
        priority: i32,
        #[serde(default, rename = "check-cfg")]
        check_cfg: Vec<String>,
    },
}

impl Tables {
    fn directives(self) -> Directives {
        let mut ordered = Vec::new();
        let mut check_cfg = Vec::new();
        for (prefix, settings) in [("", self.rust), ("clippy::", self.clippy)] {
            for (name, setting) in settings {
                let name = name.into_inner();
                let (priority, level) = match setting {
                    Setting::Short(level) => (0_i32, level),
                    Setting::Detailed {
                        level,
                        priority,
                        check_cfg: values,
                    } => {
                        if prefix.is_empty()
                            && matches!(name.as_str(), "unexpected_cfgs" | "unexpected-cfgs")
                        {
                            check_cfg = values;
                        }
                        (priority, level)
                    },
                };
                ordered.push((priority, Reverse(name), prefix, level));
            }
        }
        ordered.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        let ordered = ordered
            .into_iter()
            .map(|(_, Reverse(name), prefix, level)| Directive {
                name: format!("{prefix}{}", name.replace('-', "_")),
                level,
            })
            .collect();
        Directives { ordered, check_cfg }
    }
}

pub(super) enum Selection {
    Inherited,
    Local(Directives),
}

pub(super) fn workspace(
    source: &str,
) -> Result<(Option<Directives>, Vec<super::PriorityConflict>), PolicyError> {
    let Some(tables) = toml::from_str::<Manifest>(source)?.workspace.lints else {
        return Ok((None, Vec::new()));
    };
    let conflicts = tables.conflicts();
    Ok((Some(tables.directives()), conflicts))
}

pub(super) fn package(
    source: &str,
) -> Result<(Selection, Vec<super::PriorityConflict>), PolicyError> {
    let tables = toml::from_str::<Manifest>(source)?.lints;
    if !tables.workspace {
        let conflicts = tables.conflicts();
        return Ok((Selection::Local(tables.directives()), conflicts));
    }
    if !tables.rust.is_empty() || !tables.clippy.is_empty() {
        return Err(PolicyError::Mixed);
    }
    Ok((Selection::Inherited, Vec::new()))
}

pub(super) fn priority_conflicts(
    source: &str,
) -> Result<Vec<super::PriorityConflict>, PolicyError> {
    let manifest = toml::from_str::<Manifest>(source)?;
    let mut conflicts = manifest.lints.conflicts();
    if let Some(workspace) = manifest.workspace.lints {
        conflicts.extend(workspace.conflicts());
    }
    Ok(conflicts)
}

impl Tables {
    fn conflicts(&self) -> Vec<super::PriorityConflict> {
        let mut conflicts = Vec::new();
        for (clippy, table) in [(false, &self.rust), (true, &self.clippy)] {
            let mut groups = Vec::new();
            let mut lints = Vec::new();
            for (name, setting) in table {
                if name.get_ref() == "warnings" {
                    continue;
                }
                let (level, priority) = match setting {
                    Setting::Short(level) => (*level, 0_i32),
                    Setting::Detailed {
                        level, priority, ..
                    } => (*level, *priority),
                };
                if is_group(name.get_ref(), clippy) {
                    groups.push((name, level, priority));
                } else {
                    lints.push((name, level, priority));
                }
            }
            for (group, level, priority) in groups {
                // Clippy uses the last conflicting individual lint in source order.
                if let Some((lint, _, _)) = lints
                    .iter()
                    .filter(|(_, other, rank)| priority == *rank && level != *other)
                    .max_by_key(|(name, _, _)| name.span().start)
                {
                    conflicts.push(super::PriorityConflict {
                        group: group.get_ref().to_owned(),
                        group_range: group.span(),
                        lint: lint.get_ref().to_owned(),
                        lint_range: lint.span(),
                    });
                }
            }
        }
        conflicts
    }
}

fn is_group(name: &str, clippy: bool) -> bool {
    if clippy {
        matches!(
            name,
            "all"
                | "cargo"
                | "complexity"
                | "correctness"
                | "default"
                | "deprecated"
                | "internal"
                | "internal_warn"
                | "nursery"
                | "pedantic"
                | "perf"
                | "restriction"
                | "style"
                | "suspicious"
        )
    } else {
        matches!(
            name,
            "future_incompatible"
                | "keyword_idents_2024"
                | "let_underscore"
                | "nonstandard_style"
                | "refining_impl_trait"
                | "rust_2018_idioms"
                | "rust_2024_compatibility"
                | "safe_packed_borrows"
                | "tail_expr_drop_order"
                | "unused"
        )
    }
}
