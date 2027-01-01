use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Definition, Facts, Origin, Owner, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::redundant_clone",
    groups: &["clippy::nursery"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    suffix: TextRange,
    method: String,
    binding_is_owned: bool,
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        let method = call.name_ref()?.text().to_string();
        if !matches!(method.as_str(), "clone" | "to_owned" | "to_string" | "to_path_buf" | "to_os_string")
            || call.arg_list().is_some_and(|args| args.args().next().is_some())
        { return None; }
        if node.ancestors().any(|ancestor| ast::MacroExpr::can_cast(ancestor.kind()) || ast::MacroRules::can_cast(ancestor.kind())) { return None; }
        let receiver = call.receiver()?;
        let receiver_range = receiver.syntax().text_range();
        let text = receiver.syntax().text().to_string();
        let binding_is_owned = text.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
        if binding_is_owned {
            let function = node.ancestors().find_map(ast::Fn::cast)?;
            let body = function.body()?;
            let binding = body.syntax().descendants().filter_map(ast::LetStmt::cast).find(|stmt| stmt.pat().is_some_and(|pat| pat.syntax().text().to_string() == text))?;
            let initializer = binding.initializer()?.syntax().text().to_string();
            if !["String::", "OsString::", "PathBuf::", ".join("].iter().any(|part| initializer.contains(part)) { return None; }
            if body.syntax().text().to_string().match_indices(text.as_str()).count() != 2 { return None; }
        }
        Some(Self { range: node.text_range(), receiver: receiver_range, suffix: TextRange::new(receiver_range.end(), node.text_range().end()), method, binding_is_owned })
    }

    pub fn asks(&self) -> [whippy_evidence::Ask; 2] {
        [crate::ask(self.receiver, Want::Type), crate::ask(self.range, Want::Definition)]
    }

    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let is_owned = match facts.answer(crate::span(self.receiver), Want::Type) {
            Some(Answer::Type(Type::Adt { origin: Origin::Builtin, path, .. })) => matches!(path.as_str(), "alloc::string::String" | "std::string::String" | "std::path::PathBuf" | "std::ffi::OsString" | "std::ffi::os_str::OsString"),
            _ => false,
        };
        let standard_method = matches!(facts.answer(crate::span(self.range), Want::Definition), Some(Answer::Definition(Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, .. }, name })) if name == self.method)
            || (self.method == "clone" && matches!(facts.answer(crate::span(self.range), Want::Definition), Some(Answer::Definition(Definition::Method { owner: Owner::Trait, name })) if name == "clone"));
        (is_owned && standard_method && (!self.binding_is_owned || self.suffix.start() < self.suffix.end())).then_some(Candidate { lint: &LINT, range: self.range, message: "redundant clone" })
    }

    pub fn edit(&self) -> crate::SourceEdit { crate::SourceEdit { range: self.suffix, replacement: String::new() } }
}
