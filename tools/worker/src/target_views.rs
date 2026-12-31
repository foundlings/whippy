//! Retry ambiguous files in the dependency graph of their named binary target.
use std::collections::BTreeMap;
use ra_ap_base_db::{CrateBuilderId, CrateGraphBuilder, ProcMacroLoadingError, TargetKind};
use ra_ap_ide_db::{ChangeWithProcMacros, RootDatabase};
use ra_ap_project_model::ProjectWorkspaceKind;
use ra_ap_vfs::{FileExcluded, VfsPath};
use whippy_evidence::{Gap, Query, Response};
use crate::{parallel::Group, reach::Reach, snapshot::Snapshot};

pub(crate) fn apply_graph(
    db: &mut RootDatabase,
    graph: CrateGraphBuilder,
    proc_macros: impl IntoIterator<Item = CrateBuilderId>,
) {
    let mut change = ChangeWithProcMacros::default();
    change.set_crate_graph(graph);
    change.set_proc_macros(
        proc_macros
            .into_iter()
            .map(|id| (id, Err(ProcMacroLoadingError::Disabled)))
            .collect(),
    );
    db.apply_change(change);
}

fn binary_root(snapshot: &Snapshot, package: &str, target: &str) -> Option<ra_ap_vfs::FileId> {
    let ProjectWorkspaceKind::Cargo { cargo, .. } = &snapshot.project.kind else {
        return None;
    };
    let mut roots = cargo
        .packages()
        .filter(|&id| cargo[id].is_local && cargo[id].name == package)
        .flat_map(|id| cargo[id].targets.iter())
        .map(|&id| &cargo[id])
        .filter(|entry| entry.name == target && entry.kind == TargetKind::Bin)
        .map(|entry| &entry.root);
    let root = roots.next()?;
    if roots.next().is_some() {
        return None;
    }
    match snapshot.vfs.file_id(&VfsPath::from(root.clone())) {
        Some((file, FileExcluded::No)) => Some(file),
        Some((_, FileExcluded::Yes)) | None => None,
    }
}

fn crate_at(graph: &CrateGraphBuilder, root: ra_ap_vfs::FileId) -> Option<CrateBuilderId> {
    let mut matching = graph
        .iter()
        .filter(|&id| graph[id].basic.root_file_id == root);
    let found = matching.next()?;
    matching.next().is_none().then_some(found)
}

pub(crate) fn retry(
    snapshot: &mut Snapshot,
    reach: &Reach,
    work: &[Group<'_>],
    replies: &mut [Option<Response>],
) {
    let mut targets = BTreeMap::<(&str, &str), Vec<(usize, &Query)>>::new();
    for &(index, query) in work.iter().flatten() {
        if matches!(
            replies.get(index),
            Some(Some(Response::Unavailable {
                gap: Gap::Ambiguous
            }))
        ) {
            targets
                .entry((&query.unit.package, &query.unit.target))
                .or_default()
                .push((index, query));
        }
    }
    if targets.is_empty() {
        return;
    }
    let timer = std::time::Instant::now();
    let (graph, proc_macros) = snapshot.crate_graph();
    // Leave ambiguous replies untouched if a disabled macro cannot be indexed.
    let Ok(macro_indices) = proc_macros
        .iter()
        .map(|id| usize::try_from(id.into_raw().into_u32()))
        .collect::<Result<Vec<_>, _>>()
    else {
        return;
    };
    let mut isolated = false;
    for ((package, target), group) in targets {
        let Some(root) = binary_root(snapshot, package, target) else {
            continue;
        };
        let Some(owner) = crate_at(&graph, root) else {
            continue;
        };
        let keep = graph.transitive_deps(owner).collect::<Vec<_>>();
        let mut slice = graph.clone();
        let remapped = slice.remove_crates_except(&keep);
        let disabled = macro_indices
            .iter()
            .filter_map(|&index| remapped.get(index).copied().flatten());
        apply_graph(&mut snapshot.db, slice, disabled);
        isolated = true;
        let mut cache = crate::view::Cache::default();
        let view = snapshot.view();
        for (index, query) in group {
            if let Some(slot) = replies.get_mut(index) {
                *slot = Some(view.respond(query, reach, &mut cache));
            }
        }
        crate::trace::phase(timer, "isolated binary evidence answered");
    }
    if isolated {
        apply_graph(&mut snapshot.db, graph, proc_macros);
    }
}
