#![crate_type = "lib"]
#![allow(dead_code)]
#![warn(async_fn_in_trait)]

pub trait RootRequired {
    async fn required(&self); // expect
}

pub trait RootProvided {
    async fn provided(&self) {} // expect
}

pub mod public_api {
    pub trait NestedRequired {
        async fn required(&self); // expect
    }

    pub mod nested_api {
        pub trait DeepProvided {
            async fn provided(&self) {} // expect
        }
    }

    pub(crate) trait CrateOnly {
        async fn hidden(&self);
    }

    mod private_api {
        pub trait Hidden {
            async fn hidden(&self);
        }
    }
}

pub(crate) trait CrateOnlyRoot {
    async fn hidden(&self);
}

pub mod restricted {
    pub(super) trait Restricted {
        async fn hidden(&self);
    }
}

pub fn local() {
    pub trait Local { async fn hidden(&self); }
}

pub trait Synchronous {
    fn call(&self);
}

#[allow(async_fn_in_trait)]
pub trait LocallyAllowed {
    async fn quiet(&self);
}

#[expect(async_fn_in_trait)]
pub trait LocallyExpected {
    async fn quiet(&self);
}

pub struct Service;

impl Service {
    pub async fn inherent(&self) {}
}

impl RootRequired for Service {
    async fn required(&self) {}
}

pub async fn free() {}

pub fn main() {}
