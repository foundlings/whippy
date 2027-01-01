//! Resolve written patterns without making exhaustiveness guesses from names.
use ra_ap_hir::{Adt, EnumVariant, HasAttrs as _, ModuleDef, PathResolution, Semantics, StructKind};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs, HasName},
};
use whippy_evidence::{Answer, MatchesPattern, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn constructor(sema: &Sema<'_>, path: Option<ast::Path>) -> Result<ModuleDef, Reason> {
    let path = path.ok_or(Reason::NoNode)?;
    let PathResolution::Def(definition) = sema.resolve_path(&path).ok_or(Reason::Unresolved)?
    else {
        return Err(Reason::Unresolved);
    };
    Ok(definition)
}

fn same_crate(sema: &Sema<'_>, pattern: &SyntaxNode, variant: EnumVariant) -> Result<bool, Reason> {
    let scope = sema.scope(pattern).ok_or(Reason::Unresolved)?;
    Ok(scope.krate() == variant.module(sema.db).krate(sema.db))
}

fn permitted_variant(
    sema: &Sema<'_>,
    pattern: &SyntaxNode,
    variant: EnumVariant,
) -> Result<bool, Reason> {
    Ok(!variant.attrs(sema.db).is_non_exhaustive() || same_crate(sema, pattern, variant)?)
}

pub fn unit_variant(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let pattern = crate::answer::node::<ast::RecordPat>(source, span).ok_or(Reason::NoNode)?;
    let ModuleDef::EnumVariant(variant) = constructor(sema, pattern.path())? else {
        return Ok(Answer::Holds(false));
    };
    let holds = variant.kind(sema.db) == StructKind::Unit
        && permitted_variant(sema, pattern.syntax(), variant)?;
    Ok(Answer::Holds(holds))
}

enum ConstructorSyntax {
    Tuple,
    Braced,
}

impl ConstructorSyntax {
    fn accepts(self, kind: StructKind) -> bool {
        match self {
            Self::Tuple => kind == StructKind::Tuple,
            Self::Braced => matches!(kind, StructKind::Tuple | StructKind::Record),
        }
    }
}

fn irrefutable_constructor(
    sema: &Sema<'_>,
    pattern: &SyntaxNode,
    definition: ModuleDef,
    shape: ConstructorSyntax,
) -> Result<bool, Reason> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only constructors can make the pattern irrefutable"
    )]
    match definition {
        ModuleDef::Adt(Adt::Struct(item)) => Ok(shape.accepts(item.kind(sema.db))),
        ModuleDef::EnumVariant(variant) => {
            let enumeration = variant.parent_enum(sema.db);
            Ok(shape.accepts(variant.kind(sema.db))
                && enumeration.variants(sema.db).len() == 1
                && permitted_variant(sema, pattern, variant)?
                && (!enumeration.attrs(sema.db).is_non_exhaustive()
                    || same_crate(sema, pattern, variant)?))
        },
        _ => Ok(false),
    }
}

fn binding(sema: &Sema<'_>, ident: &ast::IdentPat) -> bool {
    sema.resolve_bind_pat_to_const(ident).is_none() && sema.to_def(ident).is_some()
}

pub fn infallible_tuple(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let pattern = crate::answer::node::<ast::TupleStructPat>(source, span).ok_or(Reason::NoNode)?;
    let definition = constructor(sema, pattern.path())?;
    if !irrefutable_constructor(sema, pattern.syntax(), definition, ConstructorSyntax::Tuple)? {
        return Ok(Answer::Holds(false));
    }
    let holds = pattern
        .syntax()
        .descendants()
        .find_map(ast::IdentPat::cast)
        .is_some_and(|ident| binding(sema, &ident));
    Ok(Answer::Holds(holds))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PatternPolicy {
    Binding,
    Iterator,
}

fn binds_or_discards(
    sema: &Sema<'_>,
    pat: &ast::Pat,
    policy: PatternPolicy,
) -> Result<bool, Reason> {
    use ast::Pat;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other pattern shapes have no irrefutability proof"
    )]
    match pat {
        Pat::WildcardPat(_) | Pat::RestPat(_) => Ok(true),
        Pat::IdentPat(ident) => Ok(binding(sema, ident)
            && match ident.pat() {
                Some(inner) => binds_or_discards(sema, &inner, policy)?,
                None => true,
            }),
        Pat::ParenPat(paren) => {
            binds_or_discards(sema, &paren.pat().ok_or(Reason::NoNode)?, policy)
        },
        Pat::TuplePat(tuple) => bind_fields(sema, tuple.fields(), policy),
        Pat::RefPat(reference) => {
            binds_or_discards(sema, &reference.pat().ok_or(Reason::NoNode)?, policy)
        },
        Pat::TupleStructPat(tuple) => {
            let definition = constructor(sema, tuple.path())?;
            if (policy == PatternPolicy::Iterator
                && matches!(definition, ModuleDef::EnumVariant(_)))
                || !irrefutable_constructor(
                    sema,
                    tuple.syntax(),
                    definition,
                    ConstructorSyntax::Tuple,
                )?
            {
                return Ok(false);
            }
            bind_fields(sema, tuple.fields(), policy)
        },
        Pat::RecordPat(record) => {
            let definition = constructor(sema, record.path())?;
            if (policy == PatternPolicy::Iterator
                && matches!(definition, ModuleDef::EnumVariant(_)))
                || !irrefutable_constructor(
                    sema,
                    record.syntax(),
                    definition,
                    ConstructorSyntax::Braced,
                )?
            {
                return Ok(false);
            }
            for field in record
                .record_pat_field_list()
                .ok_or(Reason::NoNode)?
                .fields()
            {
                if field.attrs().next().is_some()
                    || !binds_or_discards(sema, &field.pat().ok_or(Reason::NoNode)?, policy)?
                {
                    return Ok(false);
                }
            }
            Ok(true)
        },
        Pat::SlicePat(slice) if policy == PatternPolicy::Iterator => {
            let ty = sema.type_of_pat(pat).ok_or(Reason::UnknownType)?.original;
            let ty = ty.strip_references();
            if ty.is_slice() {
                let mut fields = slice.pats();
                return Ok(
                    matches!(fields.next(), Some(Pat::RestPat(_))) && fields.next().is_none()
                );
            }
            let Some((_, length)) = ty.as_array(sema.db) else {
                return Ok(false);
            };
            let minimum = slice
                .pats()
                .filter(|pat| !matches!(pat, Pat::RestPat(_)))
                .count();
            let has_rest = slice.pats().any(|pat| matches!(pat, Pat::RestPat(_)));
            Ok((length == minimum || (has_rest && length > minimum))
                && bind_fields(sema, slice.pats(), policy)?)
        },
        Pat::OrPat(or) if policy == PatternPolicy::Iterator => bind_fields(sema, or.pats(), policy),
        _ => Ok(false),
    }
}

fn bind_fields(
    sema: &Sema<'_>,
    fields: impl Iterator<Item = ast::Pat>,
    policy: PatternPolicy,
) -> Result<bool, Reason> {
    for field in fields {
        if !binds_or_discards(sema, &field, policy)? {
            return Ok(false);
        }
    }
    Ok(true)
}

pub fn single_binding(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let pat = crate::answer::node::<ast::Pat>(source, span).ok_or(Reason::NoNode)?;
    binds_or_discards(sema, &pat, PatternPolicy::Binding).map(Answer::Holds)
}

pub fn written_identifier_binding(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let pattern = crate::answer::node::<ast::IdentPat>(source, span).ok_or(Reason::NoNode)?;
    if sema.resolve_bind_pat_to_const(&pattern).is_some() {
        return Ok(Answer::Holds(false));
    }
    if sema.to_def(&pattern).is_some() {
        return single_binding(sema, source, span);
    }
    if pattern
        .syntax()
        .parent()
        .is_some_and(|node| ast::MatchArm::can_cast(node.kind()))
    {
        return array_field_binding(sema, &pattern).map(Answer::Holds);
    }
    nested_written_binding(&pattern).map(Answer::Holds)
}

// Anonymous array lengths may have no local definition in the semantic model.
// Limit this fallback to struct fields and reject any competing value in scope.
fn array_field_binding(sema: &Sema<'_>, pattern: &ast::IdentPat) -> Result<bool, Reason> {
    use ra_ap_syntax::ast::HasGenericParams as _;
    let mut parents = pattern.syntax().ancestors();
    if pattern.pat().is_some() || !parents.any(|node| ast::ArrayType::can_cast(node.kind())) {
        return Ok(false);
    }
    let Some(owner) = parents.find_map(ast::Struct::cast) else {
        return Ok(false);
    };
    if owner.generic_param_list().is_some() {
        return Err(Reason::Unresolved);
    }
    let ident = pattern.name().ok_or(Reason::NoNode)?;
    let text = ident.text();
    let name = text.trim_start_matches("r#");
    let scope = sema.scope(owner.syntax()).ok_or(Reason::Unresolved)?;
    let mut occupied = false;
    scope.process_all_names(&mut |candidate, _| {
        occupied |= candidate.as_str() == name;
    });
    if occupied {
        return Ok(false);
    }
    for scope in pattern.syntax().ancestors().filter(|node| {
        ast::StmtList::can_cast(node.kind())
            || ast::ItemList::can_cast(node.kind())
            || ast::SourceFile::can_cast(node.kind())
    }) {
        if scope
            .children()
            .any(|item| may_introduce_pattern_value(item, name))
        {
            return Err(Reason::Unresolved);
        }
    }
    Ok(true)
}

fn nested_written_binding(pattern: &ast::IdentPat) -> Result<bool, Reason> {
    let is_direct_let = pattern
        .syntax()
        .parent()
        .is_some_and(|parent| ast::LetStmt::can_cast(parent.kind()));
    let in_parameter_type = pattern.syntax().ancestors().any(|ancestor| {
        ast::ArrayType::can_cast(ancestor.kind())
            && ancestor
                .ancestors()
                .any(|owner| ast::Param::can_cast(owner.kind()))
    });
    if !is_direct_let || !in_parameter_type || pattern.pat().is_some() {
        return Ok(false);
    }

    let name = pattern.name().ok_or(Reason::NoNode)?;
    let text = name.text();
    let name = text.trim_start_matches("r#");
    // This fallback is restricted to names outside the value prelude, and to
    // scopes whose written items can be inspected in the current source file.
    if !name
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
        || pattern
            .syntax()
            .ancestors()
            .any(|ancestor| ast::Module::can_cast(ancestor.kind()))
    {
        return Err(Reason::Unresolved);
    }
    for scope in pattern.syntax().ancestors().filter(|ancestor| {
        ast::StmtList::can_cast(ancestor.kind()) || ast::SourceFile::can_cast(ancestor.kind())
    }) {
        if scope
            .children()
            .any(|item| may_introduce_pattern_value(item, name))
        {
            return Err(Reason::Unresolved);
        }
    }
    Ok(true)
}

fn may_introduce_pattern_value(item: SyntaxNode, name: &str) -> bool {
    use ra_ap_syntax::SyntaxKind as Kind;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only value declarations and item-producing macros can change this pattern"
    )]
    match item.kind() {
        Kind::CONST | Kind::STATIC | Kind::STRUCT => ast::AnyHasName::cast(item)
            .and_then(|item| item.name())
            .is_some_and(|declared| declared.text().trim_start_matches("r#") == name),
        Kind::USE => ast::Use::cast(item)
            .and_then(|item| item.use_tree())
            .is_none_or(|tree| import_may_introduce(&tree, name)),
        Kind::MACRO_CALL => true,
        Kind::EXPR_STMT => ast::ExprStmt::cast(item)
            .and_then(|stmt| stmt.expr())
            .is_some_and(|expr| matches!(expr, ast::Expr::MacroExpr(_))),
        _ => false,
    }
}

fn import_may_introduce(tree: &ast::UseTree, name: &str) -> bool {
    if tree.star_token().is_some() {
        return true;
    }
    if let Some(list) = tree.use_tree_list() {
        return list
            .use_trees()
            .any(|tree| import_may_introduce(&tree, name));
    }
    if let Some(rename) = tree.rename() {
        return rename
            .name()
            .is_some_and(|alias| alias.text().trim_start_matches("r#") == name);
    }
    tree.path()
        .and_then(|path| path.segment()?.name_ref())
        .is_none_or(|segment| segment.text().trim_start_matches("r#") == name)
}

pub fn iterator_binding(sema: &Sema<'_>, pat: &ast::Pat) -> Result<bool, Reason> {
    binds_or_discards(sema, pat, PatternPolicy::Iterator)
}

pub fn standard_variant(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
    expected: whippy_evidence::StandardVariant,
) -> Result<Answer, Reason> {
    let definition = if let Some(pattern) = crate::answer::node::<ast::Pat>(source, span) {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "other written forms do not identify a standard variant"
        )]
        match pattern {
            ast::Pat::TupleStructPat(pattern) => constructor(sema, pattern.path())?,
            ast::Pat::PathPat(pattern) => constructor(sema, pattern.path())?,
            ast::Pat::IdentPat(pattern) => {
                let Some(definition) = sema.resolve_bind_pat_to_const(&pattern) else {
                    return Ok(Answer::Holds(false));
                };
                definition
            },
            _ => return Ok(Answer::Holds(false)),
        }
    } else if let Some(path) = crate::answer::node::<ast::PathExpr>(source, span) {
        constructor(sema, path.path())?
    } else {
        return Err(Reason::NoNode);
    };
    is_standard_variant(sema, definition, expected)
}

pub fn redundant_matches_pattern(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
    expected: MatchesPattern,
) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    if item.name(sema.db).as_str() != "matches"
        || !item.module(sema.db).krate(sema.db).is_builtin(sema.db)
    {
        return Ok(Answer::Holds(false));
    }
    let expansion = sema.expand_macro_call(&call).ok_or(Reason::Unresolved)?;
    let matching = if let Some(statements) = ast::MacroStmts::cast(expansion.value.clone()) {
        let Some(ast::Expr::MatchExpr(matching)) = statements.expr() else {
            return Err(Reason::NoNode);
        };
        matching
    } else {
        ast::MatchExpr::cast(expansion.value).ok_or(Reason::NoNode)?
    };
    let arm = matching
        .match_arm_list()
        .and_then(|list| list.arms().next())
        .ok_or(Reason::NoNode)?;
    let pattern = arm.pat().and_then(unparenthesized).ok_or(Reason::NoNode)?;
    let MatchesPattern::Variant(expected) = expected else {
        let is_bool = matches!(pattern, ast::Pat::LiteralPat(literal)
            if literal.literal().is_some_and(|literal| matches!(literal.kind(), ast::LiteralKind::Bool(_))));
        return Ok(Answer::Holds(is_bool));
    };
    if arm.guard().is_some_and(|guard| {
        guard
            .syntax()
            .descendants()
            .any(|node| ast::LetExpr::can_cast(node.kind()))
    }) {
        return Ok(Answer::Holds(false));
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other patterns are outside the supported shapes"
    )]
    let definition = match pattern {
        ast::Pat::IdentPat(pattern) => sema.resolve_bind_pat_to_const(&pattern),
        ast::Pat::TupleStructPat(pattern)
            if pattern
                .fields()
                .next()
                .and_then(unparenthesized)
                .is_some_and(|field| matches!(field, ast::Pat::WildcardPat(_)))
                && pattern.fields().count() == 1 =>
        {
            let path = pattern.path().ok_or(Reason::NoNode)?;
            if path.as_single_name_ref().is_none() {
                return Ok(Answer::Holds(false));
            }
            Some(constructor(sema, Some(path))?)
        },
        _ => None,
    };
    let Some(definition) = definition else {
        return Ok(Answer::Holds(false));
    };
    is_standard_variant(sema, definition, expected)
}

fn unparenthesized(mut pattern: ast::Pat) -> Option<ast::Pat> {
    while let ast::Pat::ParenPat(parentheses) = pattern {
        pattern = parentheses.pat()?;
    }
    Some(pattern)
}

fn is_standard_variant(
    sema: &Sema<'_>,
    definition: ModuleDef,
    expected: whippy_evidence::StandardVariant,
) -> Result<Answer, Reason> {
    use whippy_evidence::StandardVariant;
    let ModuleDef::EnumVariant(variant) = definition else {
        return Ok(Answer::Holds(false));
    };
    let enumeration = variant.parent_enum(sema.db);
    let owner = enumeration.module(sema.db).krate(sema.db);
    if !owner.is_builtin(sema.db) {
        return Ok(Answer::Holds(false));
    }
    let path = ModuleDef::Adt(enumeration.into())
        .canonical_path(sema.db, owner.edition(sema.db))
        .ok_or(Reason::Unresolved)?;
    let (enum_path, name) = match expected {
        StandardVariant::OptionSome => ("option::Option", "Some"),
        StandardVariant::OptionNone => ("option::Option", "None"),
        StandardVariant::ResultOk => ("result::Result", "Ok"),
        StandardVariant::ResultErr => ("result::Result", "Err"),
        StandardVariant::PollReady => ("task::poll::Poll", "Ready"),
        StandardVariant::PollPending => ("task::poll::Poll", "Pending"),
        StandardVariant::IpV4 => ("net::ip_addr::IpAddr", "V4"),
        StandardVariant::IpV6 => ("net::ip_addr::IpAddr", "V6"),
    };
    Ok(Answer::Holds(
        path == enum_path && variant.name(sema.db).as_str() == name,
    ))
}

pub fn exhaustive_type(
    sema: &Sema<'_>,
    source: &ast::SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let expression = crate::answer::node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let exhaustive = match ty.as_adt() {
        Some(Adt::Enum(item)) => !item.attrs(sema.db).is_non_exhaustive(),
        Some(Adt::Struct(item)) => !item.attrs(sema.db).is_non_exhaustive(),
        Some(Adt::Union(item)) => !item.attrs(sema.db).is_non_exhaustive(),
        None => true,
    };
    Ok(Answer::Holds(exhaustive))
}
