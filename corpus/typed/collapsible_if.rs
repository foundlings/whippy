#![allow(unused)]
pub fn plain(a: bool, b: bool) {
    if a {
        if b {
            run();
        }
    }
}
pub fn chained(a: Option<u8>, b: bool) {
    if let Some(x) = a {
        if b {
            run();
        }
    }
}
pub fn inner_let(a: bool, b: Option<u8>) {
    if a {
        if let Some(x) = b {
            run();
        }
    }
}
pub fn outer_else(a: bool, b: bool) {
    if a {
        if b {
            run();
        }
    } else {
        run();
    }
}
pub fn inner_else(a: bool, b: bool) {
    if a {
        if b {
            run();
        } else {
            run();
        }
    }
}
pub fn more_statements(a: bool, b: bool) {
    if a {
        run();
        if b {
            run();
        }
    }
}
pub fn commented(a: bool, b: bool) {
    if a {
        // why b matters
        if b {
            run();
        }
    }
}
pub fn semicolon(a: bool, b: bool) {
    if a {
        if b {
            run();
        };
    }
}
pub fn either(a: bool, b: bool, c: bool) {
    if a || b {
        if c {
            run();
        }
    }
}
pub fn else_if(a: bool, b: bool) {
    if a {
        run();
    } else if b {
        if a {
            run();
        }
    }
}
fn run() {}
