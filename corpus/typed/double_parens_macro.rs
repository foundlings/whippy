#![warn(clippy::double_parens)]
#![allow(dead_code, unused_variables)]

fn consume<T>(_: T) {}

struct Dummy;

impl Dummy {
    fn method<T>(&self, _: T) {}
}

fn main() {
    let _ = ((0));
    consume((0));
    Dummy.method((0));
    let _ = ((1, 2));
    let _ = (());
    let _ = ((vec![1, 2]));
    consume((vec![1, 2]));
    Dummy.method((vec![1, 2]));

    let other = (1, 2);
    assert_eq!(((1, 2)), other);
    assert_eq!((1, 2), other);

    macro_rules! unused_template {
        () => { ((7)) };
    }

    macro_rules! single_template {
        () => { ((100)) };
    }
    let _ = single_template!();

    macro_rules! templates {
        ($value:expr) => {{
            let _ = ($value);
            let _ = (());
            let _ = ((5));
            let _ = std::convert::identity((5));
        }};
    }
    templates!(1);
    templates!(2);

    macro_rules! repetition {
        ($($value:expr),*) => { (($($value),*)) };
    }
    let _ = repetition!(1, 2);

    {
        macro_rules! assert_eq {
            ($left:expr, $right:expr) => { let _ = ($left == $right); };
        }
        assert_eq!(((1, 2)), (1, 2));
    }
}

#[allow(clippy::double_parens)]
fn allowed_control() {
    let _ = ((4));
}

#[expect(clippy::double_parens, reason = "exercise local lint expectation")]
fn expected_control() {
    let _ = ((5));
}

#[allow(clippy::double_parens)]
macro_rules! allowed_template {
    () => { ((6)) };
}

fn use_allowed_template() {
    let _ = allowed_template!();
}
