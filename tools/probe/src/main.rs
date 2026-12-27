use std::{collections::BTreeSet, io::Write, path::Path, time::Instant};

use ra_ap_hir::{AsAssocItem, AssocItemContainer, Crate, ModuleDef, Semantics};
use ra_ap_load_cargo::{LoadCargoConfig, ProcMacroServerChoice, load_workspace};
use ra_ap_project_model::{
    CargoConfig, ProjectManifest, ProjectWorkspace, ProjectWorkspaceKind, RustLibSource,
};
use ra_ap_syntax::{AstNode, ast};

fn main() -> anyhow::Result<()> {
    let root = std::env::args_os()
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("missing workspace"))?;
    let methods = probe(Path::new(&root))?;
    writeln!(std::io::stdout(), "resolved={methods:?}")?;
    Ok(())
}

fn probe(root: &Path) -> anyhow::Result<Vec<String>> {
    let cargo = CargoConfig {
        sysroot: Some(RustLibSource::Discover),
        metadata_extra_args: vec!["--offline".into()],
        ..CargoConfig::default()
    };
    let config = LoadCargoConfig {
        load_out_dirs_from_check: false,
        with_proc_macro_server: ProcMacroServerChoice::None,
        prefill_caches: false,
        num_worker_threads: 4,
        proc_macro_processes: 1,
    };
    let start = Instant::now();
    let path = root.canonicalize()?;
    let absolute = ra_ap_paths::AbsPathBuf::try_from(
        path.to_str()
            .ok_or_else(|| anyhow::anyhow!("non UTF-8 root"))?,
    )
    .map_err(|path| anyhow::anyhow!("expected absolute path: {path}"))?;
    let manifest = ProjectManifest::from_manifest_file(absolute.join("Cargo.toml"))?;
    let workspace = ProjectWorkspace::load(manifest, &cargo, &|_| {})?;
    let ProjectWorkspaceKind::Cargo {
        cargo: graph,
        error,
        ..
    } = &workspace.kind
    else {
        anyhow::bail!("expected a Cargo workspace");
    };
    if let Some(failure) = error {
        anyhow::bail!("incomplete dependency graph: {failure:#}");
    }
    anyhow::ensure!(
        !workspace.sysroot.is_rust_lib_src_empty(),
        "missing rust-src: {:?}",
        workspace.sysroot.error()
    );
    let members = graph
        .packages()
        .filter(|&package| graph[package].is_member)
        .count();
    writeln!(
        std::io::stdout(),
        "project={:?} members={members} packages={}",
        start.elapsed(),
        graph.packages().len()
    )?;
    let (db, vfs, _server) = load_workspace(workspace, &cargo.extra_env, &config)?;
    let elapsed = start.elapsed();
    let roots = Crate::all(&db)
        .into_iter()
        .filter(|krate| krate.origin(&db).is_local())
        .map(|krate| krate.root_file(&db))
        .collect::<BTreeSet<_>>();
    let mut roots = roots.into_iter().collect::<Vec<_>>();
    roots.sort_by_cached_key(|&file| vfs.file_path(file).to_string());
    anyhow::ensure!(!roots.is_empty(), "no local crate roots");
    writeln!(
        std::io::stdout(),
        "load={elapsed:?} files={} local_roots={}",
        vfs.iter().count(),
        roots.len()
    )?;
    let sema = Semantics::new(&db);
    let mut methods = Vec::new();
    for pass in ["first", "repeat"] {
        let start = Instant::now();
        methods.clear();
        for &file in roots.iter().take(32) {
            let source = sema.parse_guess_edition(file);
            let expanded = source
                .syntax()
                .descendants()
                .filter_map(ast::MacroCall::cast)
                .filter_map(|call| sema.expand_macro_call(&call).map(|expanded| expanded.value));
            for node in std::iter::once(source.syntax().clone()).chain(expanded) {
                for call in node.descendants().filter_map(ast::MethodCallExpr::cast) {
                    let Some(function) = sema.resolve_method_call(&call) else {
                        continue;
                    };
                    let Some(item) = function.as_assoc_item(&db) else {
                        continue;
                    };
                    let AssocItemContainer::Impl(owner) = item.container(&db) else {
                        continue;
                    };
                    let Some(adt) = owner.self_ty(&db).as_adt() else {
                        continue;
                    };
                    let edition = adt.module(&db).krate(&db).edition(&db);
                    if let Some(path) = ModuleDef::Adt(adt).canonical_path(&db, edition) {
                        methods.push(format!(
                            "{path}::{}",
                            function.name(&db).display(&db, edition)
                        ));
                    }
                }
            }
        }
        writeln!(
            std::io::stdout(),
            "{pass}={:?} methods={}",
            start.elapsed(),
            methods.len()
        )?;
    }
    Ok(methods)
}

#[cfg(test)]
#[path = "tests/load.rs"]
mod tests;
