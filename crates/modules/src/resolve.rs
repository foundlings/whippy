use std::path::{Path, PathBuf};
use crate::{ModuleError, ModuleName, declarations::Override};

pub(crate) struct Scope {
    relative: PathBuf,
    ordinary: PathBuf,
}

impl Scope {
    pub fn root(path: &Path) -> Self {
        Self::directory(path.parent().unwrap_or(Path::new("")).to_owned())
    }

    fn directory(directory: PathBuf) -> Self {
        Self {
            relative: directory.clone(),
            ordinary: directory,
        }
    }

    fn override_path(&self, paths: &[&Override]) -> Result<Option<PathBuf>, ModuleError> {
        match paths {
            [] => Ok(None),
            [single] => single
                .path
                .as_ref()
                .map(|path| Some(self.relative.join(path)))
                .map_err(|range| ModuleError::InvalidPath { range: *range }),
            [_, second, ..] => Err(ModuleError::InvalidPath {
                range: second.range,
            }),
        }
    }

    pub fn inline(&self, name: &ModuleName, paths: &[&Override]) -> Result<Self, ModuleError> {
        let directory = self
            .override_path(paths)?
            .unwrap_or_else(|| self.ordinary.join(&name.0));
        Ok(Self::directory(directory))
    }

    pub fn external(
        &self,
        name: &ModuleName,
        paths: &[&Override],
    ) -> Result<(PathBuf, Self), ModuleError> {
        if let Some(path) = self.override_path(paths)? {
            let scope = Self::root(&path);
            return Ok((path, scope));
        }
        let ordinary = self.ordinary.join(&name.0);
        let file = ordinary.with_extension("rs");
        let directory_module = ordinary.join("mod.rs");
        match (exists(&file)?, exists(&directory_module)?) {
            (true, true) => Err(ModuleError::Ambiguous {
                file,
                directory_module,
            }),
            (false, true) => Ok((directory_module, Self::directory(ordinary))),
            (true, false) => Ok((
                file,
                Self {
                    relative: self.ordinary.clone(),
                    ordinary,
                },
            )),
            (false, false) => Err(ModuleError::Inspect {
                path: file,
                source: std::io::ErrorKind::NotFound.into(),
            }),
        }
    }
}

fn exists(path: &Path) -> Result<bool, ModuleError> {
    path.try_exists().map_err(|source| ModuleError::Inspect {
        path: path.to_owned(),
        source,
    })
}
