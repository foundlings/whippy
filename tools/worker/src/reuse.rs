//! One replaceable batch per mode. No inference database survives a scan.
use std::{
    fs,
    io::{self, Read, Write},
    path::PathBuf,
};
use ra_ap_base_db::SourceDatabase;
use ra_ap_project_model::ProjectWorkspace;
use whippy_evidence::{Mode, Response, Targets};

const LIMIT: u64 = 16 * 1024 * 1024;

pub struct Seed {
    directory: PathBuf,
    hash: blake3::Hasher,
}

fn part(hash: &mut blake3::Hasher, value: &[u8]) {
    hash.update(&value.len().to_le_bytes());
    hash.update(value);
}

impl Seed {
    pub fn new(
        graph: &[u8],
        members: &[String],
        project: &ProjectWorkspace,
    ) -> anyhow::Result<Option<Self>> {
        let Some(dir) = std::env::var_os("WHIPPY_ANSWER_DIR").filter(|v| !v.is_empty()) else {
            return Ok(None);
        };
        let mut hash = blake3::Hasher::new();
        hash.update_reader(fs::File::open(std::env::current_exe()?)?)?;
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
        Ok(Some(Self {
            directory: dir.into(),
            hash,
        }))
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
        let mut files = view.vfs.iter().collect::<Vec<_>>();
        files.sort_unstable_by(|a, b| a.1.cmp(b.1));
        for (id, path) in files {
            part(&mut self.hash, path.to_string().as_bytes());
            part(
                &mut self.hash,
                view.db.file_text(id).text(view.db).as_bytes(),
            );
        }
        let fingerprint = Fingerprint {
            directory: self.directory,
            key: self.hash.finalize(),
        };
        crate::trace::phase(start, "semantic cache fingerprint");
        Ok(fingerprint)
    }
}

pub struct Fingerprint {
    directory: PathBuf,
    key: blake3::Hash,
}

impl Fingerprint {
    /// Replies carry absolute positions, so moving a query also changes its key.
    pub fn batch(
        &self,
        mode: Mode,
        packages: &std::collections::BTreeMap<&str, crate::parallel::Group<'_>>,
    ) -> anyhow::Result<Batch> {
        let name = match mode {
            Mode::Normal => "normal.answers",
            Mode::Test => "test.answers",
        };
        let mut hash = blake3::Hasher::new_keyed(self.key.as_bytes());
        part(&mut hash, name.as_bytes());
        serde_json::to_writer(&mut hash, packages)?;
        Ok(Batch {
            path: self.directory.join(name),
            key: hash.finalize(),
        })
    }
}

/// A cache refusal always goes back through analysis. Only Hit carries answers.
pub enum Lookup {
    Disabled,
    Miss,
    ReadError,
    Hit(Vec<(usize, Response)>),
}

pub struct Batch {
    path: PathBuf,
    key: blake3::Hash,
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

fn encode(
    answers: &[(usize, Response)],
    bytes: &mut Vec<u8>,
    limit: usize,
) -> anyhow::Result<Admission> {
    match serde_json::to_writer(Body { bytes, limit }, answers) {
        Ok(()) => Ok(Admission::Fits),
        Err(error) if error.io_error_kind() == Some(io::ErrorKind::FileTooLarge) => {
            Ok(Admission::Oversized)
        },
        Err(error) => Err(error.into()),
    }
}

impl Batch {
    pub fn read(&self) -> anyhow::Result<Option<Vec<(usize, Response)>>> {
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

    pub fn write(&self, answers: &[(usize, Response)]) -> anyhow::Result<()> {
        if answers.iter().any(|(_, reply)| {
            matches!(
                reply,
                Response::Unavailable {
                    gap: whippy_evidence::Gap::Failed | whippy_evidence::Gap::Changed
                }
            )
        }) {
            return Ok(());
        }
        let mut bytes = Vec::new();
        let limit = usize::try_from(LIMIT.saturating_sub(32))?;
        if matches!(encode(answers, &mut bytes, limit)?, Admission::Oversized) {
            return Ok(());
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
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/reuse.rs"]
mod tests;
