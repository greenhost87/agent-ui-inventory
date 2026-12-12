use crate::{
    rules::classify,
    site::{Kind, Site},
};
use std::collections::{HashMap, HashSet};

type Action<'s> = (&'s Site<'s>, &'static str, &'s str);

// Count a local <Button> wrapper at its uses when it has just one <button>.
// Never suppress a second native control or a gesture missing from the uses.
pub fn actions<'s>(sites: &'s [Site<'s>]) -> Vec<Action<'s>> {
    let mut rows = Vec::new();
    let mut uses = HashSet::new();
    let mut counts = HashMap::new();
    for site in sites {
        if let Kind::Listener(action) = site.kind {
            rows.push((site, action, "addEventListener"));
            continue;
        }
        if site.component == "button" {
            *counts.entry(site.owner).or_insert(0usize) += 1;
        }
        for (action, attribute) in classify(site) {
            if matches!(site.component, "Button" | "IconButton")
                && !matches!(site.owner, "Button" | "IconButton")
            {
                uses.insert((site.component, action));
            }
            rows.push((site, action, attribute));
        }
    }
    rows.retain(|(site, action, _)| {
        !(site.kind == Kind::Element
            && site.component == "button"
            && counts.get(site.owner) == Some(&1)
            && uses.contains(&(site.owner, *action)))
    });
    rows
}
