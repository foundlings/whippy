//! Loads explicitly trusted native lint libraries through the checked v1 ABI.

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
use whippy_lint_api::{Batch, Descriptor, Finding, Fix, Input, Row, Status};

const MAX_LIBRARIES: usize = 128;
const MAX_RULES_PER_LIBRARY: u32 = 256;
const MAX_FINDINGS: u32 = 4096;
const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;
const MAX_ROW_BYTES: usize = 1024 * 1024;
const MAX_TOTAL_OUTPUT_BYTES: usize = 16 * 1024 * 1024;
const HOST_CAPABILITIES: u64 = 1;

type DescriptorEntry = extern "C" fn(u32) -> Descriptor;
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
    #[error("native library descriptor is invalid")]
    Descriptor,
    #[error("native library rejected a scan with status {0:?}")]
    ScanStatus(Status),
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

pub struct Rule {
    pub id: String,
    pub level: Level,
    options: String,
    index: u32,
    library: Arc<LoadedLibrary>,
}

impl Rule {
    pub fn scan(&self, path: &str, source: &str, facts: &str) -> Result<Vec<Finding>, Error> {
        if path.len() > MAX_INPUT_BYTES
            || source.len() > MAX_INPUT_BYTES
            || facts.len() > MAX_INPUT_BYTES
            || self.options.len() > MAX_INPUT_BYTES
        {
            return Err(Error::Limit);
        }
        self.library
            .scan(self.index, path, source, &self.options, facts)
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
    fn scan(
        &self,
        index: u32,
        path: &str,
        source: &str,
        options: &str,
        facts: &str,
    ) -> Result<Vec<Finding>, Error> {
        let (scan, read, release) = (self.scan, self.read, self.release);
        // SAFETY: Input owns only borrowed pointer-length pairs. All buffers live
        // until the synchronous exported callback returns.
        let batch = unsafe { scan(Input::new(index, path, source, options, facts)) };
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
            let message_len = usize::try_from(row.message_len).map_err(|_cause| Error::Output)?;
            let replacement_len =
                usize::try_from(row.replacement_len).map_err(|_cause| Error::Output)?;
            let split = message_len
                .checked_add(replacement_len)
                .ok_or(Error::Output)?;
            if start > end
                || end > source.len()
                || !source.is_char_boundary(start)
                || !source.is_char_boundary(end)
                || split > bytes.len()
                || (row.fix == Fix::None && replacement_len != 0)
            {
                return Err(Error::Output);
            }
            total = total.checked_add(split).ok_or(Error::Limit)?;
            if total > MAX_TOTAL_OUTPUT_BYTES {
                return Err(Error::Limit);
            }
            let message = std::str::from_utf8(bytes.get(..message_len).ok_or(Error::Output)?)
                .map_err(|_cause| Error::Output)?
                .to_owned();
            let replacement =
                std::str::from_utf8(bytes.get(message_len..split).ok_or(Error::Output)?)
                    .map_err(|_cause| Error::Output)?
                    .to_owned();
            findings.push(Finding {
                start: row.start,
                end: row.end,
                message,
                replacement,
                fix: row.fix,
            });
        }
        Ok(findings)
    }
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
            return Err(Error::Descriptor);
        }
        if first.required & !HOST_CAPABILITIES != 0 {
            return Err(Error::Descriptor);
        }
        if u32::try_from(item.rules.len()).map_err(|_cause| Error::Limit)? > first.rules {
            return Err(Error::Descriptor);
        }
        let mut descriptors =
            Vec::with_capacity(usize::try_from(first.rules).map_err(|_cause| Error::Limit)?);
        let mut descriptor_ids = std::collections::HashSet::new();
        for index in 0..first.rules {
            let descriptor = descriptor_entry(index);
            let id = descriptor.rule.to_string();
            validate_id(&id)?;
            if descriptor.major != 1
                || descriptor.schema != 1
                || descriptor.rules != first.rules
                || descriptor.required & !HOST_CAPABILITIES != 0
                || !descriptor_ids.insert(id.clone())
            {
                return Err(Error::Descriptor);
            }
            descriptors.push((index, id));
        }
        for selected_rule in item.rules {
            validate_id(&selected_rule.id)?;
            if !all_ids.insert(selected_rule.id.clone()) {
                return Err(Error::Manifest("duplicate selected rule id".into()));
            }
            let index = descriptors
                .iter()
                .find_map(|(index, id)| (id == &selected_rule.id).then_some(*index))
                .ok_or(Error::Descriptor)?;
            let level = match selected_rule.level.as_str() {
                "allow" => Level::Allow,
                "warn" => Level::Warn,
                "deny" => Level::Deny,
                "forbid" => Level::Forbid,
                _ => return Err(Error::Manifest("unknown lint level".into())),
            };
            selected.push(Rule {
                id: selected_rule.id,
                level,
                options: selected_rule.options,
                index,
                library: Arc::clone(&loaded),
            });
        }
    }
    Ok(selected)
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
