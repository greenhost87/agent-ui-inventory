use crate::factories::Factories;
use crate::site::{Attributes, Kind, Site};
use oxc_allocator::Allocator;
use oxc_ast::{AstKind, ast::*};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};

struct Visitor<'s> {
    source: &'s str,
    sites: Vec<Site<'s>>,
    media: crate::listeners::MediaQueries<'s>,
    factories: Factories,
    owners: Vec<&'s str>,
}

fn component(kind: AstKind<'_>) -> Option<&BindingIdentifier<'_>> {
    match kind {
        AstKind::Function(f) => f.id.as_ref(),
        AstKind::VariableDeclarator(v)
            if matches!(v.init, Some(Expression::ArrowFunctionExpression(_))) =>
        {
            let BindingPattern::BindingIdentifier(name) = &v.id else {
                return None;
            };
            Some(name)
        }
        _ => None,
    }
}

impl<'s> Visitor<'s> {
    fn slice(&self, node: &impl GetSpan) -> &'s str {
        node.span().source_text(self.source)
    }
    fn attributes(&self, open: &JSXOpeningElement) -> Attributes<'s> {
        let mut attrs = Attributes::new();
        for item in &open.attributes {
            match item {
                JSXAttributeItem::Attribute(a) => {
                    attrs.insert(self.slice(&a.name), self.value(a));
                }
                JSXAttributeItem::SpreadAttribute(spread) => match &spread.argument {
                    Expression::ObjectExpression(obj) => {
                        attrs.extend(crate::factories::object_attributes(obj, self.source))
                    }
                    Expression::CallExpression(call) => {
                        for arg in &call.arguments {
                            if let Argument::ObjectExpression(obj) = arg {
                                attrs.extend(
                                    crate::factories::object_attributes(obj, self.source)
                                        .into_iter()
                                        .filter(|(key, _)| key.starts_with("on")),
                                );
                            }
                        }
                    }
                    _ => {}
                },
            }
        }
        attrs
    }

    fn element_kind(&self, component: &str, el: &JSXElement, attrs: &Attributes) -> Kind {
        if matches!(
            component,
            "DropdownMenuItem" | "DropdownMenu.Item" | "DropdownMenuTrigger"
        ) && self.has_menu_target(el, attrs)
        {
            return Kind::ExplicitOnly;
        }
        if component == "label"
            && !attrs.contains_key("htmlFor")
            && !attrs.contains_key("for")
            && !el
                .opening_element
                .attributes
                .iter()
                .any(|a| matches!(a, JSXAttributeItem::SpreadAttribute(_)))
            && !el.children.iter().any(|c| {
                matches!(c, JSXChild::Element(_) | JSXChild::Fragment(_))
                    || self.slice(c).contains('<')
                    || self.slice(c).trim_matches(['{', '}']).trim() == "children"
            })
        {
            Kind::ExplicitOnly
        } else {
            Kind::Element
        }
    }

    // A single nested action already has its own site. Keep explicit wrapper handlers.
    fn has_menu_target(&self, el: &JSXElement, attrs: &Attributes) -> bool {
        let mut children = el.children.iter().filter(|c| match c {
            JSXChild::Text(t) => !self.slice(t.as_ref()).trim().is_empty(),
            JSXChild::ExpressionContainer(e) => {
                !matches!(e.expression, JSXExpression::EmptyExpression(_))
            }
            _ => true,
        });
        let (Some(JSXChild::Element(child)), None) = (children.next(), children.next()) else {
            return false;
        };
        let open = &child.opening_element;
        let tag = self.slice(&open.name);
        let delegated = attrs.get("asChild").is_some_and(|v| *v != "false");
        let props = self.attributes(open);
        props.contains_key("onClick")
            || (delegated && matches!(tag, "button" | "Button" | "IconButton"))
            || (props.contains_key("href") && (tag == "a" || tag.starts_with(char::is_uppercase)))
    }

    fn value(&self, a: &JSXAttribute) -> &'s str {
        match &a.value {
            Some(JSXAttributeValue::StringLiteral(s)) => {
                self.slice(s.as_ref()).trim_matches(['\'', '"'])
            }
            Some(JSXAttributeValue::ExpressionContainer(e)) => {
                self.slice(&e.expression).trim_matches(['\'', '"'])
            }
            _ => "",
        }
    }
}

impl<'a> Visit<'a> for Visitor<'_> {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        self.media.enter(kind, self.source);
        if let Some(name) = component(kind) {
            self.owners.push(self.slice(name));
        }
    }

    fn leave_node(&mut self, kind: AstKind<'a>) {
        self.media.leave(kind);
        if component(kind).is_some() {
            self.owners.pop();
        }
    }
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        let owner = self.owners.last().copied().unwrap_or_default();
        if let Some(site) = self
            .factories
            .site(call, self.source, owner)
            .or_else(|| crate::listeners::site(call, self.source, owner, &self.media))
        {
            self.sites.push(site);
        }
        walk::walk_call_expression(self, call);
    }

    fn visit_jsx_element(&mut self, el: &JSXElement<'a>) {
        let open = &el.opening_element;
        let attrs = self.attributes(open);
        let text = el.children.iter().find_map(|child| match child {
            JSXChild::Text(t) => Some(self.slice(t.as_ref()).trim()).filter(|t| !t.is_empty()),
            _ => None,
        });
        let owner = self.owners.last().copied().unwrap_or_default();
        let component = self.slice(&open.name);
        let kind = self.element_kind(component, el, &attrs);
        self.sites.push(Site {
            kind,
            offset: open.span.start as usize,
            component,
            owner,
            attrs,
            text,
        });
        walk::walk_jsx_element(self, el);
    }
}

pub fn parse<'s>(file: &str, source: &'s str) -> Result<Vec<Site<'s>>, String> {
    let allocator = Allocator::default();
    let ty = SourceType::from_path(file).map_err(|e| e.to_string())?;
    let parsed = Parser::new(&allocator, source, ty).parse();
    if let Some(error) = parsed.diagnostics.first() {
        return Err(error.to_string());
    }
    let mut visitor = Visitor {
        source,
        sites: vec![],
        media: Default::default(),
        factories: Factories::imports(&parsed.program),
        owners: vec![],
    };
    visitor.visit_program(&parsed.program);
    Ok(visitor.sites)
}
