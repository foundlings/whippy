#![allow(dead_code, unused)]
#![warn(clippy::redundant_pub_crate)]

mod sealed {
    pub(crate) fn direct() {} // lint
    mod nested {
        pub(crate) fn hidden() {} // lint
    }
    pub(crate) mod restricted { // lint
        pub(crate) fn child() {} // lint
    }
    pub mod visible {
        pub(crate) fn private_through_parent() {} // lint
    }
    #[allow(clippy::redundant_pub_crate)]
    pub(crate) fn allowed() {}
}

pub(crate) fn root_item() {}
pub(crate) mod root_module {
    pub(crate) fn direct() {} // lint
    mod nested {
        pub(crate) fn hidden() {} // lint
    }
    pub(crate) mod narrowed { // lint
        pub(crate) fn child() {} // lint
    }
    pub mod visible {
        pub(crate) fn private_through_parent() {} // lint
    }
}

pub mod public_api {
    pub(crate) fn direct() {}
    mod nested {
        pub(crate) fn hidden() {} // lint
    }
    pub(crate) mod narrowed {
        pub(crate) fn child() {} // lint
    }
    pub mod visible {
        pub(crate) fn public_through_parent() {}
    }
}

mod globbed {
    pub(crate) fn direct() {} // lint
    mod nested {
        pub(crate) fn hidden() {} // lint
    }
    pub(crate) mod narrowed { // lint
        pub(crate) fn child() {} // lint
    }
    pub mod surfaced {
        pub(crate) fn public_through_reexport() {}
    }
}
pub use globbed::*;

mod named_source {
    pub mod surfaced {
        pub(crate) fn public_through_reexport() {}
    }
}
pub use named_source::surfaced as named_surface;

mod imports {
    pub mod contents {}
    pub(crate) use contents::*; // lint
    pub(crate) use contents::{*}; // lint
}

mod macro_exports {
    macro_rules! local_macro {
        () => {};
    }
    pub(crate) use local_macro;
}

mod toggled_source {
    pub mod surfaced {
        pub(crate) fn toggled_visibility() {} // toggle
    }
}
pub use toggled_source::surfaced as toggled_surface;

fn main() {}
