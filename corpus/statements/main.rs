#![allow(unused_parens, dead_code, clippy::all)]

const ALWAYS: bool = true;
fn ordinary() {
    while true { break; }
    'label: while (true) { break 'label; }
    while /* test */ ((true)) { while true { break; } break; }
    while false { break; }
    while ALWAYS { break; }
    while true && ALWAYS { break; }
    let _ = stringify!(while true { break; } ;;);
    let _ = 42;;;
    let _ = "λ"; ; /* gap */ ;
    { ;; }
    if false {};
    struct Item;
    fn nested() {} ;
    loop { break; }
}

#[allow(while_true, redundant_semicolons)]
fn quiet() { while true { break; } ;; }

#[expect(while_true, redundant_semicolons)]
fn expected() { while true { break; } ;; }

#[cfg(any())]
fn inactive() { while true { break; } ;; }

#[deny(unused)]
fn grouped() { while true { break; } ;; }

#[deny(while_true)]
fn denied() { while true { break; } }

fn main() {
    ordinary();
    quiet();
    expected();
    grouped();
    denied();
}
