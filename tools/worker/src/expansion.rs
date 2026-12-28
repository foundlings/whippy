//! Expands declarative and built-in macros recursively, within fixed limits.
use ra_ap_hir::{MacroKind, ModuleDef, Semantics};
use ra_ap_hir_expand::files::InMacroFile;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::{
    Definition, Expansion, Location, Provenance, Site, Skipped, Span, Type, Unexpanded, Written,
};

/// The compiler's default recursion limit; token munchers recurse per token.
const DEPTH: u8 = 128;
/// Tokens produced by one outermost invocation.
const TOKENS: usize = 50_000;

struct Walk<'a, 'db> {
    sema: &'a Semantics<'db, RootDatabase>,
    file: ra_ap_vfs::FileId,
    invocation: Span,
    stack: Vec<String>,
    tokens: usize,
    out: Expansion,
    reach: &'a crate::reach::Reach,
    listed: &'a crate::listed::Listed,
    unwraps: bool,
    place: &'a dyn Fn(ra_ap_vfs::FileId, ra_ap_syntax::TextSize) -> Option<Location>,
}

fn span(range: ra_ap_syntax::TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

impl Walk<'_, '_> {
    /// The range in the queried file when the caller wrote the whole node.
    fn written(&self, node: &SyntaxNode, depth: u8) -> Option<Span> {
        if depth == 0 {
            return Some(span(node.text_range()));
        }
        let range = self.sema.original_range_opt(node)?;
        (range.file_id.file_id(self.sema.db) == self.file).then(|| span(range.range))
    }

    /// The file and offset at which a definition spells this invocation.
    fn definition_site(&self, call: &ast::MacroCall) -> Option<Location> {
        let ra_ap_hir::HirFileId::MacroFile(file) = self.sema.hir_file_for(call.syntax()) else {
            return None;
        };
        let offset = call.syntax().text_range().start();
        let (range, _) = InMacroFile::new(file, offset).original_file_range(self.sema.db);
        (self.place)(range.file_id.file_id(self.sema.db), range.range.start())
    }

    fn skip(&mut self, name: &str, reason: Skipped) {
        self.out.unexpanded.push(Unexpanded {
            name: name.to_owned(),
            reason,
        });
    }

    fn walk(
        &mut self,
        call: &ast::MacroCall,
        depth: u8,
        enclosing: Option<&str>,
        templates: crate::template::Selection,
    ) {
        let name = call
            .path()
            .map_or_else(String::new, |path| path.syntax().text().to_string());
        let Some(resolved_item) = self.sema.resolve_macro_call(call) else {
            self.skip(&name, Skipped::Unresolved);
            return;
        };
        let Some(item) = crate::macro_scope::visible(self.sema, call, resolved_item) else {
            self.skip(&name, Skipped::Unresolved);
            return;
        };
        let Some((definition, path)) = definition(self.sema, item, self.listed) else {
            self.skip(&name, Skipped::Unresolved);
            return;
        };
        let at = self.written(call.syntax(), depth);
        self.out.sites.push(Site {
            at: at.unwrap_or(self.invocation),
            written: if at.is_some() {
                Written::Caller
            } else {
                Written::Macro
            },
            provenance: self.provenance(depth, enclosing),
            definition,
            receiver: None,
            defined_at: at.is_none().then(|| self.definition_site(call)).flatten(),
        });
        if item.kind(self.sema.db) == MacroKind::ProcMacro {
            self.skip(&name, Skipped::ProcMacro);
            return;
        }
        if depth >= DEPTH {
            self.skip(&name, Skipped::TooDeep);
            return;
        }
        let arguments = call
            .token_tree()
            .map_or_else(String::new, |tree| tree.syntax().text().to_string());
        // Spaced apart, since expanded trees carry no whitespace.
        let arguments = if depth == 0 {
            arguments
        } else {
            call.token_tree()
                .map_or_else(String::new, |tree| spaced(tree.syntax()))
        };
        let item_name = item.name(self.sema.db);
        let resolved = item_name.as_str();
        let templates = if depth == 0 {
            templates
        } else {
            templates.nested(call)
        };
        let template = (templates.any() && self.reach.reaches_template(resolved, &arguments))
            .then(|| crate::macro_scope::local(self.sema, item, self.file))
            .flatten();
        if template.is_none() && !self.reach.matters(resolved, &arguments, self.unwraps) {
            if depth == 0 {
                self.out.pruned = true;
            }
            return;
        }
        // The expansion API would still use the later declaration.
        if item != resolved_item {
            self.skip(&name, Skipped::Failed);
            return;
        }
        let key = format!("{path} {arguments}");
        if self.stack.contains(&key) {
            self.skip(&name, Skipped::Cycle);
            return;
        }
        let Some(expanded) = self.sema.expand_macro_call(call) else {
            self.skip(&name, Skipped::Failed);
            return;
        };
        self.tokens = self.tokens.saturating_add(
            expanded
                .value
                .descendants_with_tokens()
                .filter(|element| element.as_token().is_some())
                .count(),
        );
        if self.tokens > TOKENS {
            self.skip(&name, Skipped::TooLarge);
            return;
        }
        self.stack.push(key);
        self.nodes(
            &expanded.value,
            depth.saturating_add(1),
            &path,
            template.as_ref(),
            templates,
        );
        self.stack.pop();
    }

    fn provenance(&self, depth: u8, enclosing: Option<&str>) -> Provenance {
        match enclosing {
            None => Provenance::Source,
            Some(definition) => Provenance::Expansion {
                invocation: self.invocation,
                definition: definition.to_owned(),
                depth,
            },
        }
    }

    fn nodes(
        &mut self,
        root: &SyntaxNode,
        depth: u8,
        enclosing: &str,
        template: Option<&ast::MacroRules>,
        templates: crate::template::Selection,
    ) {
        for node in root.descendants() {
            if node.kind() == SyntaxKind::MACRO_CALL {
                if let Some(call) = ast::MacroCall::cast(node) {
                    self.walk(&call, depth, Some(enclosing), templates);
                }
                continue;
            }
            if templates.fields
                && node.kind() == SyntaxKind::RECORD_EXPR_FIELD
                && let Some(template) = template
                && let Some(field) = ast::RecordExprField::cast(node.clone())
            {
                self.out.fields.extend(crate::template::field(
                    self.sema, self.file, template, &field,
                ));
            }
            if templates.casts
                && node.kind() == SyntaxKind::CAST_EXPR
                && let Some(template) = template
                && let Some(cast) = ast::CastExpr::cast(node.clone())
            {
                self.out.casts.extend(crate::template_cast::of(
                    self.sema, self.file, template, &cast,
                ));
            }
            self.method(&node, depth, enclosing);
        }
    }

    /// Only calls the caller wrote; Clippy stays silent about a definition's own.
    fn method(&mut self, node: &SyntaxNode, depth: u8, enclosing: &str) {
        let (definition, receiver) = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            (crate::definition::method(self.sema, &call), call.receiver())
        } else if let Some(call) = ast::CallExpr::cast(node.clone()) {
            (
                crate::definition::call(self.sema, &call),
                call.arg_list().and_then(|args| args.args().next()),
            )
        } else {
            return;
        };
        let (Some(definition), Some(at)) = (definition, self.written(node, depth)) else {
            return;
        };
        let receiver: Option<Type> = receiver
            .and_then(|expr| self.sema.type_of_expr(&expr))
            .map(|info| crate::types::convert(self.sema.db, &info.original, 4));
        self.out.sites.push(Site {
            at,
            written: Written::Caller,
            provenance: self.provenance(depth, Some(enclosing)),
            definition,
            receiver,
            defined_at: None,
        });
    }
}

pub(crate) fn definition(
    sema: &Semantics<'_, RootDatabase>,
    item: ra_ap_hir::Macro,
    listed: &crate::listed::Listed,
) -> Option<(Definition, String)> {
    let db = sema.db;
    let krate = item.module(db).krate(db);
    // A macro declared inside a function body has no path, only its name.
    let local = ModuleDef::Macro(item)
        .canonical_path(db, krate.edition(db))
        .unwrap_or_else(|| item.name(db).as_str().to_owned());
    let crate_name = krate.display_name(db)?.canonical_name().as_str().to_owned();
    let path = format!("{crate_name}::{local}");
    Some((
        Definition::Macro {
            origin: crate::definition::origin(db, krate),
            path: path.clone(),
            listed: listed
                .path_of(db, ModuleDef::Macro(item))
                .map(str::to_owned),
        },
        path,
    ))
}

/// Read from the source alone: neither this invocation nor anything it could
/// expand to concerns a rule, so it is not even resolved.
pub fn irrelevant(context: &Context<'_>, call: &ast::MacroCall) -> bool {
    let Some(name) = call
        .path()
        .and_then(|path| path.segment())
        .and_then(|segment| segment.name_ref())
    else {
        return false;
    };
    let arguments = call
        .token_tree()
        .map_or_else(String::new, |tree| tree.syntax().text().to_string());
    !context.reach.spells_target(name.text())
        && !context
            .reach
            .matters(name.text(), &arguments, context.unwraps)
        && !(context.templates.any() && context.reach.reaches_template(name.text(), &arguments))
}

/// The macro an invocation names, without expanding it.
pub fn named(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::MacroCall,
    listed: &crate::listed::Listed,
) -> Option<Definition> {
    let item = crate::macro_scope::visible(sema, call, sema.resolve_macro_call(call)?)?;
    definition(sema, item, listed).map(|(found, _)| found)
}

/// Token texts separated by spaces.
fn spaced(node: &SyntaxNode) -> String {
    node.descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .map(|token| token.text().to_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// What the walk of one invocation needs besides the syntax.
pub struct Context<'a> {
    pub file: ra_ap_vfs::FileId,
    pub reach: &'a crate::reach::Reach,
    pub unwraps: bool,
    pub templates: crate::template::Selection,
    pub listed: &'a crate::listed::Listed,
    pub exported: &'a std::cell::RefCell<crate::candidate::Exported>,
    pub place: &'a dyn Fn(ra_ap_vfs::FileId, ra_ap_syntax::TextSize) -> Option<Location>,
}

pub fn of(
    sema: &Semantics<'_, RootDatabase>,
    context: &Context<'_>,
    call: &ast::MacroCall,
) -> Expansion {
    let mut walk = Walk {
        sema,
        file: context.file,
        reach: context.reach,
        listed: context.listed,
        unwraps: context.unwraps,
        place: context.place,
        invocation: span(call.syntax().text_range()),
        stack: Vec::new(),
        tokens: 0,
        out: Expansion::default(),
    };
    walk.walk(call, 0, None, context.templates);
    walk.out
}
