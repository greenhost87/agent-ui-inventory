use crate::{events, site::Site};
use oxc_ast::{AstKind, ast::*};
use oxc_span::GetSpan;

// Track direct matchMedia bindings only, up to the end of their block.
#[derive(Default)]
pub struct MediaQueries<'s> {
    names: Vec<&'s str>,
    marks: Vec<usize>,
}
impl<'s> MediaQueries<'s> {
    pub fn enter(&mut self, kind: AstKind, source: &'s str) {
        match kind {
            AstKind::BlockStatement(_) | AstKind::FunctionBody(_) => {
                self.marks.push(self.names.len())
            }
            AstKind::VariableDeclarator(v) => {
                if let (BindingPattern::BindingIdentifier(id), Some(init)) = (&v.id, &v.init)
                    && is_media_query(init, source)
                {
                    self.names.push(id.span.source_text(source));
                }
            }
            _ => {}
        }
    }
    pub fn leave(&mut self, kind: AstKind) {
        if matches!(kind, AstKind::BlockStatement(_) | AstKind::FunctionBody(_)) {
            self.names.truncate(self.marks.pop().unwrap_or_default());
        }
    }
}

fn is_media_query(expr: &Expression, source: &str) -> bool {
    let Expression::CallExpression(call) = expr else {
        return false;
    };
    matches!(
        call.callee.span().source_text(source),
        "matchMedia" | "window.matchMedia" | "globalThis.matchMedia"
    )
}

pub fn site<'s>(
    call: &CallExpression,
    source: &'s str,
    owner: &'s str,
    media: &MediaQueries,
) -> Option<Site<'s>> {
    let [Argument::StringLiteral(name), _, ..] = call.arguments.as_slice() else {
        return None;
    };
    let receiver = match &call.callee {
        Expression::StaticMemberExpression(m) if m.property.name.as_str() == "addEventListener" => {
            Some(&m.object)
        }
        Expression::Identifier(id) if id.name.as_str() == "addEventListener" => None,
        _ => return None,
    };
    let component = receiver.map_or("window", |obj| obj.span().source_text(source));
    let action = events::dom(name.value.as_str()?)?;
    if action == "change"
        && (media.names.contains(&component)
            || receiver.is_some_and(|obj| is_media_query(obj, source)))
    {
        return None;
    }
    Some(Site {
        kind: crate::site::Kind::Listener(action),
        offset: call.span.start as usize,
        component,
        owner,
        attrs: Default::default(),
        text: None,
    })
}
