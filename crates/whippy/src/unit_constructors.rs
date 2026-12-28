//! Direct unit-struct constructors cannot have the unit type.
//! Keep external declarations tied to a visit, since one file can have several parents.
use std::{
    cell::OnceCell,
    collections::{HashMap, HashSet},
};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasAttrs, HasGenericArgs, HasGenericParams, HasName, HasVisibility},
};

#[derive(Default)]
pub(crate) struct Exports(HashSet<String>);

impl Exports {
    pub(crate) fn observe(&mut self, node: &SyntaxNode) {
        if ast::Struct::can_cast(node.kind())
            && node
                .parent()
                .is_some_and(|p| ast::SourceFile::can_cast(p.kind()))
            && let Some(name) = unit_name(node)
        {
            self.0.insert(name);
        }
    }
}

fn unit_name(node: &SyntaxNode) -> Option<String> {
    let item = ast::Struct::cast(node.clone())?;
    (item.field_list().is_none()
        && item.semicolon_token().is_some()
        && item.generic_param_list().is_none()
        && item.attrs().next().is_none()
        && item.visibility()?.syntax().text() == "pub")
        .then(|| item.name().map(|name| name.text().to_string()))?
}

enum Module {
    Inline(HashSet<String>),
    External(TextRange),
    Uncertain,
}

fn modules(file: &SyntaxNode) -> HashMap<String, Module> {
    let mut modules = HashMap::new();
    for module in file.children().filter_map(ast::Module::cast) {
        let Some(name) = module.name() else { continue };
        let entry = if module.attrs().any(|attr| {
            !matches!(
                attr.simple_name().as_deref(),
                Some("path" | "allow" | "warn" | "deny" | "forbid" | "doc")
            )
        }) {
            Module::Uncertain
        } else if let Some(list) = module.item_list() {
            Module::Inline(
                list.syntax()
                    .children()
                    .filter_map(|node| unit_name(&node))
                    .collect(),
            )
        } else {
            Module::External(module.syntax().text_range())
        };
        modules
            .entry(name.text().to_string())
            .and_modify(|old| *old = Module::Uncertain)
            .or_insert(entry);
    }
    modules
}

#[derive(Default)]
pub(crate) struct Scope {
    modules: OnceCell<HashMap<String, Module>>,
    simple: HashMap<TextRange, bool>,
}

pub(crate) enum Value {
    Inline,
    Child {
        declaration: TextRange,
        name: String,
    },
    Uncertain,
}

impl Scope {
    pub(crate) fn value(&mut self, node: &SyntaxNode) -> Value {
        self.qualified(node).unwrap_or(Value::Uncertain)
    }

    fn qualified(&mut self, node: &SyntaxNode) -> Option<Value> {
        let ast::Expr::PathExpr(path) = ast::LetStmt::cast(node.clone())?.initializer()? else {
            return None;
        };
        let path = path.path()?;
        let qualifier = path.qualifier()?.as_single_name_ref()?;
        let segment = path.segment()?;
        if segment.generic_arg_list().is_some() {
            return None;
        }
        let name = segment.name_ref()?;
        let list = ast::StmtList::cast(node.parent()?)?;
        let block = ast::BlockExpr::cast(list.syntax().parent()?)?;
        let function = ast::Fn::cast(block.syntax().parent()?)?;
        let file = ast::SourceFile::cast(function.syntax().parent()?)?;
        // Imports and items have block-wide scope even when written below this site.
        let simple = self
            .simple
            .entry(list.syntax().text_range())
            .or_insert_with(|| {
                function.generic_param_list().is_none()
                    && function.attrs().all(|attr| {
                        matches!(
                            attr.simple_name().as_deref(),
                            Some("test" | "allow" | "warn" | "deny" | "forbid" | "doc")
                        )
                    })
                    && list
                        .statements()
                        .all(|stmt| matches!(stmt, ast::Stmt::LetStmt(_)))
            });
        if !*simple {
            return None;
        }
        match self
            .modules
            .get_or_init(|| modules(file.syntax()))
            .get(qualifier.text())?
        {
            Module::Inline(names) => names.contains(name.text()).then_some(Value::Inline),
            Module::External(range) => Some(Value::Child {
                declaration: *range,
                name: name.text().to_string(),
            }),
            Module::Uncertain => None,
        }
    }
}

#[derive(Default)]
pub(crate) struct Children<'a>(HashMap<TextRange, &'a Exports>);

impl<'a> Children<'a> {
    pub(crate) fn attach(&mut self, declaration: TextRange, exports: &'a Exports) {
        if !exports.0.is_empty() {
            self.0.insert(declaration, exports);
        }
    }

    pub(crate) fn known(&self, value: &Value) -> bool {
        match value {
            Value::Inline => true,
            Value::Child { declaration, name } => self
                .0
                .get(declaration)
                .is_some_and(|exports| exports.0.contains(name)),
            Value::Uncertain => false,
        }
    }
}
