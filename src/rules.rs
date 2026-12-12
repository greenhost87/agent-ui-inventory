use crate::site::{Kind, Site};
use std::collections::BTreeMap;
type Event = (&'static str, &'static str);

fn implicit(site: &Site) -> Option<Event> {
    if site.kind == Kind::ExplicitOnly {
        return None;
    }
    let tag = site.component;
    let attrs = &site.attrs;
    match tag {
        "button" => Some(("button", "click")),
        "summary" => Some(("summary", "click")),
        "label" => Some(("label", "click")),
        "a" | "area" if attrs.contains_key("href") => Some(("href", "click")),
        _ if tag.ends_with("Link") && attrs.contains_key("to") => Some(("to", "click")),
        "SelectItem"
        | "Select.Item"
        | "Collapsible.Trigger"
        | "DropdownMenu.Trigger"
        | "DropdownMenuItem"
        | "DropdownMenu.Item"
            if !attrs.get("asChild").is_some_and(|v| *v != "false") =>
        {
            Some(("component", "click"))
        }
        "Link"
        | "NavLink"
        | "Button"
        | "IconButton"
        | "RadioGroupItem"
        | "TabsTrigger"
        | "CollapsibleTrigger"
        | "Collapsible.CollapsibleTrigger"
        | "Accordion.Trigger"
        | "DropdownMenuSubTrigger"
        | "Tabs.Trigger"
        | "DropdownMenuTrigger"
        | "SelectTrigger"
        | "PopoverTrigger"
        | "DialogTrigger" => Some(("component", "click")),
        _ if tag.starts_with(char::is_uppercase) && attrs.contains_key("href") => {
            Some(("href", "click"))
        }
        _ if tag.ends_with("SubmitButton") => Some(("component", "click")),
        "Checkbox" | "Switch" | "Select" | "FileInput" => Some(("component", "change")),
        "input" | "Input" | "TextField" | "PasswordInput" | "LabeledInput" | "CommandInput" => {
            match attrs.get("type").copied() {
                Some("button" | "reset" | "submit" | "image") => Some(("type", "click")),
                Some(
                    "checkbox" | "radio" | "range" | "file" | "color" | "date" | "time" | "month"
                    | "week" | "datetime-local",
                ) => Some(("type", "change")),
                _ => Some(("input", "fill")),
            }
        }
        "textarea" | "Textarea" => Some(("textarea", "fill")),
        "select" => Some(("select", "change")),
        _ if attrs
            .get("contentEditable")
            .is_some_and(|value| *value != "false") =>
        {
            Some(("contentEditable", "input"))
        }
        _ => match attrs.get("role").copied() {
            Some(
                "button" | "link" | "tab" | "menuitem" | "menuitemcheckbox" | "menuitemradio"
                | "option" | "treeitem" | "radio" | "checkbox" | "switch",
            ) => Some(("role", "click")),
            Some(
                "slider" | "searchbox" | "listbox" | "scrollbar" | "textbox" | "combobox"
                | "spinbutton",
            ) => Some(("role", "change")),
            _ => None,
        },
    }
}

pub fn classify<'a>(site: &Site<'a>) -> BTreeMap<&'static str, &'a str> {
    let mut events = BTreeMap::new();
    for &name in site.attrs.keys() {
        if let Some(action) = crate::events::jsx(site.component, name) {
            events.entry(action).or_insert(name);
        }
    }
    if let Some((attribute, action)) = implicit(site) {
        let explicit = match action {
            "click" => events.contains_key("doubleClick"),
            "fill" | "change" => events.contains_key("input") || events.contains_key("change"),
            _ => false,
        };
        if !explicit {
            events.entry(action).or_insert(attribute);
        }
    }
    events
}
