use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};

pub struct RestrictedVisibility {
    pub(crate) range: TextRange,
    pub(crate) form: Form,
    pub(crate) scope: Scope,
}

pub(crate) enum Form {
    Shorthand,
    Explicit,
}

pub(crate) enum Scope {
    Current,
    Parent,
    Crate,
}

impl RestrictedVisibility {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let visibility = ast::Visibility::cast(node.clone())?;
        let inner = visibility.visibility_inner()?;
        let owner = ast::Item::cast(node.parent()?)?;
        let container = owner.syntax().parent()?;
        if ast::AssocItemList::can_cast(container.kind())
            || ast::ExternItemList::can_cast(container.kind())
        {
            return None;
        }
        let path = inner.path()?;
        if path.qualifier().is_some() {
            return None;
        }
        let scope = match path.segment()?.name_ref()?.text() {
            "self" => Scope::Current,
            "super" => Scope::Parent,
            "crate" => Scope::Crate,
            _ => return None,
        };
        let form = if inner.in_token().is_some() {
            Form::Explicit
        } else {
            Form::Shorthand
        };
        Some(Self {
            range: visibility.syntax().text_range(),
            form,
            scope,
        })
    }
}
