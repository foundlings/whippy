//! One replaceable disk batch per mode, independent of in-memory retention.
use std::{
    fs,
    io::{self, Read, Write},
    path::PathBuf,
};
use crate::{inputs::Inputs, reply_cache::Plan, view::View};
use ra_ap_project_model::ProjectWorkspace;
use whippy_evidence::{Mode, Response, Targets};

const LIMIT: u64 = 16 * 1024 * 1024;
const SHARDS: usize = 32;

pub struct Seed {
    directory: PathBuf,
    hash: blake3::Hasher,
}

pub(crate) fn part(hash: &mut blake3::Hasher, value: &[u8]) {
    hash.update(&value.len().to_le_bytes());
    hash.update(value);
}

impl Seed {
    /// Pin this process to its own executable even if the sibling is replaced.
    pub fn for_process() -> anyhow::Result<Option<Self>> {
        let Some(dir) = std::env::var_os("WHIPPY_ANSWER_DIR").filter(|v| !v.is_empty()) else {
            return Ok(None);
        };
        let mut hash = blake3::Hasher::new();
        hash.update_reader(fs::File::open(std::env::current_exe()?)?)?;
        Ok(Some(Self {
            directory: dir.into(),
            hash,
        }))
    }

    pub fn for_request(
        &self,
        graph: &[u8],
        members: &[String],
        project: &ProjectWorkspace,
    ) -> anyhow::Result<Self> {
        let mut hash = self.hash.clone();
        part(&mut hash, graph);
        part(&mut hash, &serde_json::to_vec(members)?);
        part(
            &mut hash,
            format!(
                "{:?} {:?} {:?}",
                project.toolchain, project.target, project.rustc_cfg
            )
            .as_bytes(),
        );
        let mut environment = std::env::vars_os().collect::<Vec<_>>();
        environment.sort();
        for (name, value) in environment {
            part(&mut hash, name.as_encoded_bytes());
            part(&mut hash, value.as_encoded_bytes());
        }
        Ok(Self {
            directory: self.directory.to_owned(),
            hash,
        })
    }

    /// Both modes share loaded files and macro reachability across all targets.
    pub fn fingerprint(
        mut self,
        view: crate::view::View<'_>,
        shared: &Targets,
    ) -> anyhow::Result<Fingerprint> {
        let start = std::time::Instant::now();
        part(&mut self.hash, view.root.as_str().as_bytes());
        serde_json::to_writer(&mut self.hash, shared)?;
        let inputs = Inputs::collect(view, &mut self.hash);
        let fingerprint = Fingerprint {
            inputs,
            directory: self.directory,
            key: self.hash.finalize(),
        };
        crate::trace::phase(start, "semantic cache fingerprint");
        Ok(fingerprint)
    }
}

pub struct Fingerprint {
    inputs: Inputs,
    directory: PathBuf,
    key: blake3::Hash,
}

impl Fingerprint {
    /// The tag checks the entire file. Individual records also validate their inputs.
    pub fn batch(
        &self,
        view: View<'_>,
        mode: Mode,
        packages: &std::collections::BTreeMap<&str, crate::parallel::Group<'_>>,
    ) -> anyhow::Result<Plan> {
        let name = match mode {
            Mode::Normal => "normal.answers",
            Mode::Test => "test.answers",
        };
        let mut hash = blake3::Hasher::new_keyed(self.key.as_bytes());
        part(&mut hash, name.as_bytes());
        let store = Batch {
            path: self.directory.join(name),
            key: hash.finalize(),
        };
        Plan::new(
            store,
            view,
            &self.inputs,
            packages.values().flatten().copied(),
        )
    }
}

type Row<'a> = (blake3::Hash, &'a Response);
type Records = Vec<(blake3::Hash, Response)>;

pub struct Batch {
    path: PathBuf,
    key: blake3::Hash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteOutcome {
    Written,
    Partial,
    FullHit,
    Disabled,
    Incomplete,
    Ineligible,
    Oversized,
    Error,
}

impl WriteOutcome {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Written => "written",
            Self::Partial => "partial",
            Self::FullHit => "full_hit",
            Self::Disabled => "disabled",
            Self::Incomplete => "incomplete",
            Self::Ineligible => "ineligible",
            Self::Oversized => "oversized",
            Self::Error => "error",
        }
    }
}

enum Admission {
    Fits,
    Oversized,
}

struct Body<'a> {
    bytes: &'a mut Vec<u8>,
    limit: usize,
}

impl Write for Body<'_> {
    fn write(&mut self, chunk: &[u8]) -> io::Result<usize> {
        if chunk.len() > self.limit.saturating_sub(self.bytes.len()) {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        let required = self.bytes.len().saturating_add(chunk.len());
        if required > self.bytes.capacity() {
            // Keep geometric growth without doubling past the body budget.
            let next = self
                .bytes
                .capacity()
                .saturating_mul(2)
                .max(128)
                .max(required)
                .min(self.limit);
            self.bytes
                .reserve_exact(next.saturating_sub(self.bytes.len()));
        }
        self.bytes.extend_from_slice(chunk);
        Ok(chunk.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn encode(answers: &[Row<'_>], bytes: &mut Vec<u8>, limit: usize) -> anyhow::Result<Admission> {
    match serde_json::to_writer(Body { bytes, limit }, answers) {
        Ok(()) => Ok(Admission::Fits),
        Err(error) if error.io_error_kind() == Some(io::ErrorKind::FileTooLarge) => {
            Ok(Admission::Oversized)
        },
        Err(error) => Err(error.into()),
    }
}

fn slot(key: blake3::Hash) -> usize {
    let [first, ..] = key.as_bytes();
    usize::from(*first) % SHARDS
}

struct Shard {
    path: PathBuf,
    key: blake3::Hash,
}

impl Batch {
    fn shard(&self, index: usize) -> Shard {
        let extension = format!("{index:02}.answers");
        let mut hash = blake3::Hasher::new_keyed(self.key.as_bytes());
        part(&mut hash, extension.as_bytes());
        Shard {
            path: self.path.with_extension(&extension),
            key: hash.finalize(),
        }
    }

    pub fn read(
        &self,
        keys: impl Iterator<Item = blake3::Hash>,
    ) -> anyhow::Result<Option<Records>> {
        let mut wanted = [false; SHARDS];
        for key in keys {
            if let Some(entry) = wanted.get_mut(slot(key)) {
                *entry = true;
            }
        }
        let mut all = Vec::new();
        for (index, selected) in wanted.into_iter().enumerate() {
            if selected && let Some(records) = self.shard(index).read()? {
                all.extend(records);
            }
        }
        Ok((!all.is_empty()).then_some(all))
    }

    pub fn write(&self, answers: &[Row<'_>]) -> anyhow::Result<WriteOutcome> {
        let mut shards: [Vec<Row<'_>>; SHARDS] = std::array::from_fn(|_| Vec::new());
        let mut eligible = false;
        for &(key, reply) in answers {
            if !matches!(
                reply,
                Response::Unavailable {
                    gap: whippy_evidence::Gap::Failed | whippy_evidence::Gap::Changed
                }
            ) && let Some(rows) = shards.get_mut(slot(key))
            {
                rows.push((key, reply));
                eligible = true;
            }
        }
        if !eligible {
            return Ok(WriteOutcome::Ineligible);
        }
        let mut written = 0_usize;
        for (index, rows) in shards.into_iter().enumerate() {
            if !rows.is_empty() && self.shard(index).write(&rows)? == WriteOutcome::Written {
                written = written.saturating_add(rows.len());
            }
        }
        Ok(if written == answers.len() {
            WriteOutcome::Written
        } else if written == 0 {
            WriteOutcome::Oversized
        } else {
            WriteOutcome::Partial
        })
    }
}

impl Shard {
    fn read(&self) -> anyhow::Result<Option<Records>> {
        let file = match fs::File::open(&self.path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let mut bytes = Vec::new();
        let read = (&file).take(LIMIT).read_to_end(&mut bytes)?;
        if u64::try_from(read)? == LIMIT && (&file).read(&mut [0])? != 0 {
            return Ok(None);
        }
        let Some((tag, body)) = bytes.split_at_checked(32) else {
            return Ok(None);
        };
        if tag != blake3::keyed_hash(self.key.as_bytes(), body).as_bytes() {
            return Ok(None);
        }
        Ok(Some(serde_json::from_slice(body)?))
    }

    fn write(&self, answers: &[Row<'_>]) -> anyhow::Result<WriteOutcome> {
        let mut bytes = Vec::new();
        let limit = usize::try_from(LIMIT.saturating_sub(32))?;
        if matches!(encode(answers, &mut bytes, limit)?, Admission::Oversized) {
            return Ok(WriteOutcome::Oversized);
        }
        let dir = self
            .path
            .parent()
            .ok_or_else(|| anyhow::anyhow!("missing cache directory"))?;
        fs::create_dir_all(dir)?;
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        file.write_all(blake3::keyed_hash(self.key.as_bytes(), &bytes).as_bytes())?;
        file.write_all(&bytes)?;
        file.persist(&self.path)?;
        Ok(WriteOutcome::Written)
    }
}

#[cfg(test)]
#[path = "tests/reuse.rs"]
mod tests;

#[cfg(test)]
pub(crate) fn test_batch(directory: &std::path::Path) -> Batch {
    Batch {
        path: directory.join("test.answers"),
        key: blake3::hash(b"reply plan control"),
    }
}
