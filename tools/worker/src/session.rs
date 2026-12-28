//! Framed graph requests. The worker accepts EOF only between complete batches.
use std::{
    io::{BufRead, Write},
    path::Path,
    time::Instant,
};
use whippy_evidence::{Batch, Query};
use crate::{
    retention::{Limits, Revision},
    reuse::Seed,
    snapshot::Snapshot,
};

fn read(input: &mut impl BufRead, line: &mut Vec<u8>) -> anyhow::Result<()> {
    line.clear();
    input.read_until(b'\n', line)?;
    anyhow::ensure!(line.ends_with(b"\n"), "incomplete worker request");
    Ok(())
}

pub fn run(root: &Path, mut input: impl BufRead, out: &mut impl Write) -> anyhow::Result<()> {
    let seed = Seed::for_process()?;
    let threads = crate::threads()?;
    let mut sequence = 0_u64;
    let limits = Limits::read()?;
    let mut retained = None;
    while !input.fill_buf()?.is_empty() {
        let start = Instant::now();
        let mut line = Vec::new();
        read(&mut input, &mut line)?;
        let batch = serde_json::from_slice::<Batch>(&line)?;
        anyhow::ensure!(
            sequence.checked_add(1) == Some(batch.sequence) && batch.count > 0,
            "unexpected worker request"
        );
        sequence = batch.sequence;
        read(&mut input, &mut line)?;
        let members = serde_json::from_slice::<Vec<String>>(&line)?;
        let mut data = Vec::new();
        read(&mut input, &mut data)?;
        let graph = serde_json::from_slice(&data)?;
        let mut queries = Vec::new();
        for _ in 0..batch.count {
            read(&mut input, &mut line)?;
            queries.push(serde_json::from_slice::<Query>(&line)?);
        }

        crate::trace::reset_times()?;
        let fresh = Snapshot::configured(root, &members, Some(graph))?;
        let mut current = Revision::load(retained, fresh, &data, &members)?;
        current.snapshot.set_cache(seed.as_ref(), &data, &members)?;
        crate::trace::phase(start, "project loaded");
        let answers = current.snapshot.observe_all(&queries, threads)?;
        retained = current.retain(&limits, sequence)?;
        anyhow::ensure!(answers.len() == batch.count, "wrong worker answer count");
        for answer in answers {
            serde_json::to_writer(&mut *out, &answer)?;
            writeln!(out)?;
        }
        serde_json::to_writer(&mut *out, &batch)?;
        writeln!(out)?;
        out.flush()?;
    }
    Ok(())
}
