#![warn(clippy::map_unwrap_or)]
#![allow(dead_code)]

fn options(option: Option<i32>) {
    let _ = option.map(|value| value + 2).unwrap_or(3);
    let _ = option
        .map(|value| value + 2)
        .unwrap_or_else(fallback_value);
    let _ = option.map(|value| value % 2 == 0).unwrap_or(false);
    let _ = option.map(|value| Some(value + 2)).unwrap_or(None);
}

fn fallback_value() -> i32 {
    3
}

fn results(result: Result<i32, u8>) {
    let _ = result.map(|value| value + 2).unwrap_or(3);
    let _ = result.map(|value| value + 2).unwrap_or_else(i32::from);
}

#[clippy::msrv = "1.40"]
fn before(option: Option<i32>, result: Result<i32, u8>) {
    let _ = result.map(|value| value + 2).unwrap_or(3);
    let _ = result.map(|value| value + 2).unwrap_or_else(i32::from);
    let _ = option.map(|value| value % 2 == 0).unwrap_or(false);
}

#[clippy::msrv = "1.41"]
fn since(result: Result<i32, u8>) {
    let _ = result.map(|value| value + 2).unwrap_or(3);
    let _ = result.map(|value| value + 2).unwrap_or_else(i32::from);
}

fn borrowed_and_moved() {
    let text = String::from("key:value");
    let _ = text.split_once(':').map(|(_, value)| value).unwrap_or(&text);

    let buffer = vec![1, 2];
    let _ = buffer.first().map(|item| vec![*item]).unwrap_or(buffer);

    let message = String::from("fallback");
    let _ = Some(1).map(|id| format!("{id}:{message}")).unwrap_or(message);

    let message = String::from("fallback");
    let _ = Some(1)
        .map(|id| {
            let message = "local";
            format!("{id}:{message}")
        })
        .unwrap_or(message);

    let mut queue = vec![1_i32];
    let _ = queue.pop().map(|value| value + 1).unwrap_or_else(|| queue.pop().unwrap_or(0));

    let mut queue = vec![1_i32];
    let mut other = vec![2_i32];
    let _ = queue.pop().map(|value| value + 1).unwrap_or_else(|| other.pop().unwrap_or(0));
}

struct Local;
impl Local {
    fn map(self, map: impl FnOnce(i32) -> i32) -> Self {
        let _ = map(1);
        self
    }

    fn unwrap_or(self, fallback: i32) -> i32 {
        fallback
    }

    fn unwrap_or_else(self, fallback: impl FnOnce() -> i32) -> i32 {
        fallback()
    }
}

fn lookalikes() {
    let _ = Local.map(|value| value + 2).unwrap_or(3);
    let _ = Local.map(|value| value + 2).unwrap_or_else(fallback_value);
}

#[allow(clippy::map_unwrap_or)]
fn allowed(option: Option<i32>) {
    let _ = option.map(|value| value + 2).unwrap_or(3);
    let _ = option.map(|value| value + 2).unwrap_or_else(fallback_value);
}

fn generated(option: Option<i32>) {
    macro_rules! map_option {
        ($option:expr) => { $option.map(|value| value + 2) };
    }
    let _ = map_option!(option).unwrap_or(3);
}

fn main() {}
