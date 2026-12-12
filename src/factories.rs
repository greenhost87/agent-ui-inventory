// Only literal render calls with an explicit module import. Never execute a factory.
use crate::site::{Attributes, Site};
use oxc_ast::ast::*;
use oxc_span::GetSpan;
use std::collections::HashMap;

enum Factory {
    React,
    BaseUi,
}
#[derive(Default)]
pub struct Factories(HashMap<String, Factory>);

impl Factories {
    pub fn imports(program: &Program) -> Self {
        let mut factories = Self::default();
        for statement in &program.body {
            let Statement::ImportDeclaration(import) = statement else {
                continue;
            };
            if import.import_kind.is_type() {
                continue;
            }
            for spec in import.specifiers.iter().flatten() {
                factories.register(import.source.value.as_str().unwrap_or_default(), spec);
            }
        }
        factories
    }

    fn register(&mut self, module: &str, spec: &ImportDeclarationSpecifier) {
        use ImportDeclarationSpecifier::*;
        let (name, kind) = match (module, spec) {
            ("react", ImportDefaultSpecifier(s)) => {
                (format!("{}.createElement", s.local.name), Factory::React)
            }
            ("react", ImportNamespaceSpecifier(s)) => {
                (format!("{}.createElement", s.local.name), Factory::React)
            }
            (_, ImportSpecifier(s)) if !s.import_kind.is_type() => {
                let factory = match (module, s.imported.name().as_str()) {
                    ("react", "createElement") => Factory::React,
                    ("@base-ui/react/use-render", "useRender") => Factory::BaseUi,
                    _ => return,
                };
                (s.local.name.to_string(), factory)
            }
            _ => return,
        };
        self.0.insert(name, kind);
    }

    pub fn site<'s>(
        &self,
        call: &CallExpression,
        source: &'s str,
        owner: &'s str,
    ) -> Option<Site<'s>> {
        let factory = self.0.get(call.callee.span().source_text(source))?;
        let (tag, props) = match (factory, call.arguments.first()?) {
            (Factory::React, Argument::StringLiteral(tag)) => {
                let props = match call.arguments.get(1) {
                    Some(Argument::ObjectExpression(obj)) => Some(obj.as_ref()),
                    _ => None,
                };
                (tag.span, props)
            }
            (Factory::BaseUi, Argument::ObjectExpression(options)) => {
                let Expression::StringLiteral(tag) = property(options, "defaultTagName")? else {
                    return None;
                };
                let props = match property(options, "props") {
                    Some(Expression::ObjectExpression(obj)) => Some(obj.as_ref()),
                    _ => None,
                };
                (tag.span, props)
            }
            _ => return None,
        };
        let attrs = props
            .map(|obj| object_attributes(obj, source))
            .unwrap_or_default();
        Some(Site {
            kind: crate::site::Kind::Element,
            offset: call.span.start as usize,
            component: tag.source_text(source).trim_matches(['\'', '"']),
            owner,
            attrs,
            text: None,
        })
    }
}

fn properties<'a>(obj: &'a ObjectExpression<'a>) -> impl Iterator<Item = &'a ObjectProperty<'a>> {
    obj.properties.iter().filter_map(|p| match p {
        ObjectPropertyKind::ObjectProperty(p) if !p.computed => Some(p.as_ref()),
        _ => None,
    })
}

fn property<'a>(obj: &'a ObjectExpression<'a>, name: &str) -> Option<&'a Expression<'a>> {
    properties(obj)
        .find(|p| {
            p.key
                .static_name()
                .is_some_and(|key| key.as_str() == Some(name))
        })
        .map(|p| &p.value)
}

pub fn object_attributes<'s>(obj: &ObjectExpression, source: &'s str) -> Attributes<'s> {
    properties(obj)
        .map(|p| {
            let name = p.key.span().source_text(source).trim_matches(['\'', '"']);
            let value = p.value.span().source_text(source).trim_matches(['\'', '"']);
            (name, value)
        })
        .collect()
}
