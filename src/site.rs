use std::collections::BTreeMap;

pub type Attributes<'a> = BTreeMap<&'a str, &'a str>;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Element,
    ExplicitOnly,
    Listener(&'static str),
}

pub struct Site<'s> {
    pub kind: Kind,
    pub offset: usize,
    pub component: &'s str,
    pub owner: &'s str,
    pub attrs: Attributes<'s>,
    pub text: Option<&'s str>,
}
