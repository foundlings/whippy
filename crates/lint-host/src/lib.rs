//! Loads explicitly trusted native lint libraries through the checked v1 ABI.

#[cfg(unix)]
pub mod inventory;
#[cfg(unix)]
pub mod auxiliary;
use libloading::Library;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use stabby::libloading::StabbyLibrary;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};
use tempfile::NamedTempFile;
use thiserror::Error;
use whippy_lint_api::semantic::{PlanAccess, PlanResult};
use whippy_lint_api::syntax::SyntaxAccess;
use whippy_lint_api::{Baseline, Batch, Contract, Descriptor, Finding, Fix, Input, Row, Scope, Status};

const MAX_LIBRARIES: usize = 128;
const MAX_RULES_PER_LIBRARY: u32 = 256;
const MAX_FINDINGS: u32 = 4096;
const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;
const MAX_ROW_BYTES: usize = 1024 * 1024;
const MAX_TOTAL_OUTPUT_BYTES: usize = 16 * 1024 * 1024;
const MAX_SELECTOR_BYTES: usize = 4096;
const MAX_SELECTORS: usize = 64;
const SYNTAX: u64 = 4;
const AUXILIARY: u64 = 8;
const UNIT: u64 = 16;
const WORKSPACE: u64 = 32;
const TARGETS: u64 = 128;
const SEMANTIC: u64 = 64;
type PlanEntry = extern "C" fn(u32, PlanAccess) -> PlanResult;
const HOST_CAPABILITIES: u64 = 3
    | SYNTAX
    | SEMANTIC
    | UNIT
    | if cfg!(unix) {
        AUXILIARY | WORKSPACE | TARGETS
    } else {
        0
    };
type SyntaxEntry = unsafe extern "C" fn(Input, SyntaxAccess) -> Batch;

type DescriptorEntry = extern "C" fn(u32) -> Descriptor;
type ContractEntry = extern "C" fn(u32) -> Contract;
type ScanEntry = unsafe extern "C" fn(Input) -> Batch;
type ReadEntry = unsafe extern "C" fn(u64, u32, *mut u8, usize) -> Row;
type ReleaseEntry = extern "C" fn(u64) -> Status;

#[derive(Debug, Error)]
pub enum Error {
    #[error("native lint file operation failed: {0}")]
    ManifestIo(#[from] std::io::Error),
    #[error("trusted manifest is invalid: {0}")]
    Manifest(String),
    #[error("native library is outside the trusted path policy: {0}")]
    LibraryPath(PathBuf),
    #[error("native library digest does not match: {0}")]
    Digest(PathBuf),
    #[error("native library could not be loaded or its ABI is incompatible")]
    Abi,
    #[error("native library is missing the checked per-rule contract export")]
    MissingContractExport,
    #[error("native library per-rule contract has an incompatible ABI layout")]
    WrongContractLayout,
    #[error("native library requires unsupported contract bits {bits:#x}")]
    UnsupportedRequiredBits { bits: u64 },
    #[error("native library contract metadata disagrees with its descriptor")]
    InconsistentContract,
    #[error("native lint scope {scope:?} is not supported by the file scanner")]
    UnsupportedScope { scope: Scope },
    #[error("native library descriptor is invalid")]
    Descriptor,
    #[error("native library rejected a scan with status {0:?}")]
    ScanStatus(Status),
    #[error("native semantic plan cancelled")]
    PlanCancelled,
    #[error("native library output is invalid")]
    Output,
    #[error("input or output exceeds the host limit")]
    Limit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Level {
    Allow,
    Warn,
    Deny,
    Forbid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Workspace {
    Targets,
    Full,
    Join(std::num::NonZeroU32),
}

fn workspace_contract(
    scope: Scope,
    descriptor: u64,
    contract: u64,
    inputs: &[String],
) -> Result<Option<Workspace>, Error> {
    if (descriptor | contract) & TARGETS != 0 {
        let required = TARGETS | WORKSPACE | 2;
        if scope != Scope::Workspace
            || descriptor & required != required
            || contract & required != required
            || inputs != ["sources"]
        {
            return Err(Error::InconsistentContract);
        }
        return Ok(Some(Workspace::Targets));
    }
    if (descriptor | contract) & WORKSPACE == 0 {
        return Ok(None);
    }
    if scope != Scope::Workspace
        || [descriptor, contract]
            .iter()
            .any(|bits| bits & (WORKSPACE | 2) != (WORKSPACE | 2))
    {
        return Err(Error::InconsistentContract);
    }
    if !inputs.iter().any(|s| s == "sources") {
        return Err(Error::InconsistentContract);
    }
    if inputs.len() == 1 {
        return Ok(Some(Workspace::Full));
    }
    let version = inputs
        .iter()
        .find_map(|s| s.strip_prefix("facts.v"))
        .ok_or(Error::InconsistentContract)?;
    if inputs.len() != 2 || version.starts_with('0') {
        return Err(Error::InconsistentContract);
    }
    Ok(Some(Workspace::Join(
        version
            .parse()
            .map_err(|_cause| Error::InconsistentContract)?,
    )))
}

pub struct Rule {
    pub id: String,
    pub level: Level,
    pub scope: Scope,
    pub baseline: Baseline,
    pub schema: u32,
    pub inputs: Vec<String>,
    pub inventory: Option<Inventory>,
    pub auxiliary: Option<Auxiliary>,
    pub groups: Vec<String>,
    options: String,
    index: u32,
    library: Arc<LoadedLibrary>,
    syntax: Option<SyntaxEntry>,
    planner: Option<PlanEntry>,
    unit: bool,
    workspace: Option<Workspace>,
    targets: Option<targets::Operations>,
}

impl Rule {
    pub fn needs_semantics(&self) -> bool {
        self.planner.is_some()
    }

    pub fn plan(&self, access: PlanAccess) -> Result<(), Error> {
        let planner = self.planner.ok_or(Error::InconsistentContract)?;
        match planner(self.index, access) {
            PlanResult::Submit => Ok(()),
            PlanResult::Cancelled => Err(Error::PlanCancelled),
            PlanResult::Failed(status) => Err(Error::ScanStatus(status)),
        }
    }

    #[must_use]
    pub fn needs_syntax(&self) -> bool {
        self.syntax.is_some()
    }

    #[must_use]
    pub fn needs_unit(&self) -> bool {
        self.unit
    }

    pub fn scan(&self, path: &str, source: &str, facts: &str) -> Result<Vec<Finding>, Error> {
        self.scan_with_syntax(path, source, facts, None)
    }

    pub fn scan_unit(
        &self,
        scope: Scope,
        path: &str,
        source: &str,
        facts: &str,
    ) -> Result<Vec<Finding>, Error> {
        if !self.unit || scope != self.scope || !matches!(scope, Scope::Crate | Scope::Manifest) {
            return Err(Error::UnsupportedScope { scope });
        }
        self.scan_input(path, source, facts, None)
    }

    #[must_use]
    pub fn workspace(&self) -> Option<Workspace> {
        self.workspace
    }

    pub fn scan_workspace(
        &self,
        path: &str,
        source: &str,
        facts: &str,
    ) -> Result<Vec<Finding>, Error> {
        if !matches!(self.workspace, Some(Workspace::Full | Workspace::Join(_)))
            || self.scope != Scope::Workspace
        {
            return Err(Error::UnsupportedScope { scope: self.scope });
        }
        self.scan_input(path, source, facts, None)
    }

    pub fn scan_with_syntax(
        &self,
        path: &str,
        source: &str,
        facts: &str,
        access: Option<SyntaxAccess>,
    ) -> Result<Vec<Finding>, Error> {
        if self.scope != Scope::File {
            return Err(Error::UnsupportedScope { scope: self.scope });
        }
        self.scan_input(path, source, facts, access)
    }

    #[expect(
        unsafe_code,
        reason = "Invoke checked entries with synchronous borrowed inputs"
    )]
    fn scan_input(
        &self,
        path: &str,
        source: &str,
        facts: &str,
        access: Option<SyntaxAccess>,
    ) -> Result<Vec<Finding>, Error> {
        if path.len() > MAX_INPUT_BYTES
            || source.len() > MAX_INPUT_BYTES
            || facts.len() > MAX_INPUT_BYTES
            || self.options.len() > MAX_INPUT_BYTES
        {
            return Err(Error::Limit);
        }
        let input = Input::new(self.index, path, source, &self.options, facts);
        // SAFETY: The checked entry and every borrowed buffer remain live
        // through this synchronous invocation. Node handles are opaque IDs.
        let batch = match (self.syntax, access) {
            (Some(entry), Some(access)) => unsafe { entry(input, access) },
            (None, None) => unsafe { (self.library.scan)(input) },
            _ => return Err(Error::ScanStatus(Status::Unsupported)),
        };
        self.library.finish(batch, source)
    }
}

struct LoadedLibrary {
    scan: ScanEntry,
    read: ReadEntry,
    release: ReleaseEntry,
    _library: Library,
    _private_copy: NamedTempFile,
}

impl LoadedLibrary {
    #[expect(unsafe_code, reason = "Invoke only the checked native v1 exports")]
    fn finish(&self, batch: Batch, source: &str) -> Result<Vec<Finding>, Error> {
        let (read, release) = (self.read, self.release);
        if batch.status != Status::Ok {
            return Err(Error::ScanStatus(batch.status));
        }
        let read_row = |handle, row_index, output: *mut u8, length| {
            // SAFETY: The caller supplies an exclusively borrowed output buffer.
            unsafe { read(handle, row_index, output, length) }
        };
        let result = self.read_batch(&batch, source, &read_row);
        let released = release(batch.handle);
        if released != Status::Ok {
            return Err(Error::Output);
        }
        result
    }

    fn read_batch(
        &self,
        batch: &Batch,
        source: &str,
        read: &impl Fn(u64, u32, *mut u8, usize) -> Row,
    ) -> Result<Vec<Finding>, Error> {
        if batch.count > MAX_FINDINGS {
            return Err(Error::Limit);
        }
        let count = usize::try_from(batch.count).map_err(|_cause| Error::Limit)?;
        let mut findings = Vec::with_capacity(count);
        let mut total = 0_usize;
        let mut bytes = vec![0_u8; if count == 0 { 0 } else { MAX_ROW_BYTES }];
        for row_index in 0..batch.count {
            let row = read(batch.handle, row_index, bytes.as_mut_ptr(), bytes.len());
            if row.status != Status::Ok {
                return Err(Error::Output);
            }
            let start = usize::try_from(row.start).map_err(|_cause| Error::Output)?;
            let end = usize::try_from(row.end).map_err(|_cause| Error::Output)?;
            source.get(start..end).ok_or(Error::Output)?;
            findings.push(decode_text(row, &bytes, &mut total)?);
        }
        Ok(findings)
    }
}

fn decode_text(row: Row, bytes: &[u8], total: &mut usize) -> Result<Finding, Error> {
    let message_len = usize::try_from(row.message_len).map_err(|_cause| Error::Output)?;
    let replacement_len = usize::try_from(row.replacement_len).map_err(|_cause| Error::Output)?;
    let split = message_len
        .checked_add(replacement_len)
        .ok_or(Error::Output)?;
    if split > bytes.len() || (row.fix == Fix::None && replacement_len != 0) {
        return Err(Error::Output);
    }
    *total = total.checked_add(split).ok_or(Error::Limit)?;
    if *total > MAX_TOTAL_OUTPUT_BYTES {
        return Err(Error::Limit);
    }
    let message = std::str::from_utf8(bytes.get(..message_len).ok_or(Error::Output)?)
        .map_err(|_cause| Error::Output)?
        .to_owned();
    let replacement = std::str::from_utf8(bytes.get(message_len..split).ok_or(Error::Output)?)
        .map_err(|_cause| Error::Output)?
        .to_owned();
    Ok(Finding {
        start: row.start,
        end: row.end,
        message,
        replacement,
        fix: row.fix,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    libraries: Vec<ManifestLibrary>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestLibrary {
    path: PathBuf,
    sha256: String,
    rules: Vec<ManifestRule>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestRule {
    id: String,
    level: String,
    #[serde(default)]
    options: String,
    inventory: Option<Inventory>,
    auxiliary: Option<Auxiliary>,
}

#[derive(Deserialize, Debug, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct Auxiliary {
    #[serde(default)]
    pub files: Vec<PathBuf>,
    #[serde(default)]
    pub directories: Vec<PathBuf>,
}

/// Explicit per-rule source selection, pinned when the trusted manifest loads.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    pub roots: Vec<PathBuf>,
    #[serde(default)]
    pub exclude: Vec<PathBuf>,
    pub edition: RustEdition,
}

#[derive(Deserialize, Clone, Copy)]
pub enum RustEdition {
    #[serde(rename = "2015")]
    E2015,
    #[serde(rename = "2018")]
    E2018,
    #[serde(rename = "2021")]
    E2021,
    #[serde(rename = "2024")]
    E2024,
}

#[expect(
    unsafe_code,
    reason = "Map only explicitly trusted digest-pinned libraries"
)]
pub fn load(manifest: &Path, root: &Path) -> Result<Vec<Rule>, Error> {
    let root = root.canonicalize().map_err(Error::ManifestIo)?;
    let trusted_manifest = manifest.canonicalize().map_err(Error::ManifestIo)?;
    if !manifest.is_absolute() || trusted_manifest.starts_with(&root) {
        return Err(Error::LibraryPath(trusted_manifest));
    }
    let manifest_bytes = read_bounded(&trusted_manifest, 1024 * 1024)?;
    let config: Manifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|error| Error::Manifest(error.to_string()))?;
    if config.libraries.len() > MAX_LIBRARIES {
        return Err(Error::Limit);
    }
    let mut all_ids = std::collections::HashSet::new();
    let mut library_paths = std::collections::HashSet::new();
    let mut selected = Vec::new();
    for item in config.libraries {
        if item.rules.is_empty()
            || u32::try_from(item.rules.len()).map_err(|_cause| Error::Limit)?
                > MAX_RULES_PER_LIBRARY
        {
            return Err(Error::Descriptor);
        }
        let canonical = item.path.canonicalize().map_err(Error::ManifestIo)?;
        if !item.path.is_absolute() || canonical.starts_with(&root) {
            return Err(Error::LibraryPath(canonical));
        }
        if !library_paths.insert(canonical.clone()) {
            return Err(Error::Manifest("duplicate native library path".into()));
        }
        if item.sha256.len() != 64
            || !item
                .sha256
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        {
            return Err(Error::Manifest(
                "sha256 must be 64 lowercase hexadecimal characters".into(),
            ));
        }
        let bytes = read_bounded(&canonical, 256 * 1024 * 1024)?;
        let digest = format!("{:x}", Sha256::digest(&bytes));
        if digest != item.sha256 {
            return Err(Error::Digest(canonical));
        }
        let mut private_copy = NamedTempFile::new().map_err(Error::ManifestIo)?;
        private_copy.write_all(&bytes).map_err(Error::ManifestIo)?;
        private_copy.flush().map_err(Error::ManifestIo)?;
        // SAFETY: The manifest explicitly trusts this digest-pinned library.
        // Native code runs with host privileges, as documented by the ABI.
        let library = unsafe { Library::new(private_copy.path()) }.map_err(|_cause| Error::Abi)?;
        // SAFETY: Validate the complete interface before admitting any rule.
        // Keep the owning mapping alive for as long as its callbacks can run.
        let (scan, read, release) = unsafe {
            (
                *library
                    .get_stabbied::<ScanEntry>(b"whippy_scan_v1")
                    .map_err(|_cause| Error::Abi)?,
                *library
                    .get_stabbied::<ReadEntry>(b"whippy_read_v1")
                    .map_err(|_cause| Error::Abi)?,
                *library
                    .get_stabbied::<ReleaseEntry>(b"whippy_release_v1")
                    .map_err(|_cause| Error::Abi)?,
            )
        };
        let loaded = Arc::new(LoadedLibrary {
            scan,
            read,
            release,
            _library: library,
            _private_copy: private_copy,
        });
        // SAFETY: Stabby validates the descriptor export's ABI before it runs.
        let descriptor_entry = unsafe {
            loaded
                ._library
                .get_stabbied::<DescriptorEntry>(b"whippy_lints_v1")
                .map_err(|_cause| Error::Abi)?
        };
        let first = descriptor_entry(0);
        if first.major != 1 || first.rules == 0 || first.rules > MAX_RULES_PER_LIBRARY {
            return Err(Error::InconsistentContract);
        }
        if first.required & !HOST_CAPABILITIES != 0 {
            return Err(Error::UnsupportedRequiredBits {
                bits: first.required & !HOST_CAPABILITIES,
            });
        }
        if u32::try_from(item.rules.len()).map_err(|_cause| Error::Limit)? > first.rules {
            return Err(Error::InconsistentContract);
        }
        let mut raw_descriptors =
            Vec::with_capacity(usize::try_from(first.rules).map_err(|_cause| Error::Limit)?);
        let mut descriptor_ids = std::collections::HashSet::new();
        for index in 0..first.rules {
            let descriptor = descriptor_entry(index);
            let id = descriptor.rule.to_string();
            validate_id(&id)?;
            if descriptor.major != 1
                || descriptor.rules != first.rules
                || !descriptor_ids.insert(id.clone())
            {
                return Err(Error::InconsistentContract);
            }
            if descriptor.required & !HOST_CAPABILITIES != 0 {
                return Err(Error::UnsupportedRequiredBits {
                    bits: descriptor.required & !HOST_CAPABILITIES,
                });
            }
            raw_descriptors.push((index, id, descriptor.schema, descriptor.required));
        }
        let syntax_entry = if raw_descriptors
            .iter()
            .any(|(_, _, _, required)| required & SYNTAX != 0)
        {
            // SAFETY: Stabby checks the full operation signature and each
            // selected rule retains the library mapping.
            Some(unsafe {
                *loaded
                    ._library
                    .get_stabbied::<SyntaxEntry>(b"whippy_scan_syntax_v1")
                    .map_err(|_cause| Error::Abi)?
            })
        } else {
            None
        };
        let planner = if raw_descriptors
            .iter()
            .any(|(_, _, _, required)| required & SEMANTIC != 0)
        {
            // SAFETY: Stabby checks the callback signature. Rule retains the library.
            Some(unsafe {
                *loaded
                    ._library
                    .get_stabbied::<PlanEntry>(b"whippy_plan_v1")
                    .map_err(|_| Error::Abi)?
            })
        } else {
            None
        };
        let requires_contract = raw_descriptors
            .iter()
            .any(|(_, _, _, required)| required & 2 != 0);
        let contract_entry = if requires_contract {
            Some(unsafe {
                loaded
                    ._library
                    .get_stabbied::<ContractEntry>(b"whippy_contract_v1")
                    .map_err(|cause| contract_load_error(cause.as_ref()))?
            })
        } else {
            None
        };
        let mut descriptors = Vec::with_capacity(raw_descriptors.len());
        for (index, id, descriptor_schema, required) in raw_descriptors {
            if required & 2 == 0 {
                if descriptor_schema != 1
                    || required & (SYNTAX | AUXILIARY | UNIT | WORKSPACE | SEMANTIC | TARGETS) != 0
                {
                    return Err(Error::InconsistentContract);
                }
                descriptors.push((
                    index,
                    id,
                    Scope::File,
                    Baseline::Eligible,
                    descriptor_schema,
                    vec!["path".to_owned(), "source".to_owned()],
                    Vec::new(),
                    false,
                    None,
                ));
                continue;
            }
            let contract_entry = contract_entry
                .as_ref()
                .ok_or(Error::MissingContractExport)?;
            let contract = contract_entry(index);
            let contract_id = bounded_string(contract.id, 256)?;
            if contract_id != id || contract.schema != descriptor_schema {
                return Err(Error::InconsistentContract);
            }
            if contract.required & !HOST_CAPABILITIES != 0 {
                return Err(Error::UnsupportedRequiredBits {
                    bits: contract.required & !HOST_CAPABILITIES,
                });
            }
            if !matches!(
                (contract.scope, contract.schema),
                (Scope::File, 1) | (Scope::Crate | Scope::Manifest | Scope::Workspace, 2)
            ) {
                return Err(Error::InconsistentContract);
            }
            let inputs = parse_selectors(contract.inputs, SelectorKind::Input)?;
            let syntax = required & SYNTAX != 0;
            let auxiliary = required & AUXILIARY != 0;
            let unit = required & UNIT != 0;
            let workspace =
                workspace_contract(contract.scope, required, contract.required, &inputs)?;
            if !semantic_contract_is_valid(contract.scope, required, contract.required, &inputs)
                || auxiliary != (contract.required & AUXILIARY != 0)
                || auxiliary != inputs.iter().any(|input| input == "auxiliary")
                || syntax != (contract.required & SYNTAX != 0)
                || syntax != inputs.iter().any(|input| input == "syntax")
                || ((syntax || auxiliary)
                    && (contract.required & 2 == 0
                        || contract.scope != Scope::File
                        || !inputs.iter().any(|input| input == "source")))
                || !unit_contract_is_valid(
                    contract.scope,
                    required,
                    contract.required,
                    &inputs.iter().map(String::as_str).collect::<Vec<_>>(),
                )
                || (unit && (syntax || auxiliary))
            {
                return Err(Error::InconsistentContract);
            }
            let groups = parse_selectors(contract.groups, SelectorKind::Group)?;
            descriptors.push((
                index,
                id,
                contract.scope,
                contract.baseline,
                contract.schema,
                inputs,
                groups,
                unit,
                workspace,
            ));
        }
        for selected_rule in item.rules {
            validate_id(&selected_rule.id)?;
            if !all_ids.insert(selected_rule.id.clone()) {
                return Err(Error::Manifest("duplicate selected rule id".into()));
            }
            let metadata = descriptors
                .iter()
                .find_map(
                    |(index, id, scope, baseline, schema, inputs, groups, unit, workspace)| {
                        (id == &selected_rule.id).then_some((
                            *index,
                            *scope,
                            *baseline,
                            *schema,
                            inputs.clone(),
                            groups.clone(),
                            *unit,
                            *workspace,
                        ))
                    },
                )
                .ok_or(Error::Descriptor)?;
            let level = match selected_rule.level.as_str() {
                "allow" => Level::Allow,
                "warn" => Level::Warn,
                "deny" => Level::Deny,
                "forbid" => Level::Forbid,
                _ => return Err(Error::Manifest("unknown lint level".into())),
            };
            if metadata.7.is_some() && selected_rule.inventory.is_none() {
                return Err(Error::InconsistentContract);
            }
            if selected_rule.inventory.as_ref().is_some_and(|selection| {
                !cfg!(unix)
                    || metadata.4.iter().any(|input| input == "semantic")
                    || selection.roots.is_empty()
                    || (metadata.7.is_none() && !metadata.4.iter().any(|input| input == "syntax"))
            }) {
                return Err(Error::InconsistentContract);
            }
            if selected_rule.auxiliary.is_some()
                != metadata.4.iter().any(|input| input == "auxiliary")
                || selected_rule
                    .auxiliary
                    .as_ref()
                    .is_some_and(|a| a.files.is_empty() && a.directories.is_empty())
            {
                return Err(Error::InconsistentContract);
            }
            selected.push(Rule {
                auxiliary: selected_rule.auxiliary,
                inventory: selected_rule.inventory,
                id: selected_rule.id,
                level,
                scope: metadata.1,
                baseline: metadata.2,
                schema: metadata.3,
                planner: if metadata.4.iter().any(|input| input == "semantic") {
                    planner
                } else {
                    None
                },
                syntax: if metadata.4.iter().any(|input| input == "syntax") {
                    syntax_entry
                } else {
                    None
                },
                unit: metadata.6,
                workspace: metadata.7,
                targets: if metadata.7 == Some(Workspace::Targets) {
                    Some(targets::Operations::load(&loaded._library)?)
                } else {
                    None
                },
                inputs: metadata.4,
                groups: metadata.5,
                options: selected_rule.options,
                index: metadata.0,
                library: Arc::clone(&loaded),
            });
        }
    }
    Ok(selected)
}

fn unit_contract_is_valid(
    scope: Scope,
    descriptor_required: u64,
    contract_required: u64,
    inputs: &[&str],
) -> bool {
    let descriptor_unit = descriptor_required & UNIT != 0;
    let contract_unit = contract_required & UNIT != 0;
    if !descriptor_unit && !contract_unit {
        return true;
    }
    if !descriptor_unit
        || !contract_unit
        || descriptor_required & 2 == 0
        || contract_required & 2 == 0
    {
        return false;
    }
    let expected = match scope {
        Scope::Crate => &["path", "source", "graph", "sources"][..],
        Scope::Manifest => &["path", "source", "graph"][..],
        Scope::File | Scope::Workspace => return false,
    };
    inputs.len() == expected.len() && expected.iter().all(|name| inputs.contains(name))
}

fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>, Error> {
    use std::io::Read;
    let file = fs::File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(Error::LibraryPath(path.to_owned()));
    }
    let mut data = Vec::new();
    file.take(limit.saturating_add(1)).read_to_end(&mut data)?;
    if u64::try_from(data.len()).map_err(|_cause| Error::Limit)? > limit {
        return Err(Error::Limit);
    }
    Ok(data)
}

fn contract_load_error(error: &(dyn std::error::Error + Send + Sync + 'static)) -> Error {
    match error.downcast_ref::<libloading::Error>() {
        Some(libloading::Error::DlSym { .. } | libloading::Error::DlSymUnknown) => {
            Error::MissingContractExport
        },
        #[cfg(windows)]
        Some(
            libloading::Error::GetProcAddress { .. } | libloading::Error::GetProcAddressUnknown,
        ) => Error::MissingContractExport,
        _ => Error::WrongContractLayout,
    }
}

fn bounded_string(value: stabby::str::Str<'_>, limit: usize) -> Result<String, Error> {
    let value = value.as_str();
    if value.len() > limit {
        return Err(Error::Limit);
    }
    Ok(value.to_owned())
}

#[derive(Clone, Copy)]
enum SelectorKind {
    Input,
    Group,
}

fn semantic_contract_is_valid(
    scope: Scope,
    descriptor: u64,
    contract: u64,
    inputs: &[String],
) -> bool {
    let has = |name| inputs.iter().any(|input| input == name);
    if (descriptor | contract) & SEMANTIC == 0 {
        return !has("semantic");
    }
    let required = SEMANTIC | SYNTAX | 2;
    let valid =
        |bits: u64| bits & required == required && bits & (UNIT | WORKSPACE | AUXILIARY) == 0;
    scope == Scope::File
        && valid(descriptor)
        && valid(contract)
        && has("semantic")
        && has("syntax")
        && has("source")
}

fn parse_selectors(value: stabby::str::Str<'_>, kind: SelectorKind) -> Result<Vec<String>, Error> {
    let value = value.as_str();
    if value.len() > MAX_SELECTOR_BYTES {
        return Err(Error::Limit);
    }
    if value.is_empty() {
        return Ok(Vec::new());
    }
    let mut selectors = Vec::new();
    for selector in value.split(',') {
        if selectors.len() >= MAX_SELECTORS || !valid_selector(selector, kind) {
            return Err(Error::InconsistentContract);
        }
        if selectors.iter().any(|existing| existing == selector) {
            return Err(Error::InconsistentContract);
        }
        selectors.push(selector.to_owned());
    }
    Ok(selectors)
}

fn valid_selector(value: &str, kind: SelectorKind) -> bool {
    let parts: Vec<&str> = value.split("::").collect();
    let expected_parts = match kind {
        SelectorKind::Input => 1,
        SelectorKind::Group => 2,
    };
    parts.len() == expected_parts
        && parts.iter().all(|part| {
            !part.is_empty()
                && part.bytes().all(|byte| {
                    byte.is_ascii_lowercase()
                        || byte.is_ascii_digit()
                        || matches!(byte, b'_' | b'-' | b'.')
                })
        })
}

fn validate_id(id: &str) -> Result<(), Error> {
    if id.len() > 256 {
        return Err(Error::Limit);
    }
    let mut parts = id.split("::");
    let namespace = parts.next().ok_or(Error::Descriptor)?;
    let name = parts.next().ok_or(Error::Descriptor)?;
    if parts.next().is_some()
        || namespace.is_empty()
        || name.is_empty()
        || !namespace
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        || matches!(namespace, "rust" | "clippy" | "whippy")
    {
        return Err(Error::Manifest(
            "rule id must use an unreserved namespace::name".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod unit_contract_tests {
    use super::{unit_contract_is_valid, Scope};

    #[test]
    fn crate_unit_requires_exact_inputs_and_both_capability_bits() {
        assert!(unit_contract_is_valid(
            Scope::Crate,
            18,
            18,
            &["sources", "graph", "path", "source"],
        ));
        assert!(!unit_contract_is_valid(
            Scope::Crate,
            18,
            2,
            &["path", "source", "graph", "sources"],
        ));
        assert!(!unit_contract_is_valid(
            Scope::Crate,
            18,
            18,
            &["path", "source", "graph", "sources", "syntax"],
        ));
    }

    #[test]
    fn manifest_unit_requires_its_exact_input_set() {
        assert!(unit_contract_is_valid(
            Scope::Manifest,
            18,
            18,
            &["graph", "source", "path"],
        ));
        assert!(!unit_contract_is_valid(
            Scope::Manifest,
            18,
            18,
            &["graph", "source", "path", "sources"],
        ));
        assert!(!unit_contract_is_valid(
            Scope::Manifest,
            18,
            18,
            &["graph", "source"],
        ));
    }
}

#[cfg(test)]
mod workspace_contract_tests {
    use super::{workspace_contract, Scope, Workspace, WORKSPACE};

    #[test]
    fn workspace_requires_explicit_matching_capabilities_and_a_positive_version() {
        let bits = 2 | WORKSPACE;
        let full = ["sources".to_owned()];
        let join = ["facts.v2".to_owned(), "sources".to_owned()];
        assert!(matches!(
            workspace_contract(Scope::Workspace, bits, bits, &full),
            Ok(Some(Workspace::Full))
        ));
        assert!(
            matches!(workspace_contract(Scope::Workspace,bits,bits,&join),Ok(Some(Workspace::Join(v))) if v.get()==2)
        );
        assert!(matches!(
            workspace_contract(Scope::Workspace, 2, 2, &full),
            Ok(None)
        ));
        for (scope, left, right) in [
            (Scope::File, bits, bits),
            (Scope::Workspace, 2, bits),
            (Scope::Workspace, bits, 2),
            (Scope::Workspace, WORKSPACE, bits),
        ] {
            assert!(workspace_contract(scope, left, right, &full).is_err());
        }
        for bad in [
            "facts.v0",
            "facts.v01",
            "facts.v",
            "facts.v4294967296",
            "syntax",
            "unknown",
        ] {
            assert!(workspace_contract(
                Scope::Workspace,
                bits,
                bits,
                &["sources".to_owned(), bad.to_owned()]
            )
            .is_err());
        }
    }
}

#[test]
fn semantic_contract_requires_matching_file_syntax_capabilities() {
    let inputs = ["source", "syntax", "semantic"].map(String::from);
    let valid = |scope, descriptor, contract, inputs| {
        semantic_contract_is_valid(scope, descriptor, contract, inputs)
    };
    assert!(valid(Scope::File, 70, 70, &inputs[..]));
    assert!(valid(Scope::File, 6, 6, &inputs[..2]));
    for (descriptor, contract) in [
        (6, 70),
        (70, 6),
        (6, 6),
        (66, 66),
        (68, 68),
        (78, 78),
        (86, 86),
        (102, 102),
    ] {
        assert!(!valid(Scope::File, descriptor, contract, &inputs));
    }
    assert!(!valid(Scope::File, 70, 70, &inputs[..2]));
    assert!(!valid(Scope::File, 70, 70, &inputs[1..]));
    assert!(!valid(Scope::Workspace, 70, 70, &inputs));
}

#[cfg(test)]
mod target_tests;

pub mod targets;

pub mod identity;
