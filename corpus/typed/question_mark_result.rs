#![allow(dead_code)]
#![warn(clippy::question_mark)]

fn immediate(input: impl FnOnce() -> Result<i32, i32>) -> Result<(), i32> {
    if let Err(error) = input() { // positive
        return Err(error);
    }
    Ok(())
}

fn nested(input: Result<i32, i32>, active: bool) -> Result<(), i32> {
    if active {
        if let Err(error) = input { // positive
            return Err(error);
        }
    }
    Ok(())
}

fn copy_reuse(input: Result<i32, i32>) -> Result<i32, i32> {
    if let Err(error) = input { // positive
        return Err(error);
    }
    input
}

enum Custom {
    Err(i32),
    Ok,
}

fn custom(input: Custom) -> Result<(), i32> {
    if let Custom::Err(error) = input {
        return Err(error);
    }
    Ok(())
}

fn different_error(input: Result<i32, i32>) -> Result<(), i32> {
    if let Err(error) = input {
        return Err(error + 1);
    }
    Ok(())
}

fn noncopy_reuse(input: Result<String, i32>) -> Result<String, i32> {
    if let Err(error) = input {
        return Err(error);
    }
    input
}

fn extra_statement(input: Result<i32, i32>) -> Result<(), i32> {
    if let Err(error) = input {
        std::hint::black_box(error);
        return Err(error);
    }
    Ok(())
}

#[allow(clippy::question_mark)]
fn suppressed(input: Result<i32, i32>) -> Result<(), i32> {
    if let Err(error) = input {
        return Err(error);
    }
    Ok(())
}

#[warn(clippy::question_mark_used)]
fn avoids_question_mark(input: Result<i32, i32>) -> Result<(), i32> {
    if let Err(error) = input {
        return Err(error);
    }
    Ok(())
}

fn main() {}
