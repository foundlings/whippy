use super::*;
use whippy_evidence::{Gap, Mode, Unit};

fn request() -> Query {
    Query {
        unit: Unit {
            package: "control".into(),
            target: "control".into(),
            mode: Mode::Normal,
            cfg: [0; 32],
        },
        targets: Default::default(),
        asks: Vec::new(),
        path: "src/lib.rs".into(),
        digest: blake3::hash(b"fn f(){}"),
    }
}
fn worker(script: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", script]);
    command
}

#[test]
fn preserve_named_gaps_and_empty_observations_in_request_order() -> Result<(), Error> {
    let mut command = worker(
        r#"
        read -r first || exit 1
        printf '%s\n' '{"status":"unavailable","gap":"changed"}'
        read -r second || exit 1
        printf '%s\n' '{"status":"facts","facts":[]}'
    "#,
    );
    assert_eq!(
        observe(&mut command, &[request(), request()])?,
        [
            Response::Unavailable { gap: Gap::Changed },
            Response::Facts { facts: Vec::new() }
        ]
    );
    Ok(())
}
#[test]
fn failed_exit_invalid_json_and_truncated_streams_are_not_clean() {
    let run = |script: &str| observe(&mut worker(script), &[request()]);
    assert!(matches!(
        run("read -r q; exit 0"),
        Err(Error::Missing { .. })
    ));
    assert!(matches!(run("read -r q; exit 8"), Err(Error::Exit(_))));
    assert!(matches!(run("read -r q; echo broken"), Err(Error::Json(_))));
    assert!(matches!(
        run(r#"read -r q; echo '{"status":"facts","facts":[]}'; echo extra"#),
        Err(Error::Extra)
    ));
    assert!(matches!(
        run(r#"read -r q; echo '{"status":"facts","facts":[]}'; exit 9"#),
        Err(Error::Exit(_))
    ));
}
