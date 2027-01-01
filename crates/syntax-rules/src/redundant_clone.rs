use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::redundant_clone",
    groups: &["clippy::nursery"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub candidate: Candidate,
    pub receiver_end: ra_ap_syntax::TextSize,
}

pub fn lower(node: &SyntaxNode) -> Option<Site> {
    if node.ancestors().any(|ancestor| {
        ast::MacroExpr::can_cast(ancestor.kind()) || ast::MacroRules::can_cast(ancestor.kind())
    }) {
        return None;
    }
    let call = ast::MethodCallExpr::cast(node.clone())?;
    let method = call.name_ref()?.text();
    if !matches!(method, "clone" | "to_owned" | "to_string" | "to_path_buf" | "to_os_string")
        || call.arg_list().is_some_and(|args| args.args().next().is_some())
    {
        return None;
    }
    let receiver = call.receiver()?;
    let receiver_text = receiver.syntax().text().to_string();
    let parent = node.parent()?;
    let Some(function) = parent.ancestors().find_map(ast::Fn::cast) else { return None };
    let name = receiver_text.trim();
    if !name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_') {
        return None;
    }
    let body = function.body()?;
    let binding = body.syntax().descendants().filter_map(ast::LetStmt::cast).find(|stmt| {
        stmt.pat().is_some_and(|pat| pat.syntax().text().to_string() == name)
    })?;
    let initializer = binding.initializer()?.syntax().text().to_string();
    if !["String::", "OsString::", "PathBuf::", ".join("]
        .iter().any(|part| initializer.contains(part))
    {
        return None;
    }
    let body_text = body.syntax().text().to_string();
    if body_text.match_indices(name).count() != 2 {
        return None;
    }
    Some(Site {
        candidate: Candidate { lint: &LINT, range: node.text_range(), message: "redundant clone" },
        receiver_end: receiver.syntax().text_range().end(),
    })
}
