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
    rust: BTreeMap<String, Setting>,
    clippy: BTreeMap<String, Setting>,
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

pub(super) fn workspace(source: &str) -> Result<Option<Directives>, PolicyError> {
    Ok(toml::from_str::<Manifest>(source)?
        .workspace
        .lints
        .map(Tables::directives))
}

pub(super) fn package(source: &str) -> Result<Selection, PolicyError> {
    let tables = toml::from_str::<Manifest>(source)?.lints;
    if !tables.workspace {
        return Ok(Selection::Local(tables.directives()));
    }
    if !tables.rust.is_empty() || !tables.clippy.is_empty() {
        return Err(PolicyError::Mixed);
    }
    Ok(Selection::Inherited)
}

pub(super) fn priority_conflicts(source: &str) -> Result<Vec<super::PriorityConflict>, PolicyError> {
    let manifest = toml::from_str::<Manifest>(source)?;
    let mut conflicts = Vec::new();
    let mut sections = vec![
        ("lints.rust", &manifest.lints.rust),
        ("lints.clippy", &manifest.lints.clippy),
    ];
    if let Some(workspace) = &manifest.workspace.lints {
        sections.push(("workspace.lints.rust", &workspace.rust));
        sections.push(("workspace.lints.clippy", &workspace.clippy));
    }
    for (section, tables) in sections {
        let clippy = section.ends_with("clippy");
        let mut groups = Vec::new();
        let mut lints = Vec::new();
        for (name, setting) in tables {
            if name == "warnings" {
                continue;
            }
            let (level, priority) = match setting {
                Setting::Short(level) => (*level, 0),
                Setting::Detailed { level, priority, .. } => (*level, *priority),
            };
            if is_group(name, clippy) {
                groups.push((name, level, priority));
            } else {
                lints.push((name, level, priority));
            }
        }
        for (group, group_level, group_priority) in groups {
            for (lint, lint_level, lint_priority) in &lints {
                if group_priority == *lint_priority && group_level != *lint_level
                    && let (Some(group_range), Some(lint_range)) = (
                        key_range(source, section, group),
                        key_range(source, section, lint),
                    )
                {
                    conflicts.push(super::PriorityConflict {
                        group: group.clone(),
                        group_range,
                        lint: (*lint).clone(),
                        lint_range,
                    });
                    break;
                }
            }
        }
    }
    Ok(conflicts)
}

fn is_group(name: &str, clippy: bool) -> bool {
    if clippy {
        matches!(
            name,
            "all" | "cargo" | "complexity" | "correctness" | "default" | "deprecated"
                | "internal" | "internal_warn" | "nursery" | "pedantic" | "perf"
                | "restriction" | "style" | "suspicious"
        )
    } else {
        matches!(
            name,
            "future_incompatible" | "keyword_idents_2024" | "let_underscore"
                | "nonstandard_style" | "refining_impl_trait" | "rust_2018_idioms"
                | "rust_2024_compatibility" | "safe_packed_borrows" | "tail_expr_drop_order"
                | "unused"
        )
    }
}

fn key_range(source: &str, section: &str, name: &str) -> Option<std::ops::Range<usize>> {
    let header = format!("[{section}]");
    let mut offset = 0usize;
    let mut inside = false;
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if inside {
                return None;
            }
            inside = trimmed == header;
        } else if inside {
            if let Some((key, _)) = line.split_once('=') {
                let key = key.trim();
                if key.trim_matches('"') == name {
                    let start = offset + line.find(key)?;
                    return Some(start..start + key.len());
                }
            }
        }
        offset = offset.checked_add(line.len())?;
    }
    None
}
