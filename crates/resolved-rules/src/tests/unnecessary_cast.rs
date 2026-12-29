use crate::cast_lossless::Cast;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Constant, Fact, Facts, Provenance, Type};

fn reports(text: &str, source: Type, target: Type) -> Option<bool> {
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let cast = tree
        .syntax()
        .descendants()
        .find_map(|node| Cast::lower(&node))?;
    let [source_ask, target_ask] = cast.asks();
    let facts: Facts = [
        Fact {
            ask: source_ask,
            answer: Answer::Type(source),
            provenance: Provenance::Source,
        },
        Fact {
            ask: target_ask,
            answer: Answer::Type(target),
            provenance: Provenance::Source,
        },
    ]
    .into_iter()
    .collect();
    Some(super::check(&cast, &facts).is_some())
}

#[test]
fn reports_equal_primitive_casts_and_keeps_different_or_aliased_targets() {
    assert_eq!(
        reports(
            "fn f() { let _ = 1i32 as i32; }",
            Type::Integer("i32".to_owned()),
            Type::Integer("i32".to_owned()),
        ),
        Some(true)
    );
    assert_eq!(
        reports(
            "fn f() { let _ = 1i32 as u32; }",
            Type::Integer("i32".to_owned()),
            Type::Integer("u32".to_owned()),
        ),
        Some(false)
    );
    assert_eq!(
        reports(
            "type Alias = i32; fn f() { let _ = 1i32 as Alias; }",
            Type::Integer("i32".to_owned()),
            Type::Integer("i32".to_owned()),
        ),
        Some(false)
    );
    assert_eq!(
        reports(
            "fn f(value: i32) { let _ = value as i32; }",
            Type::Integer("i32".to_owned()),
            Type::Integer("i32".to_owned()),
        ),
        Some(false)
    );
    assert_eq!(
        reports(
            "mod source { fn value() -> i32 { 1 } } fn f() { let _ = source::value() as i32; }",
            Type::Integer("i32".to_owned()),
            Type::Integer("i32".to_owned()),
        ),
        Some(false)
    );
}

fn local(code: &str, unadjusted: bool) -> Option<bool> {
    let tree = SourceFile::parse(code, Edition::Edition2024).tree();
    let cast = tree
        .syntax()
        .descendants()
        .filter_map(|node| Cast::lower(&node))
        .last()?;
    let [source, target] = cast.asks();
    let number = || Answer::Type(Type::Integer("u16".to_owned()));
    let evidence = whippy_evidence::Ask {
        span: source.span,
        want: whippy_evidence::Want::UnadjustedExpression,
    };
    let facts = [
        (source, number()),
        (target, number()),
        (evidence, Answer::Holds(unadjusted)),
    ]
    .into_iter()
    .map(|(ask, answer)| Fact {
        ask,
        answer,
        provenance: Provenance::Source,
    })
    .collect();
    Some(super::check(&cast, &facts).is_some())
}

#[test]
fn named_primitive_casts_require_unadjusted_locals() {
    let input = "fn f(x: u16) -> u16 { x as u16 }";
    assert_eq!(local(input, true), Some(true));
    assert_eq!(local(input, false), Some(false));
    assert_eq!(
        local("fn f() -> u16 { let x = 5u16; x as u16 }", true),
        Some(true)
    );
    assert_eq!(
        local(
            "type N = u16; fn f() -> u16 { let x: N = 5; x as u16 }",
            true
        ),
        Some(false)
    );
    assert_eq!(
        local(
            "type N = u16; fn f() -> u16 { let x = 5 as N; x as u16 }",
            true
        ),
        Some(false)
    );
}

fn local_call(input: &str, primitive_origin: bool) -> Option<bool> {
    let tree = SourceFile::parse(input, Edition::Edition2024).tree();
    let cast = tree
        .syntax()
        .descendants()
        .find_map(|node| Cast::lower(&node))?;
    let [source, target] = cast.asks();
    let origin = cast.unnecessary_cast_source_question()?;
    let primitive = Answer::Type(Type::Integer("u16".to_owned()));
    let facts: Facts = [
        Fact {
            ask: source,
            answer: Answer::Type(Type::Integer("u16".to_owned())),
            provenance: Provenance::Source,
        },
        Fact {
            ask: target,
            answer: primitive,
            provenance: Provenance::Source,
        },
        Fact {
            ask: origin,
            answer: Answer::Holds(primitive_origin),
            provenance: Provenance::Source,
        },
    ]
    .into_iter()
    .collect();
    Some(super::check(&cast, &facts).is_some())
}

#[test]
fn accepts_only_proven_builtin_primitive_local_call_origins() {
    let input = "fn make() -> u16 { 1 } fn f() { let value = make(); value as u16; }";
    assert_eq!(local_call(input, true), Some(true));
    assert_eq!(local_call(input, false), Some(false));
}

fn integer_to_float(input: &str, value: i128, source_type: &str, target: &str) -> Option<bool> {
    let tree = SourceFile::parse(input, Edition::Edition2024).tree();
    let cast = tree
        .syntax()
        .descendants()
        .find_map(|node| Cast::lower(&node))?;
    let [source, output] = cast.asks();
    let literal = cast.integer_to_float_literal_question()?;
    let facts: Facts = [
        Fact {
            ask: source,
            answer: Answer::Type(Type::Integer(source_type.to_owned())),
            provenance: Provenance::Source,
        },
        Fact {
            ask: output,
            answer: Answer::Type(Type::Float(target.to_owned())),
            provenance: Provenance::Source,
        },
        Fact {
            ask: literal,
            answer: Answer::Constant(Constant::Integer(value)),
            provenance: Provenance::Source,
        },
    ]
    .into_iter()
    .collect();
    Some(super::check(&cast, &facts).is_some())
}

#[test]
fn reports_only_nonzero_decimal_integer_literals_within_float_mantissas() {
    assert_eq!(
        integer_to_float("fn f() { let _ = 100 as f32; }", 100, "i32", "f32"),
        Some(true)
    );
    assert_eq!(
        integer_to_float("fn f() { let _ = -100 as f64; }", -100, "i32", "f64"),
        Some(true)
    );
    assert_eq!(
        integer_to_float("fn f() { let _ = -(1) as f32; }", -1, "i32", "f32"),
        None
    );
    assert_eq!(
        integer_to_float(
            "fn f() { let _ = 16_777_217 as f32; }",
            16_777_217,
            "i32",
            "f32"
        ),
        Some(false)
    );
    assert_eq!(
        integer_to_float(
            "fn f() { let _ = 4_503_599_627_370_497_i64 as f64; }",
            4_503_599_627_370_497,
            "i64",
            "f64"
        ),
        Some(false)
    );
    assert_eq!(
        integer_to_float("fn f() { let _ = 0 as f32; }", 0, "i32", "f32"),
        Some(false)
    );
    assert_eq!(
        integer_to_float("fn f() { let _ = 0x10 as f32; }", 16, "i32", "f32"),
        None
    );
    assert_eq!(
        integer_to_float(
            "type F = f32; fn f() { let _ = 100 as F; }",
            100,
            "i32",
            "f32"
        ),
        None
    );
    assert_eq!(
        integer_to_float(
            "fn value() -> i32 { 100 } fn f() { let _ = value() as f32; }",
            100,
            "i32",
            "f32"
        ),
        None
    );
}

#[test]
fn matches_the_f32_mantissa_bit_boundary() {
    assert_eq!(
        integer_to_float(
            "fn f() { let _ = 8_388_607 as f32; }",
            8_388_607,
            "i32",
            "f32"
        ),
        Some(true)
    );
    assert_eq!(
        integer_to_float(
            "fn f() { let _ = 8_388_608 as f32; }",
            8_388_608,
            "i32",
            "f32"
        ),
        Some(false)
    );
}

#[test]
fn matches_the_f64_mantissa_bit_boundary() {
    assert_eq!(
        integer_to_float(
            "fn f() { let _ = 4_503_599_627_370_495_i64 as f64; }",
            4_503_599_627_370_495,
            "i64",
            "f64"
        ),
        Some(true)
    );
    assert_eq!(
        integer_to_float(
            "fn f() { let _ = 4_503_599_627_370_496_i64 as f64; }",
            4_503_599_627_370_496,
            "i64",
            "f64"
        ),
        Some(false)
    );
}
