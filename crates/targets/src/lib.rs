use std::{
    path::Path,
    process::{Command, ExitStatus},
};
use cargo_platform::Cfg;
use ra_ap_intern::Symbol;
use cargo_metadata::{Package, Target};
use ra_ap_cfg::CfgOptions;
use ra_ap_syntax::Edition;
use thiserror::Error;
use whippy_discovery::resolution::Resolution;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Ord, PartialOrd)]
pub enum Mode {
    Normal,
    Test,
}

pub struct Unit<'a> {
    pub package: &'a Package,
    pub target: &'a Target,
    pub mode: Mode,
    pub edition: Edition,
    pub options: CfgOptions,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("cannot run rustc --print cfg: {0}")]
    Launch(#[source] std::io::Error),
    #[error("rustc --print cfg exited with {status}: {stderr}")]
    Rustc { status: ExitStatus, stderr: String },
    #[error("invalid UTF-8 in rustc output: {0}")]
    Encoding(#[from] std::string::FromUtf8Error),
    #[error("invalid rustc cfg: {0}")]
    Predicate(#[from] cargo_platform::ParseError),
    #[error("unsupported Rust edition {0}")]
    Edition(cargo_metadata::Edition),
}

fn host_cfg(directory: &Path) -> Result<CfgOptions, ConfigError> {
    let output = Command::new("rustc")
        .current_dir(directory)
        .args(["--print", "cfg"])
        .output()
        .map_err(ConfigError::Launch)?;
    if !output.status.success() {
        return Err(ConfigError::Rustc {
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    let mut cfg = CfgOptions::default();
    cfg.insert_atom(Symbol::intern("clippy"));
    for line in String::from_utf8(output.stdout)?.lines() {
        match line.parse::<Cfg>()? {
            Cfg::Name(ident) => cfg.insert_atom(Symbol::intern(&ident.name)),
            Cfg::KeyPair(ident, value) => {
                cfg.insert_key_value(Symbol::intern(&ident.name), Symbol::intern(&value))
            },
        }
    }
    Ok(cfg)
}

fn modes(target: &Target) -> &'static [Mode] {
    if target.is_test() || target.is_bench() {
        &[Mode::Test]
    } else if target.test && !target.is_custom_build() {
        &[Mode::Normal, Mode::Test]
    } else {
        &[Mode::Normal]
    }
}

#[derive(PartialEq, Eq)]
pub struct Host(CfgOptions);

impl Host {
    pub fn query(workspace: &Resolution) -> Result<Self, ConfigError> {
        host_cfg(&workspace.root).map(Self)
    }
    pub fn units<'a>(&self, workspace: &'a Resolution) -> Result<Vec<Unit<'a>>, ConfigError> {
        let host = &self.0;
        let mut units = Vec::new();
        for member in &workspace.members {
            let mut package_cfg = host.clone();
            for feature in &member.features {
                package_cfg
                    .insert_key_value(Symbol::intern("feature"), Symbol::intern(feature.as_str()));
            }
            for target in member.enabled_targets() {
                let edition = target
                    .edition
                    .as_str()
                    .parse()
                    .map_err(|_error| ConfigError::Edition(target.edition))?;
                for &mode in modes(target) {
                    let mut options = package_cfg.clone();
                    if target.is_proc_macro() {
                        options.insert_atom(Symbol::intern("proc_macro"));
                    }
                    if mode == Mode::Test {
                        options.insert_atom(Symbol::intern("test"));
                    }
                    units.push(Unit {
                        package: &member.package,
                        target,
                        mode,
                        edition,
                        options,
                    });
                }
            }
        }
        Ok(units)
    }
}

pub fn host_units(workspace: &Resolution) -> Result<Vec<Unit<'_>>, ConfigError> {
    Host::query(workspace)?.units(workspace)
}

#[cfg(test)]
#[path = "tests/host.rs"]
mod tests;
