use super::*;
use super::targets::{finish_targets, Location, Snapshot, TargetFinding};
use std::cell::Cell;

#[test]
fn rejected_target_batches_discard_the_valid_prefix_and_release_once() {
    let files = ["first", "écho"];
    let snapshot = Snapshot::new(7, &files);
    let valid = Location::span(7, 1, 0, 2);
    for invalid in [
        Location::span(7, 2, 0, 1),
        Location::span(6, 1, 0, 2),
        Location::span(7, 1, 1, 2),
        Location::span(7, 1, 0, 3),
    ] {
        let released = Cell::new(0);
        let result = finish_targets(
            &snapshot,
            Batch {
                status: Status::Ok,
                handle: 31,
                count: 2,
            },
            |_, index| Ok(edit(if index == 0 { valid } else { invalid })),
            |handle| {
                assert_eq!(handle, 31);
                released.set(released.get() + 1);
                Status::Ok
            },
        );
        assert!(matches!(result, Err(Error::Output)));
        assert_eq!(released.get(), 1);
    }
}

fn edit(location: Location) -> TargetFinding {
    TargetFinding {
        location,
        related: Vec::new(),
        message: "change".into(),
        edit: Some((Fix::MachineApplicable, "a".into())),
    }
}

#[test]
fn valid_target_batch_keeps_whole_virtual_and_related_locations() -> Result<(), Error> {
    let files = ["first", "écho"];
    let snapshot = Snapshot::new(7, &files);
    let mut other = edit(Location::span(7, 1, 0, 2));
    other.related.push(Location::span(7, 0, 1, 3));
    let released = Cell::new(0);
    let result = finish_targets(
        &snapshot,
        Batch {
            status: Status::Ok,
            handle: 5,
            count: 3,
        },
        |_, index| {
            if index == 0 {
                return Ok(other.clone());
            }
            Ok(TargetFinding {
                location: if index == 1 {
                    Location::whole(7, 0)
                } else {
                    Location::Virtual
                },
                related: Vec::new(),
                message: "change".into(),
                edit: None,
            })
        },
        |_| {
            released.set(released.get() + 1);
            Status::Ok
        },
    )?;
    assert_eq!(released.get(), 1);
    assert_eq!(result.len(), 3);
    assert_eq!(result.first(), Some(&other));
    assert_eq!(result.last().map(|f| &f.location), Some(&Location::Virtual));
    Ok(())
}

#[test]
fn targeted_rules_require_both_capabilities_and_complete_sources() {
    let bits = 2 | WORKSPACE | TARGETS;
    let sources = ["sources".to_owned()];
    assert!(matches!(
        workspace_contract(Scope::Workspace, bits, bits, &sources),
        Ok(Some(Workspace::Targets))
    ));
    for missing in [TARGETS, WORKSPACE, 2] {
        for (descriptor, contract) in [(bits ^ missing, bits), (bits, bits ^ missing)] {
            assert!(workspace_contract(Scope::Workspace, descriptor, contract, &sources).is_err());
        }
    }
    assert!(workspace_contract(Scope::File, bits, bits, &sources).is_err());
    assert!(workspace_contract(
        Scope::Workspace,
        bits,
        bits,
        &["sources".into(), "facts.v1".into()]
    )
    .is_err());
}
