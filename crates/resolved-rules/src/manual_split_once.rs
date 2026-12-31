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
    let statements = list.statements().collect::<Vec<_>>();
    let current = statements.iter().position(|statement| {
        matches!(statement, ast::Stmt::LetStmt(candidate) if candidate.syntax() == local.syntax())
    })?;
    let second = indirect_use(&statements[current])?;
    if second.extraction != Extraction::Unwrap && second.extraction != Extraction::QuestionMark {
        return None;
    }
    let first_index = current.checked_sub(1)?;
    let first = indirect_use(&statements[first_index])?;
    if first.iterator != second.iterator
        || first.binding == second.binding
        || first.extraction != second.extraction
    {
        return None;
    }
    let iterator_index = first_index.checked_sub(1)?;
    let ast::Stmt::LetStmt(iterator_local) = &statements[iterator_index] else {
        return None;
    };
    let iterator_pattern = iterator_local.pat()?;
    let iterator_binding = ast::IdentPat::cast(iterator_pattern.syntax().clone())?;
    if iterator_binding.mut_token().is_none()
        || iterator_binding.name()?.text() != first.iterator.as_str()
    {
        return None;
    }
    let split = ast::MethodCallExpr::cast(iterator_local.init()?.syntax().clone())?;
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
    let iterator_uses = list
        .syntax()
        .descendants()
        .filter_map(ast::PathExpr::cast)
        .filter(|path| path.syntax().text() == first.iterator.as_str())
        .count();
    if iterator_uses != 2 {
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
    let initializer = local.init()?;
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

#[cfg(test)]
#[path = "tests/manual_split_once.rs"]
mod tests;
