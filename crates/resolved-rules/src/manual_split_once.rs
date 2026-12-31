use crate::string_sites::{fact, range, Site};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList, HasName},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_split_once",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    let Some(terminal) = ast::MethodCallExpr::cast(node.clone()) else {
        return lower_indirect(node);
    };
    let terminal_name_token = terminal.name_ref()?;
    let terminal_name = terminal_name_token.text();
    let split = if terminal_name == "nth"
        && terminal.arg_list()?.args().next()?.syntax().text() == "1"
        && terminal.arg_list()?.args().count() == 1
    {
        ast::MethodCallExpr::cast(terminal.receiver()?.syntax().clone())?
    } else if terminal_name == "next" && terminal.arg_list()?.args().next().is_none() {
        let Some(skip) = ast::MethodCallExpr::cast(terminal.receiver()?.syntax().clone()) else {
            return lower_indirect(node);
        };
        if skip.name_ref()?.text() != "skip"
            || skip.arg_list()?.args().next()?.syntax().text() != "1"
            || skip.arg_list()?.args().count() != 1
        {
            return lower_indirect(node);
        }
        let Some(split) = ast::MethodCallExpr::cast(skip.receiver()?.syntax().clone()) else {
            return lower_indirect(node);
        };
        split
    } else {
        return lower_indirect(node);
    };
    if !matches!(split.name_ref()?.text(), "splitn" | "rsplitn") {
        return None;
    }
    let mut split_args = split.arg_list()?.args();
    if split_args.next()?.syntax().text() != "2" {
        return None;
    }
    split_args.next()?;
    if split_args.next().is_some() || !crate::written_msrv::supports_at(node, (1, 52)) {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(&split),
        "manual split_once implementation",
        [fact(&split, StringFact::StrMethod)],
    ))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Extraction {
    Unwrap,
    QuestionMark,
}

struct IndirectUse {
    binding: String,
    iterator: String,
    extraction: Extraction,
}

fn lower_indirect(node: &SyntaxNode) -> Option<Site> {
    let next = ast::MethodCallExpr::cast(node.clone())?;
    if next.name_ref()?.text() != "next" || next.arg_list()?.args().next().is_some() {
        return None;
    }
    let local = next.syntax().ancestors().find_map(ast::LetStmt::cast)?;
    let list = local.syntax().ancestors().find_map(ast::StmtList::cast)?;
    let ast::Stmt::LetStmt(second_statement) = ast::Stmt::cast(local.syntax().clone())? else {
        return None;
    };
    let second = indirect_use(&second_statement)?;
    let first_node = local.syntax().prev_sibling()?;
    let first_statement = ast::Stmt::cast(first_node.clone())?;
    let first = indirect_use(&first_statement)?;
    if first.iterator != second.iterator
        || first.binding == second.binding
        || first.extraction != second.extraction
    {
        return None;
    }
    let iterator_node = first_node.prev_sibling()?;
    let ast::Stmt::LetStmt(iterator_local) = ast::Stmt::cast(iterator_node)? else {
        return None;
    };
    let iterator_pattern = iterator_local.pat()?;
    let iterator_binding = ast::IdentPat::cast(iterator_pattern.syntax().clone())?;
    if iterator_binding.mut_token().is_none()
        || iterator_binding.name()?.text() != first.iterator.as_str()
    {
        return None;
    }
    let split = ast::MethodCallExpr::cast(iterator_local.initializer()?.syntax().clone())?;
    if !matches!(split.name_ref()?.text(), "splitn" | "rsplitn") {
        return None;
    }
    let mut arguments = split.arg_list()?.args();
    if arguments.next()?.syntax().text() != "2" || arguments.next().is_none() {
        return None;
    }
    if arguments.next().is_some() {
        return None;
    }
    if !crate::written_msrv::supports_at(node, (1, 52)) {
        return None;
    }
    if iterator_used_after(local.syntax(), &first.iterator, &list) {
        return None;
    }
    let reverse = split.name_ref()?.text() == "rsplitn";
    let message = if reverse {
        "manual rsplit_once implementation"
    } else {
        "manual split_once implementation"
    };
    Some(Site::new(
        &LINT,
        range(iterator_local),
        message,
        [fact(&split, StringFact::StrMethod)],
    ))
}

fn indirect_use(statement: &ast::Stmt) -> Option<IndirectUse> {
    let ast::Stmt::LetStmt(local) = statement else {
        return None;
    };
    let pattern = local.pat()?;
    let binding = ast::IdentPat::cast(pattern.syntax().clone())?;
    if binding.mut_token().is_some() || binding.at_token().is_some() {
        return None;
    }
    let initializer = local.initializer()?;
    let (expression, extraction) = match initializer {
        ast::Expr::TryExpr(try_expression) => (try_expression.expr()?, Extraction::QuestionMark),
        ast::Expr::MethodCallExpr(unwrap)
            if unwrap.name_ref()?.text() == "unwrap"
                && unwrap.arg_list()?.args().next().is_none() =>
        {
            (unwrap.receiver()?, Extraction::Unwrap)
        }
        _ => return None,
    };
    let next = crate::string_sites::method(expression, &["next"], 0)?;
    let receiver = next.receiver()?;
    let ast::Expr::PathExpr(path) = receiver else {
        return None;
    };
    Some(IndirectUse {
        binding: binding.name()?.text().to_string(),
        iterator: path.syntax().text().to_string(),
        extraction,
    })
}

fn iterator_used_after(statement: &SyntaxNode, name: &str, list: &ast::StmtList) -> bool {
    let mut sibling = statement.next_sibling();
    while let Some(node) = sibling {
        sibling = node.next_sibling();
        if let Some(local) = ast::LetStmt::cast(node.clone())
            && let Some(ast::Pat::IdentPat(binding)) = local.pat()
            && binding.name().is_some_and(|binding_name| binding_name.text() == name)
        {
            return local
                .initializer()
                .is_some_and(|initializer| refers_to_name(initializer.syntax(), name));
        }
        if refers_to_name(&node, name) {
            return true;
        }
    }
    list.tail_expr()
        .is_some_and(|tail| refers_to_name(tail.syntax(), name))
}

fn refers_to_name(node: &SyntaxNode, name: &str) -> bool {
    node.descendants()
        .filter_map(ast::PathExpr::cast)
        .any(|path| path.syntax().text() == name)
}

#[cfg(test)]
#[path = "tests/manual_split_once.rs"]
mod tests;
