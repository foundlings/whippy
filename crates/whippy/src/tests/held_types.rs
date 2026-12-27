#![allow(clippy::expect_used, reason = "writes to String are infallible")]

use super::{Declaration, Declared, enumerations, grown, grown_with_work};
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

fn declarations(text: &str) -> Vec<Declaration> {
    SourceFile::parse(text, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Declaration::lower(&node))
        .collect()
}

#[test]
fn an_enum_is_reached_through_holders_and_renames_but_not_by_an_unrelated_type() {
    let changed = declarations("struct Payload([u8; 512]);");
    let held = declarations(
        "struct Wrapper(Vec<Payload>); \
         enum Through { A, B(Wrapper) } \
         enum Renamed { A, B { load: Load } } \
         enum Unrelated { A, B([u8; 4000]) }",
    );
    let renames = [("Payload".to_owned(), "Load".to_owned())];
    let changed = Declared {
        declarations: &changed,
        renames: &[],
    };
    let held = Declared {
        declarations: &held,
        renames: &renames,
    };
    let names = grown(&[changed], &[changed, held]);
    assert_eq!(
        names.iter().copied().collect::<Vec<_>>(),
        ["Payload", "Renamed", "Through", "Wrapper"]
    );
    assert_eq!(enumerations(held, &names).len(), 2);
}

fn reference_grown<'a>(changed: &[Declared<'a>], all: &[Declared<'a>]) -> BTreeSet<&'a str> {
    let mut names = changed
        .iter()
        .flat_map(|file| file.declarations)
        .map(|declaration| declaration.name.as_str())
        .collect::<BTreeSet<_>>();
    loop {
        let found = all
            .iter()
            .flat_map(|file| {
                file.declarations
                    .iter()
                    .filter(|declaration| !names.contains(declaration.name.as_str()))
                    .filter(|declaration| declaration.holds_any(file.renames, &names))
            })
            .map(|declaration| declaration.name.as_str())
            .collect::<Vec<_>>();
        if found.is_empty() {
            return names;
        }
        names.extend(found);
    }
}

#[test]
fn closure_matches_the_scan_on_branches_cycles_aliases_and_duplicate_names() {
    let seed = declarations("struct Seed; struct Alias;");
    let left = declarations(
        "struct Left(Seed); struct Join(Left); struct Join(Alias); \
         struct CycleA(Join, CycleB); struct CycleB(CycleA); \
         struct UnseenA(UnseenB); struct UnseenB(UnseenA); struct WrongFile(Local);",
    );
    let right = declarations(
        "struct Right(Local); struct Direct(Seed); struct Join(Right); \
         struct DirectAlias(Alias); struct Wrong(SecondAlias);",
    );
    let seed = Declared {
        declarations: &seed,
        renames: &[],
    };
    let left = Declared {
        declarations: &left,
        renames: &[],
    };
    let right = Declared {
        declarations: &right,
        renames: &[
            ("Seed".to_owned(), "Local".to_owned()),
            ("Absent".to_owned(), "Alias".to_owned()),
            ("Local".to_owned(), "SecondAlias".to_owned()),
        ],
    };
    let all = [left, right];
    assert_eq!(
        grown(&[seed], &all),
        BTreeSet::from([
            "Alias",
            "CycleA",
            "CycleB",
            "Direct",
            "DirectAlias",
            "Join",
            "Left",
            "Right",
            "Seed",
        ])
    );
    assert_eq!(grown(&[seed], &all), reference_grown(&[seed], &all));
    assert_eq!(grown(&[], &all), reference_grown(&[], &all));
}

#[test]
fn reverse_ordered_chain_visits_declarations_once_and_expands_each_reached_name_once() {
    let length = 128;
    let mut source = String::new();
    for index in (1..=length).rev() {
        writeln!(source, "struct Type{index}(Type{});", index - 1)
            .expect("writing to a string cannot fail");
    }
    source.push_str("struct Unreachable;");
    let seed = declarations("struct Type0;");
    let chain = declarations(&source);
    let changed = [Declared {
        declarations: &seed,
        renames: &[],
    }];
    let all = [Declared {
        declarations: &chain,
        renames: &[],
    }];
    let mut visits = 0;
    let mut expansions = BTreeMap::<_, usize>::new();
    let names = grown_with_work(
        &changed,
        &all,
        || visits += 1,
        |name| *expansions.entry(name).or_insert(0) += 1,
    );
    assert_eq!(names, reference_grown(&changed, &all));
    assert_eq!(names.len(), length + 1);
    assert_eq!(
        expansions,
        names
            .iter()
            .map(|&name| (name, 1))
            .collect::<BTreeMap<_, _>>()
    );
    assert!(
        visits <= chain.len(),
        "visited {visits} declarations for {} inputs",
        chain.len()
    );
}
