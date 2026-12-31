#![warn(clippy::used_underscore_binding)]

const _ITEM: i32 = 7;

macro_rules! expand_read {
    ($value:expr) => { $value };
}

fn main() {
    let _declaration_only = 1;

    let _read = String::from("value");
    _read.len(); //~ used_underscore_binding

    let _reference = &3;
    *_reference; //~ used_underscore_binding

    let _tuple = (4, &5);
    _tuple.0; //~ used_underscore_binding
    *_tuple.1; //~ used_underscore_binding

    let mut _point = (0, 0);
    let _borrow = &mut _point; //~ used_underscore_binding@_point
    *_borrow = (1, 2); //~ used_underscore_binding

    let mut _pair = (0, 0);
    let _pair_ref = &mut _pair; //~ used_underscore_binding@_pair
    _pair_ref.0 = 3; //~ used_underscore_binding

    let mut _direct = 0;
    _direct = 9;
    (_direct) = 10;

    #[allow(clippy :: used_underscore_binding)]
    let _spaced = 2;
    let _ = _spaced;

    #[allow(dead_code, reason = "clippy::used_underscore_binding")]
    let _reason = 3;
    let _ = _reason; //~ used_underscore_binding@_reason
    let mut _projected = (0, 0);
    _projected.0 = 1;
    let mut _integer = 0;
    _integer += 2;
    let mut _float = 0.0;
    _float *= 1.5;

    let mut _text = String::new();
    _text += "suffix"; //~ used_underscore_binding

    let __double = 8;
    __double;
    _ITEM;

    struct Record {
        _field: i32,
    }
    let record = Record { _field: 1 };
    record._field; //~ clippy-only@record used_underscore_binding

    #[allow(clippy::used_underscore_binding)]
    let _allowed = 2;
    _allowed;

    #[expect(clippy::used_underscore_binding)]
    let _expected = 3;
    _expected;

    let _macro = 4;
    expand_read!(_macro); //~ clippy-only@_macro used_underscore_binding

    let _future = asynchronous();
    parameter(6);
    denied();
}

async fn asynchronous() {
    let _async_read = 7;
    _async_read; //~ used_underscore_binding
}

fn parameter(_parameter: i32) {
    _parameter; //~ used_underscore_binding
}

#[deny(clippy::used_underscore_binding)]
fn denied() {
    let _denied = 5;
    _denied; //~ ERROR used_underscore_binding
}
