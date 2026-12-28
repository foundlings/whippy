use std::{
    io::{self, BufRead, BufReader, BufWriter, Write},
    process::{Child, Command, ExitStatus, Stdio},
};
use thiserror::Error;
use whippy_evidence::{Batch, Query, Response};

mod session;
pub use session::{Launch, Session};

#[derive(Debug, Error)]
pub enum Error {
    #[error("worker did not open its pipes")]
    Pipes,
    #[error("worker IO failed: {0}")]
    Io(#[from] io::Error),
    #[error("worker JSON failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("worker closed before replying to {path}")]
    Missing { path: std::path::PathBuf },
    #[error("expected worker frame {expected:?}, received {received:?}")]
    Frame { expected: Batch, received: Batch },
    #[error("worker sent extra output")]
    Extra,
    #[error("worker exited with {0}")]
    Exit(ExitStatus),
}

/// The caller supplies the worker executable and immutable workspace root.
/// A failed exit invalidates every reply, including complete JSON already received.
pub fn observe(command: &mut Command, queries: &[Query]) -> Result<Vec<Response>, Error> {
    request(command, queries, None)
}

/// Pass a single compact Cargo metadata document before the first query.
pub fn observe_resolved(
    command: &mut Command,
    queries: &[Query],
    graph: &[u8],
) -> Result<Vec<Response>, Error> {
    request(command, queries, Some(graph))
}

fn request(
    command: &mut Command,
    queries: &[Query],
    graph: Option<&[u8]>,
) -> Result<Vec<Response>, Error> {
    let mut child = command
        .env("CARGO_NET_OFFLINE", "true")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let result = exchange(&mut child, queries, graph);
    let status = child.wait()?;
    if !status.success() {
        return Err(Error::Exit(status));
    }
    result
}

/// The worker reads every query before it replies, so the request side closes first.
fn send(child: &mut Child, queries: &[Query], graph: Option<&[u8]>) -> Result<(), Error> {
    let mut requests = BufWriter::new(child.stdin.take().ok_or(Error::Pipes)?);
    write_queries(&mut requests, queries, graph)
}

fn write_queries(
    requests: &mut impl Write,
    queries: &[Query],
    graph: Option<&[u8]>,
) -> Result<(), Error> {
    if let Some(data) = graph {
        requests.write_all(data)?;
        requests.write_all(b"\n")?;
    }
    for query in queries {
        serde_json::to_writer(&mut *requests, query)?;
        requests.write_all(b"\n")?;
    }
    requests.flush()?;
    Ok(())
}

fn exchange(
    child: &mut Child,
    queries: &[Query],
    graph: Option<&[u8]>,
) -> Result<Vec<Response>, Error> {
    // A worker that stops reading is judged by what it replied and how it exited.
    let sent = send(child, queries, graph);
    let mut replies = BufReader::new(child.stdout.take().ok_or(Error::Pipes)?);
    let results = read_replies(&mut replies, queries)?;
    if !replies.fill_buf()?.is_empty() {
        return Err(Error::Extra);
    }
    match sent {
        Err(Error::Io(source)) if source.kind() == io::ErrorKind::BrokenPipe => Ok(results),
        Err(Error::Json(source)) if source.io_error_kind() == Some(io::ErrorKind::BrokenPipe) => {
            Ok(results)
        },
        outcome => outcome.map(|()| results),
    }
}

fn read_replies(replies: &mut impl BufRead, queries: &[Query]) -> Result<Vec<Response>, Error> {
    let mut line = String::new();
    let mut results = Vec::with_capacity(queries.len());
    for query in queries {
        line.clear();
        replies.read_line(&mut line)?;
        if !line.ends_with('\n') {
            return Err(Error::Missing {
                path: query.path.to_owned(),
            });
        }
        results.push(serde_json::from_str(&line)?);
    }
    Ok(results)
}

#[cfg(all(test, unix))]
#[path = "tests/transport.rs"]
mod tests;
