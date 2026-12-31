#![warn(clippy::misnamed_getters)]

struct Base {
    a: u8,
    b: u8,
}

struct Wrapper {
    d: u8,
    inner: Base,
}

impl core::ops::Deref for Wrapper {
    type Target = Base;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl core::ops::DerefMut for Wrapper {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl Wrapper {
    fn a(&self) -> &u8 { // lint
        &self.b
    }

    fn a_mut(&mut self) -> &mut u8 { // lint
        &mut self.b
    }

    fn d(&self) -> &u8 { // lint
        &self.b
    }

    fn d_mut(&mut self) -> &mut u8 { // lint
        &mut self.b
    }
}

struct Different {
    expected: u16,
    inner: Base,
}

impl core::ops::Deref for Different {
    type Target = Base;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl Different {
    fn expected(&self) -> &u8 { // quiet: returned and expected field types differ
        &self.b
    }
}

struct Ambiguous {
    b: u8,
    inner: Base,
}

impl core::ops::Deref for Ambiguous {
    type Target = Base;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl Ambiguous {
    fn a(&self) -> &u8 { // quiet: direct and target declarations both contain `b`
        &self.b
    }
}

struct Direct {
    exact: u8,
}

impl Direct {
    fn exact(&self) -> &u8 { // quiet: correct field
        &self.exact
    }
}

struct Lookalike {
    wrong: u8,
    inner: Base,
}

impl Lookalike {
    fn target(&self) -> &Base {
        &self.inner
    }

    fn wrong(&self) -> &u8 { // quiet: a method named target does not auto-dereference fields
        &self.target().b
    }
}

fn main() {}
