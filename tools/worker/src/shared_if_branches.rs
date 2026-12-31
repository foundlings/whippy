//! Validate shared written statements against binding, type and drop evidence.
use ra_ap_hir::{Local, PathResolution, Type};
use ra_ap_syntax::{AstNode, SourceFile, SyntaxNode, ast};
use whippy_evidence::{Answer, Reason, SharedIf, Span};

use crate::{answer::node, extraction::Sema, needs_drop};

struct Branch {
    statements: Vec<ast::Stmt>,
    tail: Option<ast::Expr>,
}

impl Branch {
    fn of(block: &ast::BlockExpr) -> Result<Self, Reason> {
        let list = block.stmt_list().ok_or(Reason::NoNode)?;
        Ok(Self {
            statements: list.statements().collect(),
            tail: list.tail_expr(),
        })
    }
}

fn tokens(node: &SyntaxNode) -> impl Iterator<Item = ra_ap_syntax::SyntaxToken> + use<> {
    node.descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
}

fn paths<'db>(
    sema: &Sema<'db>,
    node: &SyntaxNode,
) -> impl Iterator<Item = PathResolution<'db>> + use<'db> {
    let direct = node
        .descendants()
        .filter_map(ast::PathExpr::cast)
        .filter_map(|path| sema.resolve_path(&path.path()?));
    let expanded = node
        .descendants()
        .filter_map(ast::MacroCall::cast)
        .filter_map(|call| call.token_tree())
        .flat_map(|tree| {
            tokens(tree.syntax()).filter(|token| token.kind() == ra_ap_syntax::SyntaxKind::IDENT)
        })
        .filter_map(|token| {
            sema.descend_into_macros_exact(token)
                .into_iter()
                .find_map(|expanded| {
                    let path = expanded.parent_ancestors().find_map(ast::PathExpr::cast)?;
                    sema.resolve_path(&path.path()?)
                })
        });
    direct.chain(expanded).collect::<Vec<_>>().into_iter()
}

fn bindings<'db>(
    sema: &Sema<'db>,
    node: &SyntaxNode,
) -> Result<Vec<(Local<'db>, Type<'db>)>, Reason> {
    node.descendants()
        .filter_map(ast::IdentPat::cast)
        .filter(|binding| sema.resolve_bind_pat_to_const(binding).is_none())
        .map(|binding| {
            let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
            let ty = local.ty(sema.db);
            if ty.contains_unknown() {
                return Err(Reason::UnknownType);
            }
            Ok((local, ty))
        })
        .collect()
}

fn equivalent<'db>(
    sema: &Sema<'db>,
    left: &SyntaxNode,
    right: &SyntaxNode,
    locals: &mut Vec<(Local<'db>, Local<'db>)>,
) -> Result<bool, Reason> {
    if !tokens(left)
        .map(|token| (token.kind(), token.text().to_owned()))
        .eq(tokens(right).map(|token| (token.kind(), token.text().to_owned())))
    {
        return Ok(false);
    }
    let lhs = bindings(sema, left)?;
    let rhs = bindings(sema, right)?;
    if !lhs
        .iter()
        .map(|(_, ty)| ty)
        .eq(rhs.iter().map(|(_, ty)| ty))
    {
        return Ok(false);
    }
    let previous = locals.len();
    locals.extend(lhs.into_iter().zip(rhs).map(|((a, _), (b, _))| (a, b)));
    let mut right_paths = paths(sema, right);
    for left in paths(sema, left) {
        let Some(right) = right_paths.next() else {
            locals.truncate(previous);
            return Ok(false);
        };
        let paired = match (left, right) {
            (PathResolution::Local(a), PathResolution::Local(b)) => locals.contains(&(a, b)),
            _ => false,
        };
        if left != right && !paired {
            locals.truncate(previous);
            return Ok(false);
        }
    }
    Ok(right_paths.next().is_none())
}

fn has_drop(sema: &Sema<'_>, statement: &ast::Stmt) -> Result<bool, Reason> {
    let ast::Stmt::LetStmt(binding) = statement else {
        return Ok(false);
    };
    let pat = binding.pat().ok_or(Reason::NoNode)?;
    let ty = sema.type_of_pat(&pat).ok_or(Reason::UnknownType)?.original;
    needs_drop::of_type(sema, &ty)
}

fn touches_condition(
    sema: &Sema<'_>,
    statement: &ast::Stmt,
    inputs: &[PathResolution<'_>],
) -> bool {
    // Conservatively exclude statements that use a condition local until
    // read-only mentions and mutable calls can be distinguished.
    paths(sema, statement.syntax())
        .any(|path| matches!(path, PathResolution::Local(_)) && inputs.contains(&path))
}

enum Prefix {
    Movable(usize),
    OrderedDrop(usize),
}

fn shared_prefix<'db>(
    sema: &Sema<'db>,
    first: &Branch,
    rest: &[Branch],
    conditions: &[PathResolution<'db>],
    locals: &mut [Vec<(Local<'db>, Local<'db>)>],
) -> Result<Prefix, Reason> {
    for (index, statement) in first.statements.iter().enumerate() {
        if has_drop(sema, statement)? {
            return Ok(Prefix::OrderedDrop(index));
        }
        if touches_condition(sema, statement, conditions) {
            return Ok(Prefix::Movable(index));
        }
        for (branch, locals) in rest.iter().zip(locals.iter_mut()) {
            let Some(other) = branch.statements.get(index) else {
                return Ok(Prefix::Movable(index));
            };
            if !equivalent(sema, statement.syntax(), other.syntax(), locals)? {
                return Ok(Prefix::Movable(index));
            }
        }
    }
    Ok(Prefix::Movable(first.statements.len()))
}

fn shared_suffix<'db>(
    sema: &Sema<'db>,
    first: &Branch,
    rest: &[Branch],
    prefix: usize,
    locals: &[Vec<(Local<'db>, Local<'db>)>],
) -> Result<Option<ra_ap_syntax::TextRange>, Reason> {
    let last = rest.last().ok_or(Reason::NoNode)?;
    let available = rest
        .iter()
        .map(|branch| branch.statements.len())
        .fold(first.statements.len(), usize::min)
        .saturating_sub(prefix);
    for count in (0..=available).rev() {
        let mut valid = true;
        for (branch, bindings) in rest.iter().zip(locals) {
            let mut locals = bindings.clone();
            let lhs = first.statements.iter().skip(
                first
                    .statements
                    .len()
                    .checked_sub(count)
                    .ok_or(Reason::NoNode)?,
            );
            let rhs = branch.statements.iter().skip(
                branch
                    .statements
                    .len()
                    .checked_sub(count)
                    .ok_or(Reason::NoNode)?,
            );
            for (left, right) in lhs.zip(rhs) {
                if !equivalent(sema, left.syntax(), right.syntax(), &mut locals)? {
                    valid = false;
                    break;
                }
            }
            valid &= match (&first.tail, &branch.tail) {
                (Some(left), Some(right)) => {
                    equivalent(sema, left.syntax(), right.syntax(), &mut locals)?
                },
                (None, None) => true,
                _ => false,
            };
            if !valid {
                break;
            }
        }
        if valid {
            let start = if count == 0 {
                last.tail.as_ref().map(|tail| tail.syntax().text_range())
            } else {
                last.statements
                    .get(
                        last.statements
                            .len()
                            .checked_sub(count)
                            .ok_or(Reason::NoNode)?,
                    )
                    .map(|statement| statement.syntax().text_range())
            };
            return Ok(start);
        }
    }
    Ok(None)
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let mut branch = node::<ast::IfExpr>(source, span).ok_or(Reason::NoNode)?;
    let mut blocks = Vec::new();
    let mut conditions = Vec::new();
    loop {
        let condition = branch.condition().ok_or(Reason::NoNode)?;
        conditions.extend(paths(sema, condition.syntax()));
        blocks.push(Branch::of(&branch.then_branch().ok_or(Reason::NoNode)?)?);
        match branch.else_branch().ok_or(Reason::NoNode)? {
            ast::ElseBranch::IfExpr(next) => branch = next,
            ast::ElseBranch::Block(last) => {
                blocks.push(Branch::of(&last)?);
                break;
            },
        }
    }
    let (first, rest) = blocks.split_first().ok_or(Reason::NoNode)?;
    let mut locals = vec![Vec::new(); rest.len()];
    let (prefix, suffix) = match shared_prefix(sema, first, rest, &conditions, &mut locals)? {
        Prefix::Movable(count) => (count, shared_suffix(sema, first, rest, count, &locals)?),
        Prefix::OrderedDrop(count) => (count, None),
    };
    let result = match (prefix > 0, suffix) {
        (true, Some(_)) => SharedIf::Both,
        (true, None) => SharedIf::Prefix,
        (false, Some(range)) => {
            let start: u32 = range.start().into();
            let text = source.syntax().text().to_string();
            let at = usize::try_from(start).map_err(|_overflow| Reason::NoNode)?;
            let adjusted = if at.checked_sub(4).and_then(|left| text.get(left..at)) == Some("    ")
            {
                start.checked_sub(4).ok_or(Reason::NoNode)?
            } else {
                start
            };
            SharedIf::Suffix(Span {
                start: adjusted,
                end: range.end().into(),
            })
        },
        (false, None) => SharedIf::None,
    };
    Ok(Answer::SharedIf(result))
}
