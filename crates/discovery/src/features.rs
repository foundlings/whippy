use std::collections::{BTreeSet, HashMap};
use cargo_metadata::{Package, FeatureName};

pub(crate) enum Selection {
    Declared(Vec<Vec<FeatureName>>),
    Resolve,
}

/// All members are roots for a workspace scan. Propagate their default features
/// and unconditional requests along path edges, including renamed dependencies.
pub(crate) fn select(packages: &[Package]) -> Selection {
    let local = packages
        .iter()
        .filter_map(|p| p.manifest_path.parent().map(|dir| (dir, p)))
        .collect::<HashMap<_, _>>();
    let mut work = Vec::new();
    for package in packages {
        if package.features.contains_key("default") {
            work.push((package, "default"));
        }
        for dep in &package.dependencies {
            if dep.features.is_empty() {
                continue;
            }
            let Some(target) = dep.path.as_deref().and_then(|dir| local.get(dir)) else {
                continue;
            };
            if dep.optional || dep.target.is_some() {
                return Selection::Resolve;
            }
            work.extend(dep.features.iter().map(|name| (*target, name.as_str())));
        }
    }
    let mut enabled = HashMap::<_, BTreeSet<&str>>::new();
    while let Some((package, name)) = work.pop() {
        if !enabled.entry(&package.id).or_default().insert(name) {
            continue;
        }
        let Some(edges) = package.features.get(name) else {
            return Selection::Resolve;
        };
        for edge in edges {
            if edge.starts_with("dep:") {
                continue;
            }
            let Some((alias, feature)) = edge.split_once('/') else {
                work.push((package, edge.as_str()));
                continue;
            };
            for dep in package.dependencies.iter().filter(|dep| {
                dep.rename.as_deref().unwrap_or(&dep.name) == alias.trim_end_matches('?')
            }) {
                let Some(target) = dep.path.as_deref().and_then(|dir| local.get(dir)) else {
                    continue;
                };
                if dep.target.is_some() || alias.ends_with('?') {
                    return Selection::Resolve;
                }
                work.push((*target, feature));
            }
            if !alias.ends_with('?') && package.features.contains_key(alias) {
                work.push((package, alias));
            }
        }
    }
    Selection::Declared(
        packages
            .iter()
            .map(|p| {
                enabled
                    .remove(&p.id)
                    .into_iter()
                    .flatten()
                    .map(|name| FeatureName::new(name.to_owned()))
                    .collect()
            })
            .collect(),
    )
}
