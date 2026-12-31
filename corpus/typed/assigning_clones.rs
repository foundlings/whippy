#![warn(clippy::assigning_clones)]
#![allow(dead_code)]

struct HasCloneFrom;

impl Clone for HasCloneFrom {
    fn clone(&self) -> Self {
        Self
    }

    fn clone_from(&mut self, source: &Self) {
        *self = source.clone(); // quiet
    }
}

fn method_owned(mut_thing: &mut HasCloneFrom, value_thing: HasCloneFrom) {
    *mut_thing = value_thing.clone(); // hit
}

fn method_shared(mut_thing: &mut HasCloneFrom, ref_thing: &HasCloneFrom) {
    *mut_thing = ref_thing.clone(); // hit
}

fn method_local(mut mut_thing: HasCloneFrom, ref_thing: &HasCloneFrom) {
    mut_thing = ref_thing.clone(); // hit
}

fn trait_mut_ref(mut_thing: &mut HasCloneFrom, ref_thing: &HasCloneFrom) {
    *mut_thing = Clone::clone(ref_thing); // hit
}

fn trait_local(mut mut_thing: HasCloneFrom, ref_thing: &HasCloneFrom) {
    mut_thing = Clone::clone(ref_thing); // hit
}

fn trait_again(mut_thing: &mut HasCloneFrom, ref_thing: &HasCloneFrom) {
    *mut_thing = Clone::clone(ref_thing); // hit
}

fn type_qualified(mut_thing: &mut HasCloneFrom, ref_thing: &HasCloneFrom) {
    *mut_thing = HasCloneFrom::clone(ref_thing); // hit
}

fn fully_qualified(mut_thing: &mut HasCloneFrom, ref_thing: &HasCloneFrom) {
    *mut_thing = <HasCloneFrom as Clone>::clone(ref_thing); // hit
}

fn initialized_local(source: HasCloneFrom) -> HasCloneFrom {
    let mut destination = HasCloneFrom;
    destination = source.clone(); // hit
    destination
}

fn rebound_source(destination: &mut HasCloneFrom, source: &HasCloneFrom) {
    let rebound = source;
    *destination = rebound.clone(); // gap
}

#[derive(Clone)]
struct Derived;

fn derived_is_quiet(destination: &mut Derived, source: &Derived) {
    *destination = source.clone(); // quiet
}

struct WithoutCloneFrom;

impl Clone for WithoutCloneFrom {
    fn clone(&self) -> Self {
        Self
    }
}

fn default_clone_from_is_quiet(destination: &mut WithoutCloneFrom, source: &WithoutCloneFrom) {
    *destination = source.clone(); // quiet
}

struct Fake;

impl Fake {
    fn clone(&self) -> Self {
        Self
    }
}

fn inherent_clone_is_quiet(mut destination: Fake, source: Fake) {
    destination = source.clone(); // quiet
}

fn generic_clone_is_quiet<T: Clone>(destination: &mut T, source: &T) {
    *destination = source.clone(); // quiet
}

fn uninitialized_is_quiet(source: HasCloneFrom) {
    let destination;
    destination = source.clone(); // quiet
}

fn local_allow_is_quiet(mut destination: HasCloneFrom, source: HasCloneFrom) {
    #[allow(clippy::assigning_clones)]
    {
        destination = source.clone(); // quiet
    }
}

fn main() {}

#[cfg(test)]
mod test_control {
    use super::HasCloneFrom;

    #[test]
    fn test_assignment_is_quiet() {
        let mut destination = HasCloneFrom;
        let source = HasCloneFrom;
        destination = source.clone(); // quiet
    }
}

fn borrowed_destination(mut destination: HasCloneFrom) {
    let borrowed = &destination;
    destination = borrowed.clone(); // quiet
}

struct Inherent;
impl Clone for Inherent {
    fn clone(&self) -> Self { Self }
    fn clone_from(&mut self, _: &Self) {}
}
impl Inherent {
    fn clone(&self) -> Self { Self }
}
fn shadow_method(mut destination: Inherent, source: Inherent) {
    destination = source.clone(); // quiet
}

mod custom {
    use super::HasCloneFrom;
    trait Clone {
        fn clone(&self) -> Self;
    }
    impl Clone for HasCloneFrom {
        fn clone(&self) -> Self { Self }
    }
    fn shadow_trait(mut destination: HasCloneFrom, source: &HasCloneFrom) {
        destination = Clone::clone(source); // quiet
    }
}
