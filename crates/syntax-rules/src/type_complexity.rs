use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::type_complexity",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Annotation {
    range: TextRange,
    score: u64,
}

impl Annotation {
    #[must_use]
    pub fn lower(ty: &ast::Type) -> Option<Self> {
        let owner = ty.syntax().parent()?;
        if !written_owner(&owner) {
            return None;
        }
        let mut unwrapped = ty.clone();
        while let ast::Type::ParenType(parentheses) = unwrapped {
            unwrapped = parentheses.ty()?;
        }
        Some(Self {
            range: unwrapped.syntax().text_range(),
            score: complexity(
                &unwrapped,
                1,
                ast::Param::can_cast(owner.kind()) || ast::SelfParam::can_cast(owner.kind()),
            ),
        })
    }

    #[must_use]
    pub fn check(&self, threshold: u64) -> Option<Candidate> {
        (self.score > threshold).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "very complex type used. Consider factoring parts into `type` definitions",
        })
    }
}

fn written_owner(owner: &SyntaxNode) -> bool {
    if ast::Param::can_cast(owner.kind()) || ast::SelfParam::can_cast(owner.kind()) {
        return owner
            .parent()
            .and_then(|list| list.parent())
            .is_some_and(|function| signature_owner(&function));
    }
    if ast::RetType::can_cast(owner.kind()) {
        return owner
            .parent()
            .is_some_and(|function| signature_owner(&function));
    }
    if ast::Const::can_cast(owner.kind()) {
        return !is_trait_impl_item(owner);
    }
    if ast::TypeAlias::can_cast(owner.kind()) {
        return owner
            .parent()
            .and_then(|list| list.parent())
            .is_some_and(|item| ast::Trait::can_cast(item.kind()));
    }
    ast::LetStmt::can_cast(owner.kind())
        || ast::Static::can_cast(owner.kind())
        || ast::RecordField::can_cast(owner.kind())
        || ast::TupleField::can_cast(owner.kind())
}

fn signature_owner(owner: &SyntaxNode) -> bool {
    ast::ClosureExpr::can_cast(owner.kind())
        || (ast::Fn::can_cast(owner.kind())
            && !is_trait_impl_item(owner)
            && !owner
                .parent()
                .is_some_and(|list| ast::ExternItemList::can_cast(list.kind())))
}

fn is_trait_impl_item(owner: &SyntaxNode) -> bool {
    owner
        .parent()
        .and_then(|list| list.parent())
        .and_then(ast::Impl::cast)
        .is_some_and(|item| item.trait_().is_some())
}

fn complexity(ty: &ast::Type, depth: u64, argument: bool) -> u64 {
    let (weight, deeper) = match ty {
        ast::Type::RefType(_) | ast::Type::PtrType(_) | ast::Type::InferType(_) => (1, false),
        ast::Type::PathType(_)
        | ast::Type::TupleType(_)
        | ast::Type::SliceType(_)
        | ast::Type::ArrayType(_) => (depth.saturating_mul(10), true),
        ast::Type::FnPtrType(function)
            if function.abi().is_none_or(|abi| {
                abi.string_token()
                    .is_some_and(|token| token.text() == "\"Rust\"")
            }) =>
        {
            (depth.saturating_mul(50), true)
        },
        ast::Type::DynTraitType(object) => {
            let Some(bounds) = object.type_bound_list() else {
                return 0;
            };
            let higher_ranked = bounds.bounds().any(|bound| {
                bound.for_binder().is_some() || matches!(bound.ty(), Some(ast::Type::ForType(_)))
            });
            let weight = if higher_ranked { 50 } else { 20 };
            return depth.saturating_mul(weight).saturating_add(bound_arguments(
                &bounds,
                depth.saturating_add(u64::from(higher_ranked)),
            ));
        },
        // Argument-position impl Trait is represented by an implicit generic parameter.
        ast::Type::ImplTraitType(_) if argument => return depth.saturating_mul(10),
        ast::Type::ImplTraitType(opaque) => {
            return opaque
                .type_bound_list()
                .map_or(0, |bounds| bound_arguments(&bounds, depth));
        },
        ast::Type::FnPtrType(_)
        | ast::Type::ForType(_)
        | ast::Type::MacroType(_)
        | ast::Type::NeverType(_)
        | ast::Type::ParenType(_)
        | ast::Type::PatternType(_) => (0, false),
    };
    weight.saturating_add(nested(
        ty.syntax(),
        depth.saturating_add(u64::from(deeper)),
        argument,
    ))
}

fn bound_arguments(bounds: &ast::TypeBoundList, depth: u64) -> u64 {
    bounds
        .bounds()
        .filter_map(|bound| {
            let ty = bound.ty()?;
            if let ast::Type::ForType(binder) = ty {
                binder.ty()
            } else {
                Some(ty)
            }
        })
        .map(|bound| nested(bound.syntax(), depth, false))
        .fold(0u64, u64::saturating_add)
}

fn nested(node: &SyntaxNode, depth: u64, argument: bool) -> u64 {
    node.children()
        .map(|child| {
            if let Some(ty) = ast::Type::cast(child.clone()) {
                complexity(&ty, depth, argument)
            } else if ast::ConstArg::can_cast(child.kind())
                || ast::MacroCall::can_cast(child.kind())
            {
                0
            } else {
                nested(&child, depth, argument)
            }
        })
        .fold(0u64, u64::saturating_add)
}

#[cfg(test)]
#[path = "tests/type_complexity.rs"]
mod tests;
