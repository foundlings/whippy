//! Filter a Whippy JSON capture to Option::unwrap calls and unresolved definitions.
use serde::Deserialize;
use std::{collections::BTreeMap, io, path::PathBuf};
use whippy_evidence::{Answer, Definition, Fact, Origin, Owner, Want};

#[derive(Deserialize)]
struct Capture {
    evidence: BTreeMap<PathBuf, Vec<Fact>>,
}

fn relevant(fact: &Fact) -> bool {
    if fact.ask.want != Want::Definition {
        return false;
    }
    // Keep the reason and span so consumers can distinguish gaps from findings.
    matches!(&fact.answer, Answer::Unavailable(_))
        || matches!(&fact.answer,
        Answer::Definition(Definition::Method {
            owner:
                Owner::Inherent {
                    origin: Origin::Builtin,
                    path,
                },
            name,
        }) if path == "option::Option" && name == "unwrap")
}

fn main() -> Result<(), serde_json::Error> {
    let mut capture: Capture = serde_json::from_reader(io::stdin().lock())?;
    capture.evidence.retain(|_, facts| {
        facts.retain(relevant);
        !facts.is_empty()
    });
    serde_json::to_writer(io::stdout().lock(), &capture.evidence)
}
