use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList, HasAttrs, HasName},
};
use whippy_evidence::StandardItem;
use crate::memory_init::Site;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::uninit_vec",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Deny,
};
#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let ast::Expr::MethodCallExpr(set_len) = ast::Expr::cast(node.clone())? else {
        return None;
    };
    let args = set_len.arg_list()?;
    let mut values = args.args();
    let length = values.next()?;
    if values.next().is_some()
        || set_len.name_ref()?.text() != "set_len"
        || crate::vector::zero(&length)
        || allowed_on_enclosing_block(set_len.syntax())
    {
        return None;
    }
    let receiver = set_len.receiver()?;
    let place = receiver.syntax().text().to_string();
    let previous = previous_statement(&set_len)?;
    let mut site = Site::new(
        &LINT,
        previous.syntax().text_range(),
        "setting vector length immediately after allocation",
    );
    site.standard(set_len.syntax().text_range(), StandardItem::VecSetLen);
    match previous {
        ast::Stmt::LetStmt(local) => {
            if local.ty().is_some_and(|written| uninit_value_valid_written_type(&written)) {
                return None;
            }
            let ast::Pat::IdentPat(pat) = local.pat()? else {
                return None;
            };
            if pat.name()?.text() != place {
                return None;
            }
            let ast::Expr::CallExpr(alloc) = local.initializer()? else {
                return None;
            };
            add_vec_constructor(&mut site, &alloc)?;
            site.valid_vec_elements(receiver.syntax().text_range());
        },
        ast::Stmt::ExprStmt(stmt) => {
            match stmt.expr()? {
                ast::Expr::MethodCallExpr(reserve)
                    if reserve.name_ref()?.text() == "reserve"
                        && reserve.arg_list()?.args().count() == 1
                        && reserve.receiver()?.syntax().text() == place.as_str() =>
                {
                    site.standard(reserve.syntax().text_range(), StandardItem::VecReserve);
                },
                ast::Expr::BinExpr(assignment)
                    if assignment.op_kind()? == (ast::BinaryOp::Assignment { op: None })
                        && assignment.lhs()?.syntax().text() == place.as_str() =>
                {
                    let ast::Expr::CallExpr(alloc) = assignment.rhs()? else {
                        return None;
                    };
                    add_vec_constructor(&mut site, &alloc)?;
                },
                _ => return None,
            }
            site.valid_vec_elements(receiver.syntax().text_range());
        },
        ast::Stmt::Item(_) => return None,
    }
    Some(site)
}

fn uninit_value_valid_written_type(written: &ast::Type) -> bool {
    let type_text = written.syntax().text().to_string();
    if type_text.contains("MaybeUninit") || type_text.trim().ends_with("<()>") {
        return true;
    }
    let Some(source) = written
        .syntax()
        .ancestors()
        .find_map(ast::SourceFile::cast)
    else {
        return false;
    };
    let matches_name = |item_name| {
        item_name.is_some_and(|item_name| type_text.contains(item_name.text()))
    };
    for node in source.syntax().descendants() {
        if let Some(item) = ast::Union::cast(node.clone())
            && matches_name(item.name())
        {
            let declaration = item.syntax().text().to_string();
            if declaration.contains("MaybeUninit") || declaration.contains("()") {
                return true;
            }
        }
        if let Some(item) = ast::Struct::cast(node.clone())
            && matches_name(item.name())
        {
            let declaration = item.syntax().text().to_string();
            if declaration.contains("MaybeUninit")
                && !declaration.contains("*const")
                && !declaration.contains("*mut")
            {
                return true;
            }
        }
        if let Some(item) = ast::Enum::cast(node)
            && matches_name(item.name())
        {
            let declaration = item.syntax().text().to_string();
            let variants = item
                .variant_list()
                .map(|list| list.variants().collect::<Vec<_>>())
                .unwrap_or_default();
            if variants.is_empty()
                || (variants.len() == 1
                    && (variants.first().is_some_and(|variant| {
                        let text = variant.syntax().text().to_string();
                        !text.contains('(') && !text.contains('{')
                    })
                        || declaration.contains("MaybeUninit")))
                || (type_text.contains(", core::convert::Infallible>>")
                    || type_text.contains(", Infallible>>"))
                    && declaration.contains("MaybeUninit"))
            {
                return true;
            }
        }
    }
    false
}

fn allowed_on_enclosing_block(node: &ra_ap_syntax::SyntaxNode) -> bool {
    node.ancestors()
        .filter_map(ast::BlockExpr::cast)
        .any(|block| {
            block.attrs().any(|attribute| {
                attribute
                    .syntax()
                    .text()
                    .to_string()
                    .contains("allow(clippy::uninit_vec)")
            })
        })
}

fn add_vec_constructor(site: &mut Site, call: &ast::CallExpr) -> Option<()> {
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    let name_token = path.path()?.segment()?.name_ref()?;
    let name = name_token.text();
    let item = match name {
        "with_capacity" => StandardItem::VecCapacity,
        "new" => StandardItem::VecNew,
        "default" => StandardItem::DefaultMethod,
        _ => return None,
    };
    site.standard(path.syntax().text_range(), item);
    Some(())
}

fn previous_statement(set_len: &ast::MethodCallExpr) -> Option<ast::Stmt> {
    let mut child = set_len.syntax().clone();
    let mut parent = child.parent()?;
    loop {
        if ast::StmtList::can_cast(parent.kind()) {
            if let Some(previous) = child
                .siblings(ra_ap_syntax::Direction::Prev)
                .skip(1)
                .find_map(ast::Stmt::cast)
            {
                return Some(previous);
            }
        }
        child = parent.clone();
        parent = parent.parent()?;
    }
}

#[cfg(test)]
#[path = "tests/uninit_vec.rs"]
mod tests;
