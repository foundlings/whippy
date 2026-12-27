use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
};
use rayon::prelude::*;
use blake3::{Hash, Hasher};
use crate::DiscoveryError;

fn read_error(path: &Path) -> impl FnOnce(io::Error) -> DiscoveryError + '_ {
    |source| DiscoveryError::Input {
        path: path.to_owned(),
        source,
    }
}

fn wildcard(path: &Path) -> bool {
    path.as_os_str()
        .as_encoded_bytes()
        .iter()
        .any(|c| matches!(c, b'*' | b'?' | b'['))
}

/// A leaf wildcard depends on the entries in its parent. More complex patterns
/// require Cargo discovery on each request.
pub(crate) fn watches(root: &Path) -> Result<Option<BTreeSet<PathBuf>>, DiscoveryError> {
    let manifest = root.join("Cargo.toml");
    let text = fs::read_to_string(&manifest).map_err(read_error(&manifest))?;
    let table: toml::Table = toml::from_str(&text).map_err(|source| DiscoveryError::Manifest {
        path: manifest,
        source: Box::new(source),
    })?;
    let members = table
        .get("workspace")
        .and_then(|t| t.get("members"))
        .and_then(toml::Value::as_array);
    let mut dirs = BTreeSet::new();
    for name in members
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str)
    {
        let path = Path::new(name);
        if !wildcard(path) {
            continue;
        }
        let Some(parent) = path.parent() else {
            return Ok(None);
        };
        if wildcard(parent) || name.contains("**") {
            return Ok(None);
        }
        dirs.insert(root.join(parent));
    }
    Ok(Some(dirs))
}

fn field(hash: &mut Hasher, bytes: &[u8]) {
    hash.update(&bytes.len().to_le_bytes());
    hash.update(bytes);
}

fn contents(hash: &mut Hasher, path: &Path) -> io::Result<()> {
    field(hash, path.as_os_str().as_encoded_bytes());
    if path.try_exists()? {
        hash.update(&[1]);
        field(hash, &fs::read(path)?);
    } else {
        hash.update(&[0]);
    }
    Ok(())
}

fn entries(hash: &mut Hasher, dir: &Path, leaf: &str) -> io::Result<()> {
    field(hash, dir.as_os_str().as_encoded_bytes());
    if !dir.try_exists()? {
        return Ok(());
    }
    let mut paths = fs::read_dir(dir)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()?;
    paths.sort_unstable();
    for path in paths {
        field(hash, path.as_os_str().as_encoded_bytes());
        if fs::metadata(&path)?.is_dir() {
            hash.update(&[1, u8::from(path.join(leaf).try_exists()?)]);
        } else {
            hash.update(&[0]);
        }
    }
    Ok(())
}

fn package(manifest: &Path) -> io::Result<Hash> {
    let dir = manifest.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut hash = Hasher::new();
    contents(&mut hash, manifest)?;
    for path in ["build.rs", "src/main.rs", "src/lib.rs"] {
        hash.update(&[u8::from(dir.join(path).try_exists()?)]);
    }
    for name in ["src/bin", "examples", "tests", "benches"] {
        entries(&mut hash, &dir.join(name), "main.rs")?;
    }
    Ok(hash.finalize())
}

pub(crate) fn digest<'a>(
    root: &Path,
    manifests: impl IndexedParallelIterator<Item = &'a Path>,
    dirs: &BTreeSet<PathBuf>,
) -> Result<Hash, DiscoveryError> {
    let mut hash = Hasher::new();
    let mut files = vec![root.join("Cargo.toml"), root.join("Cargo.lock")];
    for ancestor in root.ancestors() {
        for name in [
            ".cargo/config",
            ".cargo/config.toml",
            "rust-toolchain",
            "rust-toolchain.toml",
        ] {
            files.push(ancestor.join(name));
        }
    }
    if let Some(home) = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|dir| dir.join(".cargo")))
    {
        files.extend([home.join("config"), home.join("config.toml")]);
    }
    for path in files {
        contents(&mut hash, &path).map_err(read_error(&path))?;
    }
    for dir in dirs {
        entries(&mut hash, dir, "Cargo.toml").map_err(read_error(dir))?;
    }
    let parts = manifests
        .map(|path| package(path).map_err(read_error(path)))
        .collect::<Result<Vec<_>, _>>()?;
    for part in parts {
        hash.update(part.as_bytes());
    }
    Ok(hash.finalize())
}
