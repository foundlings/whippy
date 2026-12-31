#![allow(dead_code)]

use std::rc::{Rc, Weak as LocalWeak};
use std::sync::{Arc, Weak as SharedWeak};

trait Callback {}
struct Callable;
impl Callback for Callable {}

fn standard_pointers(
    rc: Rc<str>,
    local_weak: LocalWeak<str>,
    arc: Arc<str>,
    shared_weak: SharedWeak<str>,
) {
    rc.clone(); // hit: rc
    local_weak.clone(); // hit: local_weak
    arc.clone(); // hit: arc
    shared_weak.clone(); // hit: shared_weak

    Rc::clone(&rc); // quiet
    Arc::clone(&arc); // quiet
    LocalWeak::clone(&local_weak); // quiet
    SharedWeak::clone(&shared_weak); // quiet
}

fn trait_object_coercion() {
    let concrete = Arc::new(Callable);
    let _: Arc<dyn Callback> = concrete.clone(); // hit: concrete
}

macro_rules! return_value {
    ($value:expr) => {
        match Some($value) {
            Some(value) => value,
            None => return None,
        }
    };
}

fn macro_receiver() -> Option<Rc<u8>> {
    let pointer = Rc::new(7);
    Some(return_value!(pointer).clone()) // hit: return_value!(pointer)
}

fn cyclic_weak_receiver() {
    let _cycle = Rc::new_cyclic(|weak| {
        let _erased = weak.clone() as LocalWeak<dyn Fn()>; // hit: weak
        || {}
    });
}

fn reference_layers(mut pointer: Rc<str>, shared: &Rc<str>, exclusive: &mut Rc<str>) {
    pointer.clone(); // hit: pointer
    shared.clone(); // hit: shared
    exclusive.clone(); // hit: exclusive

    (pointer).clone(); // hit: (pointer)
    (&pointer).clone(); // hit: (&pointer)
    (&mut pointer).clone(); // hit: (&mut pointer)
}

fn unrelated_clone_controls(text: String, boxed: Box<String>, shared: &String) {
    text.clone(); // quiet
    boxed.clone(); // quiet
    shared.clone(); // quiet
}

mod lookalike {
    struct Rc<T>(T);

    impl<T: Clone> Rc<T> {
        fn clone(&self) -> Self {
            Self(self.0.clone())
        }
    }

    pub fn quiet() {
        let value = Rc(String::from("text"));
        value.clone(); // quiet
    }
}

#[allow(clippy::clone_on_ref_ptr)]
fn allowed(pointer: std::sync::Arc<String>) {
    pointer.clone(); // quiet
}

#[expect(clippy::clone_on_ref_ptr)]
fn expected(pointer: std::rc::Rc<String>) {
    pointer.clone(); // quiet
}

fn main() {}
