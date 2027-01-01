use std::{
    collections::{HashSet, HashMap},
    process::Command,
};
use cargo_metadata::{Metadata, MetadataCommand, DependencyKind};
use ra_ap_project_model::{
    ProjectWorkspace, ProjectWorkspaceKind, ManifestPath, CargoConfig, CargoWorkspace, Sysroot,
    ProjectJson,
};
use whippy_evidence::WorkspaceFeatures;

/// Use Cargo identities through the entire walk. Dependency names can be renamed.
fn restrict(graph: &mut Metadata, names: &[String]) -> anyhow::Result<()> {
    let mut requested = names.iter().map(String::as_str).collect::<HashSet<_>>();
    let members = graph.workspace_members.iter().collect::<HashSet<_>>();
    let seeds = graph
        .packages
        .iter()
        .filter(|p| members.contains(&p.id) && requested.remove(p.name.as_str()))
        .map(|p| &p.id)
        .collect::<HashSet<_>>();
    anyhow::ensure!(
        !seeds.is_empty() && requested.is_empty(),
        "missing requested workspace packages {requested:?}"
    );
    let resolve = graph
        .resolve
        .as_mut()
        .ok_or_else(|| anyhow::anyhow!("missing Cargo resolution"))?;
    let nodes = resolve
        .nodes
        .iter()
        .map(|node| (&node.id, node))
        .collect::<HashMap<_, _>>();
    let mut pending = seeds.iter().copied().collect::<Vec<_>>();
    let mut keep = HashSet::new();
    while let Some(id) = pending.pop() {
        if !keep.insert(id.clone()) {
            continue;
        }
        let node = nodes
            .get(id)
            .ok_or_else(|| anyhow::anyhow!("no resolution for {id}"))?;
        for dep in &node.deps {
            if seeds.contains(id)
                || dep.dep_kinds.is_empty()
                || dep
                    .dep_kinds
                    .iter()
                    .any(|kind| kind.kind != DependencyKind::Development)
            {
                pending.push(&dep.pkg);
            }
        }
    }
    graph.packages.retain(|pkg| keep.contains(&pkg.id));
    graph.workspace_members.retain(|id| keep.contains(id));
    resolve.nodes.retain(|node| keep.contains(&node.id));
    for node in &mut resolve.nodes {
        node.deps.retain(|dep| keep.contains(&dep.pkg));
        node.dependencies.retain(|id| keep.contains(id));
    }
    if resolve.root.as_ref().is_some_and(|id| !keep.contains(id)) {
        resolve.root = None;
    }
    Ok(())
}

pub(crate) fn project(
    manifest: &ManifestPath,
    config: &CargoConfig,
    names: &[String],
    features: WorkspaceFeatures,
) -> anyhow::Result<ProjectWorkspace> {
    let root = manifest.parent();
    let host = Command::new("rustc")
        .args(["--print", "host-tuple"])
        .current_dir(root)
        .output()?;
    anyhow::ensure!(
        host.status.success(),
        "host tuple query failed: {}",
        String::from_utf8_lossy(&host.stderr)
    );
    let mut options = vec![
        "--offline".into(),
        "--locked".into(),
        "--filter-platform".into(),
        String::from_utf8(host.stdout)?.trim().to_owned(),
    ];
    if features == WorkspaceFeatures::NoDefault {
        options.push("--no-default-features".into());
    }
    let graph = MetadataCommand::new()
        .current_dir(root)
        .other_options(options)
        .exec()?;
    supplied(manifest, config, names, graph)
}

pub(crate) fn supplied(
    manifest: &ManifestPath,
    config: &CargoConfig,
    names: &[String],
    mut graph: Metadata,
) -> anyhow::Result<ProjectWorkspace> {
    let root = manifest.parent();
    anyhow::ensure!(
        graph.workspace_root.as_str() == root.as_str() && graph.resolve.is_some(),
        "missing or mismatched host graph"
    );
    if !names.is_empty() {
        restrict(&mut graph, names)?;
    }
    let sysroot = Sysroot::discover(root, &config.extra_env);
    let data = serde_json::from_value(serde_json::json!({
        "sysroot":sysroot.root().map(ra_ap_paths::AbsPath::as_str),
        "sysroot_src":sysroot.rust_lib_src_root().map(ra_ap_paths::AbsPath::as_str),
        "crates":[]
    }))?;
    let mut project =
        ProjectWorkspace::load_inline(ProjectJson::new(None, root, data), config, &|_| {});
    project.kind = ProjectWorkspaceKind::Cargo {
        cargo: CargoWorkspace::new(graph, manifest.clone(), Default::default(), false),
        error: None,
        build_scripts: Default::default(),
        rustc: Err(None),
    };
    Ok(project)
}
