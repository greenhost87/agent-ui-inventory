use crate::{actions::actions, site::Site};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inventory {
    schema_version: u8,
    files: usize,
    interactions: Vec<Interaction>,
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            schema_version: 1,
            files: 0,
            interactions: vec![],
        }
    }
}

#[derive(Serialize)]
struct Interaction {
    id: String,
    file: String,
    line: usize,
    column: usize,
    component: String,
    interaction: &'static str,
    attribute: String,
    text: Option<String>,
}

impl Inventory {
    pub fn add_file(&mut self, file: &str, source: &str, sites: Vec<Site>) {
        self.files += 1;
        let mut lines = vec![0];
        lines.extend(source.match_indices('\n').map(|(i, _)| i + 1));
        let mut ids = Ids::default();
        for (site, interaction, attribute) in actions(&sites) {
            let line = lines.partition_point(|&start| start <= site.offset);
            let column = source[lines[line - 1]..site.offset].chars().count() + 1;
            self.interactions.push(Interaction {
                id: ids.next(file, site, interaction),
                file: file.to_owned(),
                line,
                column,
                component: site.component.to_owned(),
                interaction,
                attribute: attribute.to_owned(),
                text: site.text.map(str::to_owned),
            });
        }
    }
}

#[derive(Default)]
struct Ids(HashMap<String, usize>);

impl Ids {
    fn next(&mut self, file: &str, site: &Site, interaction: &str) -> String {
        let anchor = ["data-testid", "id", "aria-label"]
            .iter()
            .find_map(|k| site.attrs.get(k).copied())
            .or(site.text)
            .unwrap_or("");
        let key = [file, site.owner, site.component, interaction, anchor].join("\0");
        let ordinal = self.0.entry(key.clone()).or_default();
        *ordinal += 1;
        let digest = Sha256::digest(format!("{key}\0{ordinal}"));
        format!("{digest:x}")[..20].to_owned()
    }
}
