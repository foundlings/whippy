#![deny(clippy::implicit_return)]
#![allow(dead_code)]

fn main() {}

fn direct_tail() -> i32 {
    1 // lint=1
}

fn branches(test: bool) -> i32 {
    if test {
        2 // lint=2
    } else {
        3 // lint=3
    }
}

fn matched(test: bool) -> i32 {
    match test {
        true => 4, // lint=4
        false => { 5 } // lint=5
    }
}

fn closures() {
    let _ = || { 6 }; // lint=6
    let _ = || 7; // lint=7
}

async fn async_tail() -> i32 {
    8 // lint=8
}

async fn completed() -> i32 {
    return 9;
}

async fn async_closures() {
    let _ = async || 10; // lint=10
    let _ = async || -> i32 { 11 }; // lint=11
    let _ = async |value: i32| value; // lint=value
    let _ = async || { 12 }; // lint=12

    let _ = async || completed().await; // lint=completed
    let _ = async || { completed().await; completed().await }; // lint=completed
    let _ = async || { completed().await }; // lint=completed
    let _ = async || -> i32 { completed().await }; // lint=completed
}

fn explicit() -> i32 {
    return 13;
}

fn unit_result() {
    let _ = 14;
}

fn divergent() -> i32 {
    panic!()
}

fn non_tail_statement() {
    let _ = 15;
    let _ = 16;
}

#[allow(clippy::implicit_return)]
fn allowed() -> i32 {
    17
}

#[expect(clippy::implicit_return)]
fn expected() -> i32 {
    18
}
