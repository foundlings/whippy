#![deny(clippy::implicit_return)]
#![allow(dead_code, clippy::never_loop)]

fn main() {}

fn direct_with_closure() -> i32 {
    loop {
        let _ = || loop { break (); };
        break 1; // lint=1
    }
}

fn nested_block() -> i32 {
    loop {
        {
            break 2; // lint=2
        }
    }
}

fn branch_break(test: bool) -> i32 {
    loop {
        if test {
            break 3; // lint=3
        } else {
            let _ = 4;
        }
    }
}

fn second_branch(test: bool) -> i32 {
    loop {
        if test {
            break 5; // lint=5
        } else {
            let _ = 6;
        }
    }
}

fn labelled_outer(test: bool) -> i32 {
    'outer: loop {
        let _inner = loop { break 7; };
        if test {
            loop { break 'outer 8; } // lint=8
        } else {
            continue 'outer;
        }
    }
}

fn valueless_break() {
    loop {
        break;
    }
}

fn unit_break() -> () {
    loop {
        break ();
    }
}

fn non_tail_loop() -> i32 {
    loop {
        break 9;
    };
    return 10;
}

fn shadowed_block_label() {
    'target: loop {
        let _ = 'target: { break 'target 13; };
    }
}

fn explicit_return() -> i32 {
    loop {
        return 14;
    }
}

fn async_boundary() {
    loop {
        let _future = async { let _inner = loop { break 15; }; };
    }
}

#[allow(clippy::implicit_return)]
fn allowed_break() -> i32 {
    loop {
        break 11;
    }
}

#[expect(clippy::implicit_return)]
fn expected_break() -> i32 {
    loop {
        break 12;
    }
}
