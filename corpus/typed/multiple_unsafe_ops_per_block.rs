#![allow(unsafe_code)]
#![warn(clippy::multiple_unsafe_ops_per_block)]

static mut STATE: u32 = 0;
unsafe fn call() {}
async unsafe fn async_call() {}

struct Device;
impl Device {
    unsafe fn run(&self) {}
}

trait Calls {
    const CALL: unsafe fn();
}

struct Holder(unsafe fn());

fn static_and_call() {
    unsafe {
        //~^ multiple_unsafe_ops_per_block
        STATE += 1;
        call();
    }
}

fn two_calls() {
    unsafe {
        //~^ multiple_unsafe_ops_per_block
        call();
        call();
    }
}

fn call_and_pointer(pointer: *const u8) {
    unsafe {
        //~^ multiple_unsafe_ops_per_block
        call();
        let _value = *pointer;
    }
}

fn function_pointer(pointer_call: unsafe fn()) {
    unsafe {
        //~^ multiple_unsafe_ops_per_block
        pointer_call();
        pointer_call();
    }
}

fn unsafe_method(device: &Device) {
    unsafe {
        //~^ multiple_unsafe_ops_per_block
        device.run();
        device.run();
    }
}

fn associated_function_pointer<T: Calls>() {
    unsafe {
        //~^ multiple_unsafe_ops_per_block
        T::CALL();
        T::CALL();
    }
}

fn field_function_pointer(holder: &Holder) {
    unsafe {
        //~^ multiple_unsafe_ops_per_block
        holder.0();
        holder.0();
    }
}

async fn await_operand_and_call() {
    unsafe {
        //~^ multiple_unsafe_ops_per_block
        call();
        async_call().await;
    }
}

fn three_operations(pointer: *const u8) {
    unsafe {
        //~^ multiple_unsafe_ops_per_block
        call();
        let _value = *pointer;
        call();
    }
}

fn one_pointer_read(pointer: *const u8) {
    unsafe {
        let _first = *pointer;
    }
}

#[allow(clippy::multiple_unsafe_ops_per_block)]
fn locally_allowed() {
    unsafe {
        call();
        call();
    }
}

async fn ordinary_await() {
    async fn ready() {}
    unsafe { ready().await; }
}

fn one_operation() {
    unsafe { call(); }
}

fn separate_and_nested(pointer: *const u8) {
    unsafe { call(); }
    unsafe { let _value = *pointer; }
    unsafe {
        call();
        unsafe { let _nested = *pointer; }
    }
}

fn safe_reference(value: &u8) {
    unsafe { let _copy = *value; }
}

fn raw_address(value: &mut u8) {
    unsafe { let _pointer = &raw mut *value; }
}

fn plain_nested() {
    unsafe {
        //~^ multiple_unsafe_ops_per_block
        call();
        { call(); }
    }
}

fn main() {}

fn referenced_pointer(f: &unsafe fn()) {
    #[allow(unused_unsafe)]
    unsafe {
        //~^ multiple_unsafe_ops_per_block
        f();
        f();
    }
}

#[derive(Copy, Clone)]
struct Payload { value: u32 }
union Choice { payload: Payload }
fn raw_projection(choice: Choice) {
    unsafe {
        _ = &raw const choice.payload.value;
        _ = &raw const choice.payload.value;
    }
}

fn referenced_safe_pointer(f: &fn()) {
    unsafe {
        f();
        f();
        call();
    }
}
