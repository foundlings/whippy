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
