//! The checked location operation borrows the same batch as v1 text reads.
use super::*;
use crate::targets::{self, Target, Targeted};

#[test]
fn targets_expire_with_the_v1_batch_and_never_attach_to_a_new_one() {
    let batch = targets::run(|| {
        Ok(vec![Targeted {
            primary: Target::Whole {
                revision: 11,
                file: 2,
            },
            related: vec![Target::Span {
                revision: 11,
                file: 0,
                start: 1,
                end: 3,
            }],
            message: "same".into(),
            edit: None,
        }])
    });
    assert_eq!(batch.status, Status::Ok);
    let primary = targets::read(batch.handle, 0, 0);
    assert_eq!(primary.status, Status::Ok);
    assert_eq!(
        (primary.revision, primary.file, primary.related),
        (11, 2, 1)
    );
    let related = targets::read(batch.handle, 0, 1);
    assert_eq!((related.file, related.start, related.end), (0, 1, 3));
    assert_eq!(targets::read(batch.handle, 0, 2).status, Status::Invalid);
    let mut text = [0; 4];
    assert_eq!(read(batch.handle, 0, &mut text).status, Status::Ok);
    assert_eq!(&text, b"same");
    assert_eq!(run(|| Ok(Vec::new())).status, Status::Busy);
    assert_eq!(release(batch.handle), Status::Ok);
    assert_eq!(targets::read(batch.handle, 0, 0).status, Status::Expired);
    assert_eq!(release(batch.handle), Status::Expired);
    let plain = run(|| Ok(Vec::new()));
    assert_eq!(
        targets::read(plain.handle, 0, 0).status,
        Status::Unsupported
    );
    assert_eq!(release(plain.handle), Status::Ok);
}
