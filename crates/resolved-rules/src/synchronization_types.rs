use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_evidence::{Facts, Origin, Span, Type};

pub fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

pub fn is_builtin_type_in(facts: &Facts, at: TextRange, paths: &[&str]) -> bool {
    facts
        .type_of(span(at))
        .is_some_and(|ty| is_builtin_in(ty, paths))
}

fn is_builtin_in(ty: &Type, paths: &[&str]) -> bool {
    match ty {
        Type::Adt {
            origin: Origin::Builtin,
            path,
            ..
        } => paths.contains(&path.as_str()),
        Type::Reference(inner) => is_builtin_in(inner, paths),
        Type::Adt {
            origin: whippy_evidence::Origin::Dependency | whippy_evidence::Origin::Local,
            ..
        }
        | Type::Integer(_)
        | Type::Float(_)
        | Type::Never
        | Type::EmptyEnum
        | Type::Other
        | Type::Unknown => false,
    }
}

pub fn is_builtin_value_in(ty: &Type, paths: &[&str]) -> bool {
    matches!(
        ty,
        Type::Adt {
            origin: Origin::Builtin,
            path,
            ..
        } if paths.contains(&path.as_str())
    )
}

pub const MUTEX_TYPES: &[&str] = &["sync::Mutex", "sync::poison::mutex::Mutex"];
pub const RWLOCK_TYPES: &[&str] = &["sync::RwLock", "sync::poison::rwlock::RwLock"];
pub const MUTEX_GUARD_TYPES: &[&str] = &["sync::MutexGuard", "sync::poison::mutex::MutexGuard"];
pub const RWLOCK_GUARD_TYPES: &[&str] = &[
    "sync::RwLockReadGuard",
    "sync::RwLockWriteGuard",
    "sync::poison::rwlock::RwLockReadGuard",
    "sync::poison::rwlock::RwLockWriteGuard",
];
pub const REFCELL_REF_TYPES: &[&str] = &["cell::Ref", "cell::RefMut"];
pub const ARC_NON_SEND_SYNC_TYPES: &[&str] = &[
    "cell::RefCell",
    "sync::MutexGuard",
    "sync::RwLockReadGuard",
    "sync::RwLockWriteGuard",
    "sync::poison::mutex::MutexGuard",
    "sync::poison::rwlock::RwLockReadGuard",
    "sync::poison::rwlock::RwLockWriteGuard",
];

pub fn type_of(facts: &Facts, at: TextRange) -> Option<&Type> {
    facts.type_of(span(at))
}

pub fn await_after(list: &ast::StmtList, after: ra_ap_syntax::TextSize) -> bool {
    list.syntax()
        .descendants()
        .filter_map(ast::AwaitExpr::cast)
        .any(|await_expr| {
            await_expr.syntax().text_range().start() > after
                && await_expr
                    .syntax()
                    .ancestors()
                    .take_while(|ancestor| ancestor != list.syntax())
                    .all(|ancestor| {
                        !ast::ClosureExpr::cast(ancestor.clone())
                            .is_some_and(|closure| closure.async_token().is_some())
                            && !ast::BlockExpr::cast(ancestor)
                                .is_some_and(|block| block.async_token().is_some())
                    })
        })
}
