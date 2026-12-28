//! A serial stream has at most one process and one uncommitted batch.
use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};
use whippy_evidence::{Batch, Query, Response};
use crate::Error;

pub struct Launch<'a> {
    pub executable: &'a Path,
    pub root: &'a Path,
    pub answer_dir: &'a Path,
}

impl Launch<'_> {
    #[must_use]
    pub fn command(&self) -> Command {
        let mut command = Command::new(self.executable);
        command
            .arg(self.root)
            .env("WHIPPY_ANSWER_DIR", self.answer_dir);
        command
    }
}

struct Running {
    child: Child,
    root: PathBuf,
    answer_dir: PathBuf,
    executable: PathBuf,
    digest: blake3::Hash,
    sequence: u64,
}

impl Running {
    fn matches(&self, launch: &Launch<'_>, digest: blake3::Hash) -> bool {
        self.root == launch.root
            && self.answer_dir == launch.answer_dir
            && self.executable == launch.executable
            && self.digest == digest
            && self.sequence != u64::MAX
    }

    fn start(launch: &Launch<'_>, digest: blake3::Hash) -> Result<Self, Error> {
        let child = launch
            .command()
            .arg("--session")
            .env("CARGO_NET_OFFLINE", "true")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        Ok(Self {
            child,
            root: launch.root.to_owned(),
            answer_dir: launch.answer_dir.to_owned(),
            executable: launch.executable.to_owned(),
            digest,
            sequence: 0,
        })
    }

    fn exchange(
        &mut self,
        members: &BTreeSet<&str>,
        graph: &[u8],
        queries: &[Query],
    ) -> Result<Vec<Response>, Error> {
        if let Some(status) = self.child.try_wait()? {
            return Err(Error::Exit(status));
        }
        self.sequence = self.sequence.saturating_add(1);
        let expected = Batch {
            sequence: self.sequence,
            count: queries.len(),
        };
        let mut requests = BufWriter::new(self.child.stdin.as_mut().ok_or(Error::Pipes)?);
        serde_json::to_writer(&mut requests, &expected)?;
        writeln!(requests)?;
        serde_json::to_writer(&mut requests, members)?;
        writeln!(requests)?;
        crate::write_queries(&mut requests, queries, Some(graph))?;

        let mut replies = BufReader::new(self.child.stdout.as_mut().ok_or(Error::Pipes)?);
        let answers = crate::read_replies(&mut replies, queries)?;
        let mut trailer = String::new();
        replies.read_line(&mut trailer)?;
        if !trailer.ends_with('\n') {
            return Err(Error::Missing {
                path: self.root.to_owned(),
            });
        }
        let received = serde_json::from_str::<Batch>(&trailer)?;
        if received != expected {
            return Err(Error::Frame { expected, received });
        }
        if !replies.buffer().is_empty() {
            return Err(Error::Extra);
        }
        Ok(answers)
    }
}

#[derive(Default)]
pub struct Session {
    running: Option<Running>,
}

impl Session {
    pub fn observe(
        &mut self,
        launch: &Launch<'_>,
        members: &BTreeSet<&str>,
        graph: &[u8],
        queries: &[Query],
    ) -> Result<Vec<Response>, Error> {
        let digest = blake3::Hasher::new()
            .update_reader(File::open(launch.executable)?)?
            .finalize();
        if self
            .running
            .as_ref()
            .is_some_and(|it| !it.matches(launch, digest))
        {
            self.finish()?;
        }
        let worker = match &mut self.running {
            Some(worker) => worker,
            slot @ None => slot.insert(Running::start(launch, digest)?),
        };
        let answers = worker.exchange(members, graph, queries);
        if answers.is_err()
            && let Some(mut worker) = self.running.take()
        {
            // No next request may consume a partial reply. Close both pipes
            // and reap even if the child exited between read and signal.
            drop(worker.child.stdin.take());
            drop(worker.child.stdout.take());
            let stopped = worker.child.kill();
            worker.child.wait()?;
            stopped?;
        }
        answers
    }

    pub fn finish(&mut self) -> Result<(), Error> {
        if let Some(mut worker) = self.running.take() {
            drop(worker.child.stdin.take());
            let status = worker.child.wait()?;
            if !status.success() {
                return Err(Error::Exit(status));
            }
        }
        Ok(())
    }
}

impl Drop for Session {
    #[expect(clippy::print_stderr, reason = "Drop cannot return a second IO error")]
    fn drop(&mut self) {
        // Early client IO errors bypass explicit shutdown.
        if let Err(error) = self.finish() {
            eprintln!("closing semantic worker failed: {error}");
        }
    }
}
