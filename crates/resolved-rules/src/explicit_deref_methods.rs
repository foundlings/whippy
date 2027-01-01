use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};
use whippy_candidate::Candidate;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::explicit_deref_methods",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    operand: String,
    mutable: bool,
}

fn method(node: &SyntaxNode) -> Option<bool> {
    let name = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        call.name_ref()?
    } else {
        let ast::Expr::PathExpr(f) = ast::CallExpr::cast(node.clone())?.expr()? else {
            return None;
        };
        f.path()?.segment()?.name_ref()?
    };
    match name.text() {
        "deref" => Some(false),
        "deref_mut" => Some(true),
        _ => None,
    }
}

pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let mutable = method(node)?;
    let parent = node.parent()?;
    let arg = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        if call.arg_list()?.args().next().is_some()
            || matches!(call.receiver()?, ast::Expr::MethodCallExpr(_))
        {
            return None;
        }
        if let Some(list) = ast::ArgList::cast(parent.clone())
            && method(&list.syntax().parent()?).is_some()
        {
            return None;
        }
        if let Some(expr) = ast::Expr::cast(parent) {
            match expr {
                ast::Expr::FieldExpr(_)
                | ast::Expr::TryExpr(_)
                | ast::Expr::AwaitExpr(_)
                | ast::Expr::PrefixExpr(_) => return None,
                ast::Expr::MethodCallExpr(c) if c.receiver()?.syntax() == node => return None,
                ast::Expr::IndexExpr(c) if c.base()?.syntax() == node => return None,
                ast::Expr::CallExpr(c) if c.expr()?.syntax() == node => return None,
                _ => (),
            }
        }
        call.receiver()?
    } else {
        let mut args = ast::CallExpr::cast(node.clone())?.arg_list()?.args();
        let first = args.next()?;
        if args.next().is_some() {
            return None;
        }
        if let ast::Expr::MethodCallExpr(inner) = &first
            && method(inner.syntax()).is_some()
        {
            inner.receiver()?
        } else {
            first
        }
    };
    let operand = arg.syntax().text().to_string();
    Some(Site {
        range: node.text_range(),
        operand,
        mutable,
    })
}
impl Site {
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::DerefMethod)
    }
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        let Answer::DerefMethod(Some(adjustment)) =
            facts.answer(self.question().span, Want::DerefMethod)?
        else {
            return None;
        };
        let message = if self.mutable {
            "explicit `deref_mut` method call"
        } else {
            "explicit `deref` method call"
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message,
            },
            crate::SourceEdit {
                range: self.range,
                replacement: replacement(&self.operand, self.mutable, adjustment),
            },
        ))
    }
}
/// Accept a complete argument consisting of an identifier and a zero-argument
/// method. Resolution and source mapping are verified by the worker.
pub fn macro_sites(node: &ra_ap_syntax::SyntaxNode, sites: &mut Vec<Site>) {
    use ra_ap_syntax::{AstNode, SyntaxKind, TextRange, ast};
    let Some(tree) = ast::MacroCall::cast(node.clone()).and_then(|m| m.token_tree()) else {
        return;
    };
    if !tree.syntax().text().contains_char('.') {
        return;
    }
    let mut arg = Vec::new();
    for part in tree
        .syntax()
        .children_with_tokens()
        .skip(1)
        .filter(|p| !p.kind().is_trivia())
    {
        if !matches!(
            part.kind(),
            SyntaxKind::COMMA | SyntaxKind::R_PAREN | SyntaxKind::R_BRACK | SyntaxKind::R_CURLY
        ) {
            if arg.len() < 5 {
                arg.push(part);
            }
            continue;
        }
        if let [receiver, dot, name, args] = arg.as_slice()
            && receiver.kind() == SyntaxKind::IDENT
            && dot.kind() == SyntaxKind::DOT
            && let Some(name) = name.as_token()
            && matches!(name.text(), "deref" | "deref_mut")
            && args.as_node().is_some_and(|n| n.text() == "()")
        {
            let range = TextRange::new(receiver.text_range().start(), args.text_range().end());
            sites.push(Site {
                range,
                operand: receiver.to_string(),
                mutable: name.text() == "deref_mut",
            });
        }
        arg.clear();
    }
}
fn replacement(
    operand: &str,
    mutable: bool,
    adjustment: &whippy_evidence::DerefAdjustment,
) -> String {
    let refs = adjustment.references;
    let changes = adjustment.changes;
    let borrow = if changes < refs {
        if !mutable && adjustment.mutable {
            "&*"
        } else {
            ""
        }
    } else if mutable {
        "&mut "
    } else {
        "&"
    };
    let stars = changes + u32::from(changes >= refs && refs != 0);
    format!("{borrow}{}{operand}", "*".repeat(stars as usize))
}
