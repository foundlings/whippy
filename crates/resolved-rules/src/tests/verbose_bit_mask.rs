use super::*;
use crate::bit_mask::Proven;

fn proof(mask: u128, value: u128) -> Proven {
    Proven {
        operation: Operation::And,
        mask,
        value,
        test: Test::Equal,
    }
}

#[test]
fn recognizes_low_contiguous_masks_including_the_u128_boundary() {
    let range = TextRange::default();
    assert!(check(&proof(15, 0), range).is_some());
    assert!(check(&proof(u128::MAX, 0), range).is_some());
}

#[test]
fn rejects_sparse_small_nonzero_and_other_operator_cases() {
    let range = TextRange::default();
    assert!(check(&proof(0b1011, 0), range).is_none());
    assert!(check(&proof(1, 0), range).is_none());
    assert!(check(&proof(15, 1), range).is_none());
    let mut other = proof(15, 0);
    other.operation = Operation::Or;
    assert!(check(&other, range).is_none());
}
