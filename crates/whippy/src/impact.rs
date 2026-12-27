//! Reverse local dependency edges, including renamed and transitive dependencies.
use std::{
    collections::{BTreeSet, BTreeMap},
    path::Path,
};
use whippy_targets::Unit;

pub fn consumers(units: &[Unit<'_>], owners: &BTreeSet<usize>) -> BTreeSet<usize> {
    let mut reverse = BTreeMap::<&Path, Vec<&Path>>::new();
    let mut roots = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, unit) in units.iter().enumerate() {
        let package = unit.package;
        let Some(dir) = package.manifest_path.as_std_path().parent() else {
            continue;
        };
        if owners.contains(&index) {
            roots.push(dir);
        }
        if seen.insert(dir) {
            for path in package
                .dependencies
                .iter()
                .filter_map(|dep| dep.path.as_ref())
            {
                reverse.entry(path.as_std_path()).or_default().push(dir);
            }
        }
    }
    let mut affected = BTreeSet::new();
    while let Some(root) = roots.pop() {
        if affected.insert(root)
            && let Some(users) = reverse.get(root)
        {
            roots.extend(users);
        }
    }
    units
        .iter()
        .enumerate()
        .filter_map(|(i, u)| {
            u.package
                .manifest_path
                .as_std_path()
                .parent()
                .filter(|dir| affected.contains(dir))
                .map(|_| i)
        })
        .collect()
}
