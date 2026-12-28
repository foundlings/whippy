//! Match arms with one body that could be written as one arm.
//!
//! An arm may only move past arms whose patterns certainly match other values;
//! wherever that is not certain the arms are left alone.
use ra_ap_hir::{ModuleDef, PathResolution, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode,
    ast::{self, HasName},
};
use whippy_evidence::{Answer, Reason, Span};
use crate::answer::node;

type Sema<'db> = Semantics<'db, RootDatabase>;

/// What a pattern certainly requires of a value.
enum Shape {
    Variant(ra_ap_hir::EnumVariant, Vec<Shape>),
    Literal(Value),
    /// Components before and after a `..`, or all of them.
    Tuple(Vec<Shape>, Option<Vec<Shape>>),
    Either(Vec<Shape>),
    Unknown,
}

#[derive(PartialEq, Eq)]
enum Value {
    Integer(u128),
    Boolean(bool),
    Text(String),
    Bytes(Vec<u8>),
}

fn literal_shape(pat: &ast::LiteralPat) -> Result<Shape, Reason> {
    use ast::LiteralKind;
    // As in the pinned arm comparison, a negated pattern cannot prove
    // two arms disjoint. This also keeps -0 from moving across 0.
    if pat.minus_token().is_some() {
        return Ok(Shape::Unknown);
    }
    let value = match pat.literal().ok_or(Reason::NoNode)?.kind() {
        LiteralKind::IntNumber(number) => Value::Integer(
            number
                .value()
                .map_err(|_bad_integer| Reason::InvalidLiteral)?,
        ),
        LiteralKind::Byte(byte) => Value::Integer(u128::from(
            byte.value().map_err(|_bad_byte| Reason::InvalidLiteral)?,
        )),
        LiteralKind::Char(ch) => Value::Integer(u128::from(
            ch.value().map_err(|_bad_char| Reason::InvalidLiteral)?,
        )),
        LiteralKind::Bool(value) => Value::Boolean(value),
        LiteralKind::String(text) => Value::Text(
            text.value()
                .map_err(|_bad_string| Reason::InvalidLiteral)?
                .into_owned(),
        ),
        LiteralKind::ByteString(bytes) => Value::Bytes(
            bytes
                .value()
                .map_err(|_bad_bytes| Reason::InvalidLiteral)?
                .into_owned(),
        ),
        LiteralKind::CString(_) | LiteralKind::FloatNumber(_) => return Ok(Shape::Unknown),
    };
    Ok(Shape::Literal(value))
}

fn disjoint(a: &Shape, b: &Shape) -> bool {
    match (a, b) {
        (Shape::Either(options), other) => options.iter().all(|one| disjoint(one, other)),
        (other, Shape::Either(options)) => options.iter().all(|one| disjoint(other, one)),
        (Shape::Literal(x), Shape::Literal(y)) => x != y,
        (Shape::Variant(x, xs), Shape::Variant(y, ys)) => {
            x != y || xs.iter().zip(ys).any(|(p, q)| disjoint(p, q))
        },
        (Shape::Tuple(front, back), Shape::Tuple(other_front, other_back)) => {
            front.iter().zip(other_front).any(|(p, q)| disjoint(p, q))
                || back
                    .as_ref()
                    .zip(other_back.as_ref())
                    .is_some_and(|(p, q)| {
                        p.iter()
                            .rev()
                            .zip(q.iter().rev())
                            .any(|(p, q)| disjoint(p, q))
                    })
        },
        (
            Shape::Variant(..) | Shape::Literal(_) | Shape::Tuple(..) | Shape::Unknown,
            Shape::Variant(..) | Shape::Literal(_) | Shape::Tuple(..) | Shape::Unknown,
        ) => false,
    }
}

fn variant(found: Option<PathResolution<'_>>) -> Option<ra_ap_hir::EnumVariant> {
    match found {
        Some(PathResolution::Def(ModuleDef::EnumVariant(variant))) => Some(variant),
        _ => None,
    }
}

fn parts(
    sema: &Sema<'_>,
    patterns: impl Iterator<Item = ast::Pat>,
) -> Result<(Vec<Shape>, Option<Vec<Shape>>), Reason> {
    let mut front = Vec::new();
    let mut back = None::<Vec<Shape>>;
    for pattern in patterns {
        if matches!(pattern, ast::Pat::RestPat(_)) {
            back = Some(Vec::new());
            continue;
        }
        let shape = shape(sema, &pattern)?;
        match &mut back {
            Some(back) => back.push(shape),
            None => front.push(shape),
        }
    }
    Ok((front, back))
}

fn shape(sema: &Sema<'_>, pattern: &ast::Pat) -> Result<Shape, Reason> {
    Ok(match pattern {
        ast::Pat::ParenPat(inner) => inner
            .pat()
            .map(|inner| shape(sema, &inner))
            .transpose()?
            .unwrap_or(Shape::Unknown),
        ast::Pat::RefPat(inner) => inner
            .pat()
            .map(|inner| shape(sema, &inner))
            .transpose()?
            .unwrap_or(Shape::Unknown),
        ast::Pat::OrPat(either) => Shape::Either(
            either
                .pats()
                .map(|one| shape(sema, &one))
                .collect::<Result<_, _>>()?,
        ),
        ast::Pat::LiteralPat(literal) => return literal_shape(literal),
        ast::Pat::TuplePat(tuple) => {
            let (front, back) = parts(sema, tuple.fields())?;
            Shape::Tuple(front, back)
        },
        ast::Pat::PathPat(named) => named
            .path()
            .and_then(|path| variant(sema.resolve_path(&path)))
            .map_or(Shape::Unknown, |found| Shape::Variant(found, Vec::new())),
        ast::Pat::TupleStructPat(named) => named
            .path()
            .and_then(|path| variant(sema.resolve_path(&path)))
            .map(|found| parts(sema, named.fields()).map(|(front, _)| Shape::Variant(found, front)))
            .transpose()?
            .unwrap_or(Shape::Unknown),
        ast::Pat::RecordPat(named) => named
            .path()
            .and_then(|path| variant(sema.resolve_path(&path)))
            .map_or(Shape::Unknown, |found| Shape::Variant(found, Vec::new())),
        ast::Pat::IdentPat(binding) => match sema.resolve_bind_pat_to_const(binding) {
            Some(ModuleDef::EnumVariant(found)) => Shape::Variant(found, Vec::new()),
            _ => Shape::Unknown,
        },
        ast::Pat::BoxPat(_)
        | ast::Pat::CfgPredPat(_)
        | ast::Pat::ConstBlockPat(_)
        | ast::Pat::DerefPat(_)
        | ast::Pat::MacroPat(_)
        | ast::Pat::NotNull(_)
        | ast::Pat::RangePat(_)
        | ast::Pat::RestPat(_)
        | ast::Pat::SlicePat(_)
        | ast::Pat::WildcardPat(_) => Shape::Unknown,
    })
}

/// The body without layout and comments.
fn written(body: &SyntaxNode) -> Vec<String> {
    body.descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .map(|token| token.text().to_owned())
        .collect()
}

struct Arm<'db> {
    start: u32,
    body: Vec<String>,
    /// Names the pattern binds with their types, sorted.
    bindings: Vec<(String, Option<Type<'db>>)>,
    shape: Shape,
}

fn bindings<'db>(sema: &Sema<'db>, pattern: &ast::Pat) -> Vec<(String, Option<Type<'db>>)> {
    let mut found = pattern
        .syntax()
        .descendants()
        .filter_map(ast::IdentPat::cast)
        .filter(|binding| sema.resolve_bind_pat_to_const(binding).is_none())
        .filter_map(|binding| {
            let name = binding.name()?.text().to_string();
            let ty = sema.to_def(&binding).map(|local| local.ty(sema.db));
            Some((name, ty))
        })
        .collect::<Vec<_>>();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// The arm each mergeable group is reported at, as the offset it starts at.
pub fn of(sema: &Sema<'_>, source: &ast::SourceFile, span: Span) -> Result<Answer, Reason> {
    let scrutinized = node::<ast::MatchExpr>(source, span).ok_or(Reason::NoNode)?;
    let list = scrutinized.match_arm_list().ok_or(Reason::NoNode)?;
    let mut arms = Vec::new();
    for arm in list.arms() {
        let (Some(pattern), Some(body)) = (arm.pat(), arm.expr()) else {
            return Err(Reason::NoNode);
        };
        // A guard or a configured arm makes its position part of its meaning.
        let fixed = arm.guard().is_some()
            || arm
                .syntax()
                .children()
                .any(|child| child.kind() == SyntaxKind::ATTR);
        // Two declarations of the same text are still two different things.
        let declares = body.syntax().descendants().any(|inner| {
            ast::Item::can_cast(inner.kind()) && !ast::MacroCall::can_cast(inner.kind())
        });
        arms.push(Arm {
            start: arm.syntax().text_range().start().into(),
            body: if fixed || declares {
                Vec::new()
            } else {
                written(body.syntax())
            },
            bindings: bindings(sema, &pattern),
            shape: if arm.guard().is_some() {
                Shape::Unknown
            } else {
                shape(sema, &pattern)?
            },
        });
    }
    // Every arm between two others must be passable by the one that moves.
    let passable = |mover: &Arm<'_>, from: usize, to: usize| {
        arms.get(from.saturating_add(1)..to).is_some_and(|between| {
            between.iter().all(|arm| {
                arm.body == mover.body && arm.bindings == mover.bindings
                    || disjoint(&arm.shape, &mover.shape)
            })
        })
    };
    let mut grouped = vec![false; arms.len()];
    let mut reported = Vec::new();
    for (index, first) in arms.iter().enumerate() {
        if first.body.is_empty() || grouped.get(index).copied().unwrap_or(true) {
            continue;
        }
        let mut merged = false;
        for (other, second) in arms.iter().enumerate().skip(index.saturating_add(1)) {
            if second.body != first.body || second.bindings != first.bindings {
                continue;
            }
            if passable(second, index, other) || passable(first, index, other) {
                if let Some(done) = grouped.get_mut(other) {
                    *done = true;
                }
                merged = true;
            }
        }
        if merged {
            reported.push(first.start);
        }
    }
    Ok(Answer::Offsets(reported))
}
