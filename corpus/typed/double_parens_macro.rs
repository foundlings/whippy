#![warn(clippy::double_parens)]
#![allow(dead_code, unused_variables)]

fn accept<T>(_: T) {}

struct ReceiverTarget;

impl ReceiverTarget {
    fn receive<T>(&self, _: T) {}
}

fn main() {
    let _ = ((17));
    accept((17));
    ReceiverTarget.receive((17));
    let _ = ((13, 21));
    let _ = (());
    accept((13, 21));
    ReceiverTarget.receive((13, 21));
    accept(());
    ReceiverTarget.receive(());
    let _ = ((vec![3, 8]));
    accept((vec![3, 8]));
    ReceiverTarget.receive((vec![3, 8]));

    let expected = (13, 21);
    assert_eq!(((13, 21)), expected);
    assert_eq!((13, 21), expected);

    macro_rules! dormant_pattern {
        () => { ((29)) };
    }

    macro_rules! one_expansion {
        () => { ((43)) };
    }
    let _ = one_expansion!();

    macro_rules! template_forms {
        ($payload:expr) => {{
            let _ = ($payload);
            let _ = (());
            let _ = ((37));
            let _ = std::convert::identity((42));
        }};
    }
    template_forms!(6);
    template_forms!(10);

    macro_rules! variable_repeat {
        ($($element:expr),*) => { (($($element),*)) };
    }
    let _ = variable_repeat!(6, 10);

    {
        macro_rules! assert_eq {
            ($first:expr, $second:expr) => { let _ = ($first == $second); };
        }
        let local_expected = (13, 21);
        assert_eq!(((13, 21)), local_expected);
    }
}

#[allow(clippy::double_parens)]
fn allowed_control() {
    let _ = ((31));
}

#[expect(clippy::double_parens, reason = "exercise local lint expectation")]
fn expected_control() {
    let _ = ((32));
}

#[allow(clippy::double_parens)]
macro_rules! permitted_pattern {
    () => { ((33)) };
}

fn use_allowed_template() {
    let _ = permitted_pattern!();
}
