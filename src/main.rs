mod actions;
mod events;
mod factories;
mod listeners;
mod report;
mod rules;
mod site;
mod tsx;

use report::Inventory;
use std::{env, fs, io, path::Path, process::ExitCode};
use walkdir::{DirEntry, WalkDir};

fn source(entry: &DirEntry) -> bool {
    let name = entry.file_name().to_string_lossy();
    if entry.file_type().is_dir() {
        return entry.depth() == 0
            || !(name.starts_with('.')
                || matches!(
                    name.as_ref(),
                    "node_modules"
                        | "build"
                        | "target"
                        | "dist"
                        | "coverage"
                        | "test"
                        | "tests"
                        | "__tests__"
                        | "__fixtures__"
                        | "e2e"
                        | "out"
                        | "storybook-static"
                ));
    }
    entry.file_type().is_file()
        && (name.ends_with(".tsx") || name.ends_with(".jsx"))
        && !name.split('.').any(|part| {
            matches!(
                part,
                "test" | "clienttest" | "servertest" | "spec" | "pw" | "stories" | "story"
            )
        })
}

fn scan(root: &Path) -> Result<Inventory, String> {
    if !root.is_dir() {
        return Err(format!("Expected directory: {}", root.display()));
    }
    let mut inventory = Inventory::default();
    for entry in WalkDir::new(root)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(source)
    {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let file = path
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = fs::read_to_string(path).map_err(|e| format!("{file}: {e}"))?;
        let sites = tsx::parse(&file, &text).map_err(|e| format!("{file}: {e}"))?;
        inventory.add_file(&file, &text, sites);
    }
    Ok(inventory)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [root] = args.as_slice() else {
        eprintln!("Usage: agent-ui-inventory <directory>");
        return ExitCode::from(2);
    };
    if root == "--version" {
        println!("agent-ui-inventory {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    match scan(Path::new(root)).and_then(|report| {
        serde_json::to_writer(io::stdout().lock(), &report).map_err(|e| e.to_string())
    }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}
