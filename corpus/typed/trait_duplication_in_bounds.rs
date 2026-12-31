#![warn(clippy::trait_duplication_in_bounds)]

trait Family<T> {}

fn repeated_function<T: Clone + Clone + Clone + Copy>(_: T) {}

fn repeated_where<T>(_: T)
where
    T: Clone + Clone + Copy,
{
}

trait RepeatedSupertrait: Clone + Clone + Copy {}

trait RepeatedSelfClause {
    fn check()
    where
        Self: Clone + Clone + Copy;
}

trait RepeatedTraitParameter<T: Clone + Clone + Copy> {
    fn check();
}

trait RepeatedTraitWhere<T> {
    fn check()
    where
        T: Clone + Clone + Copy;
}

fn repeated_generic_arguments<T: Family<u64> + Family<u32> + Family<u64>>(_: T) {}

mod local {
    pub trait Clone {}
}

fn repeated_qualified_path<T: std::clone::Clone + Clone + local::Clone>(_: T) {}

fn distinct_arguments<T: Family<u64> + Family<u32>>(_: T) {}

type Wide = u64;

fn distinct_alias_argument<T: Family<u64> + Family<Wide>>(_: T) {}

fn associated_binding<T: Iterator<Item: Clone + Clone>>(_: T) {}

fn projected_subject<T: Iterator>()
where
    T::Item: Clone + Clone,
{
}

fn distinct_subjects<T: Clone, U: Clone>(_: T, _: U) {}

mod left {
    pub trait Marker {}
}

mod right {
    pub trait Marker {}
}

fn same_name_different_traits<T: left::Marker + right::Marker>(_: T) {}

#[allow(clippy::trait_duplication_in_bounds)]
fn locally_allowed<T: Clone + Clone>() {}

fn distinct_call_arguments<F: Fn(u8) + Fn(u16)>(_: F) {}

fn main() {}
