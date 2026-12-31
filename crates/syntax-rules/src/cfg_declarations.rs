//! Apply Cargo's check-cfg additions once per package. Reuse the Rust
//! expression parser for nested calls, escapes, commas and raw strings.
use std::collections::BTreeSet;
use ra_ap_syntax::{
    AstNode, Edition,
    ast::{self, HasArgList, LiteralKind},
};

enum Accepted {
    Listed(BTreeSet<String>),
    Any,
}

enum Features {
    Named(BTreeSet<String>),
    NamedOrBare(BTreeSet<String>),
    Any,
}

pub struct Declarations {
    names: Accepted,
    features: Features,
    docsrs_values: Accepted,
}

#[derive(Debug)]
pub(crate) enum Unrecognized {
    Syntax,
    Form,
    InvalidString,
}

fn name(expr: &ast::Expr) -> Option<ast::NameRef> {
    let ast::Expr::PathExpr(path) = expr else {
        return None;
    };
    path.path()?.as_single_name_ref()
}

fn arguments(expr: &ast::Expr, expected: &str) -> Option<ast::ArgList> {
    let ast::Expr::CallExpr(call) = expr else {
        return None;
    };
    (name(&call.expr()?)?.text() == expected)
        .then(|| call.arg_list())
        .flatten()
}

fn marker(expr: &ast::Expr, expected: &str) -> bool {
    arguments(expr, expected).is_some_and(|args| args.args().next().is_none())
}

impl Declarations {
    pub(crate) fn parse<'a>(
        declarations: &[String],
        features: impl Iterator<Item = &'a str>,
    ) -> Result<Self, Unrecognized> {
        let mut this = Self {
            names: Accepted::Listed(BTreeSet::new()),
            features: Features::Named(features.map(str::to_owned).collect()),
            docsrs_values: Accepted::Listed(BTreeSet::new()),
        };
        for declaration in declarations {
            this.extend(declaration)?;
        }
        Ok(this)
    }

    fn extend(&mut self, declaration: &str) -> Result<(), Unrecognized> {
        let spelling = declaration.trim();
        let parsed = ast::Expr::parse(spelling, Edition::CURRENT);
        if !parsed.errors().is_empty() {
            return Err(Unrecognized::Syntax);
        }
        // A recovered root can have no reported errors and still not be an expression.
        let expr = ast::Expr::cast(parsed.syntax_node()).ok_or(Unrecognized::Syntax)?;
        if expr.syntax().text() != spelling {
            return Err(Unrecognized::Form);
        }
        let args = arguments(&expr, "cfg").ok_or(Unrecognized::Form)?;
        let mut inputs = args.args().enumerate().peekable();
        let mut feature = false;
        let mut docsrs = false;
        while let Some((index, input)) = inputs.next() {
            if let Some(key) = name(&input) {
                if let Accepted::Listed(names) = &mut self.names {
                    names.insert(key.text().to_owned());
                }
                feature |= key.text() == "feature";
                docsrs |= key.text() == "docsrs";
            } else if inputs.peek().is_some() {
                return Err(Unrecognized::Form);
            } else if index == 0 {
                if !marker(&input, "any") {
                    return Err(Unrecognized::Form);
                }
                self.names = Accepted::Any;
            } else {
                let values = arguments(&input, "values").ok_or(Unrecognized::Form)?;
                let mut items = values.args().enumerate().peekable();
                while let Some((position, value)) = items.next() {
                    if marker(&value, "any") && (position > 0 || items.peek().is_some()) {
                        return Err(Unrecognized::Form);
                    }
                    self.add_value(&value, feature, docsrs)?;
                }
                return Ok(());
            }
        }
        if feature {
            self.permit_bare();
        }
        Ok(())
    }

    fn add_value(
        &mut self,
        value: &ast::Expr,
        feature: bool,
        docsrs: bool,
    ) -> Result<(), Unrecognized> {
        if marker(value, "any") {
            if feature {
                self.features = Features::Any;
            }
            if docsrs {
                self.docsrs_values = Accepted::Any;
            }
        } else if marker(value, "none") {
            if feature {
                self.permit_bare();
            }
        } else if let ast::Expr::Literal(literal) = value
            && let LiteralKind::String(text) = literal.kind()
        {
            let decoded = text
                .value()
                .map_err(|_escape| Unrecognized::InvalidString)?;
            if feature
                && let Features::Named(names) | Features::NamedOrBare(names) = &mut self.features
            {
                names.insert(decoded.as_ref().to_owned());
            }
            if docsrs && let Accepted::Listed(values) = &mut self.docsrs_values {
                values.insert(decoded.into_owned());
            }
        } else {
            return Err(Unrecognized::Form);
        }
        Ok(())
    }

    fn permit_bare(&mut self) {
        if let Features::Named(names) = &mut self.features {
            self.features = Features::NamedOrBare(std::mem::take(names));
        }
    }

    pub(crate) fn permits_name(&self, name: &str) -> bool {
        match &self.names {
            Accepted::Any => true,
            Accepted::Listed(names) => names.contains(name),
        }
    }

    pub(crate) fn permits_feature(&self, value: Option<&str>) -> bool {
        match &self.features {
            Features::Any => true,
            Features::Named(names) => value.is_some_and(|name| names.contains(name)),
            Features::NamedOrBare(names) => value.is_none_or(|name| names.contains(name)),
        }
    }

    pub(crate) fn permits_docsrs_value(&self, value: Option<&str>) -> bool {
        match &self.docsrs_values {
            Accepted::Any => true,
            Accepted::Listed(values) => value.is_none_or(|value| values.contains(value)),
        }
    }
}
