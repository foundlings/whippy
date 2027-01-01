use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::mut_mut",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub candidate: Candidate,
    pub edit: Option<Edit>,
}

pub struct Edit {
    pub range: ra_ap_syntax::TextRange,
    pub replacement: String,
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Site> {
    if node
        .ancestors()
        .any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()))
    {
        return None;
    }
    if let Some(reference) = ast::RefExpr::cast(node.clone()) {
        return expression_chain(node, reference);
    }
    if let Some(reference) = ast::RefType::cast(node.clone()) {
        return type_chain(node, reference);
    }
    None
}

fn mutable_borrow(reference: &ast::RefExpr) -> bool {
    reference.mut_token().is_some() && reference.raw_token().is_none()
}

fn expression_chain(node: &SyntaxNode, outer: ast::RefExpr) -> Option<Site> {
    if !mutable_borrow(&outer) {
        return None;
    }
    if node
        .parent()
        .and_then(ast::RefExpr::cast)
        .is_some_and(|parent| {
            mutable_borrow(&parent)
                && parent
                    .expr()
                    .is_some_and(|expression| expression.syntax() == node)
        })
    {
        return None;
    }
    let inner = outer.expr()?;
    let ast::Expr::RefExpr(inner_reference) = inner else {
        return None;
    };
    if !mutable_borrow(&inner_reference) {
        return None;
    }

    let mut deepest = inner_reference.expr()?;
    while let ast::Expr::RefExpr(reference) = &deepest {
        if !mutable_borrow(reference) {
            break;
        }
        deepest = reference.expr()?;
    }
    let edit_range = TextRange::new(
        inner_reference.syntax().text_range().start(),
        deepest.syntax().text_range().start(),
    );
    make_site(node, "multiple successive mutable borrows", edit_range)
}

fn type_chain(node: &SyntaxNode, outer: ast::RefType) -> Option<Site> {
    outer.mut_token()?;
    if node
        .parent()
        .and_then(ast::RefType::cast)
        .is_some_and(|parent| {
            parent.mut_token().is_some() && parent.ty().is_some_and(|ty| ty.syntax() == node)
        })
    {
        return None;
    }
    let inner = outer.ty()?;
    let ast::Type::RefType(inner_reference) = inner else {
        return None;
    };
    inner_reference.mut_token()?;

    let mut deepest = inner_reference.ty()?;
    while let ast::Type::RefType(reference) = &deepest {
        if reference.mut_token().is_none() {
            break;
        }
        deepest = reference.ty()?;
    }
    let edit_range = TextRange::new(
        inner_reference.syntax().text_range().start(),
        deepest.syntax().text_range().start(),
    );
    make_site(node, "multiple successive mutable references", edit_range)
}

fn make_site(node: &SyntaxNode, message: &'static str, edit_range: TextRange) -> Option<Site> {
    let removed = node.text().to_string();
    let node_start = node.text_range().start();
    let start = usize::from(edit_range.start() - node_start);
    let end = usize::from(edit_range.end() - node_start);
    let edit = removed
        .get(start..end)
        .filter(|text| !text.contains("//") && !text.contains("/*"))
        .map(|_| Edit {
            range: edit_range,
            replacement: String::new(),
        });
    Some(Site {
        candidate: Candidate {
            lint: &LINT,
            range: TextRange::new(node_start, edit_range.end()),
            message,
        },
        edit,
    })
}

#[cfg(test)]
#[path = "tests/mut_mut.rs"]
mod tests;
