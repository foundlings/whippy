#![warn(deprecated_where_clause_location)]
#![allow(dead_code, type_alias_bounds)]

macro_rules! generated_associated_type {
    ($name:ident) => {
        type $name<'a> where Self: 'a = &'a ();
    };
}

trait Values {
    type Single<'a> where Self: 'a;
    type Multi<U> where U: Copy;
    type Trailing<'a> where Self: 'a;
    type Plain;
    type Allowed<'a> where Self: 'a;
    type Expected<'a> where Self: 'a;
    type MacroGenerated<'a> where Self: 'a;
}

struct Holder<T>(T);

impl<T> Values for Holder<T>
where
    T: 'static,
{
    type Single<'a> /* target */ where Self: 'a = &'a ();
    type Multi<U>
        /* target */ where U: Copy
        = U;
    type Trailing<'a> = &'a () where Self: 'a;
    type Plain = T;
    #[allow(deprecated_where_clause_location)]
    type Allowed<'a> where Self: 'a = &'a ();
    #[expect(deprecated_where_clause_location)]
    type Expected<'a> where Self: 'a = &'a ();
    generated_associated_type!(MacroGenerated);
}

type Alias<U> where U: Copy = U;

fn main() {}
