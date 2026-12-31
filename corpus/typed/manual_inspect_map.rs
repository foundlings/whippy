#![allow(dead_code)]

fn earlier_option_map_controls() {
    let _ = Some(0).map(|value| { println!("{}", value); value }); // hit
    let _ = Some(0).map(|value| { println!("{value}"); value }); // hit
    let _ = Some(0).map(|value| { println!("{}", value * 5 + 1); value }); // hit
}

fn empty_panic_controls() {
    let _ = Some(0).map(|value| { if value == 0 { panic!(); } value }); // hit
    let _ = Some(0).map(|value| { if &value == &0 { let _copy = value; panic!(); } value }); // hit
    let _ = Some((String::new(), 0u32)).map(|value| { if value.1 == 0 { let _copy = value.1; panic!(); } value }); // hit
    let _ = Some(0).map(|value| { if value == 0 { let _ = || { let _copy = value; }; panic!(); } value }); // hit
}

fn returned_binding_with_borrowed_capture() {
    let _ = Some(String::from("item")).map(|value| { // hit
        if value.is_empty() {
            let _ = || { let _borrowed = &value; };
            return value;
        }
        println!("observed");
        value
    });
}

#[derive(Debug)]
struct CellRecord(std::cell::Cell<u32>);

fn shared_cell_update() {
    let _ = Some(CellRecord(std::cell::Cell::new(0))).map(|value| { // hit
        value.0.set(1);
        value
    });
}

macro_rules! panic {
    () => {
        return 0;
    };
}

fn quiet_controls() {
    let _ = Some(CellRecord(std::cell::Cell::new(3))).map(|record| { // quiet
        let alias = &record;
        if record.0.get() > 1 { alias.0.set(0); } else { println!("{record:?}"); }
        record
    });
    let _ = Some(0).map(|value| { if value == 0 { panic!(); } value }); // quiet
    let _ = Some(0).map(|value| { if value == 0 { return value + 1; } value }); // quiet
    let _ = Some(String::new()).map(|value| { if value.is_empty() { let _ = move || drop(value); std::panic!(); } value }); // quiet
}

mod custom_methods {
    struct Custom(i32);
    impl Custom {
        fn map<F, O>(self, callback: F) -> O where F: FnOnce(i32) -> O { callback(self.0) }
        fn map_err<F, O>(self, callback: F) -> O where F: FnOnce(i32) -> O { callback(self.0) }
    }

    pub fn quiet() {
        let _ = Custom(0).map(|value| { println!("{}", value); value }); // quiet
        let _ = Custom(0).map_err(|value| { println!("{}", value); value }); // quiet
    }
}

#[clippy::msrv = "1.75"]
fn old_option_and_result_apis() {
    let _ = Some(0).map(|value| { println!("{}", value); value }); // quiet
    let _: Result<i32, ()> = Ok(0).map(|value| { println!("{}", value); value }); // quiet
    let _: Result<(), i32> = Err(0).map_err(|value| { println!("{}", value); value }); // quiet
}

#[allow(clippy::manual_inspect)]
fn allowed(value: Option<i32>) {
    let _ = value.map(|item| { println!("{}", item); item }); // quiet
}

#[expect(clippy::manual_inspect)]
fn expected(value: Option<i32>) {
    let _ = value.map(|item| { println!("{}", item); item }); // quiet
}

fn result_controls() {
    let _: Result<i32, ()> = Ok(0).map(|value| { println!("{}", value); value }); // hit
    let _: Result<(), i32> = Err(0).map_err(|value| { println!("{}", value); value }); // hit
}

fn iterator_control() {
    let _ = [0].into_iter().map(|value| { println!("{}", value); value }).count(); // hit
}

#[rustfmt::skip]
fn layout_control() {
    if let Some(value) = Some(1).map(|value| { println!("{value}"); // hit
        value }) {
        println!("{value}");
    }
}

fn main() {}
