use std::fs;
use std::path::{Path, PathBuf};

use syn::visit::{self, Visit};
use syn::{ItemUse, UseTree};

const EXTERNAL_CRATES: &[&str] = &["tauri", "windows"];

#[derive(Default)]
struct PathCollector {
    paths: Vec<Vec<String>>,
}

impl<'ast> Visit<'ast> for PathCollector {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.paths.push(
            path.segments
                .iter()
                .map(|segment| segment.ident.to_string())
                .collect(),
        );
        visit::visit_path(self, path);
    }

    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        collect_use_tree(&item.tree, &mut Vec::new(), &mut self.paths);
    }
}

fn collect_use_tree(tree: &UseTree, prefix: &mut Vec<String>, paths: &mut Vec<Vec<String>>) {
    match tree {
        UseTree::Path(step) => {
            prefix.push(step.ident.to_string());
            collect_use_tree(&step.tree, prefix, paths);
            prefix.pop();
        }
        UseTree::Name(name) => paths.push(with_last(prefix, &name.ident)),
        UseTree::Rename(rename) => paths.push(with_last(prefix, &rename.ident)),
        UseTree::Glob(_) => paths.push(prefix.clone()),
        UseTree::Group(group) => {
            for item in &group.items {
                collect_use_tree(item, prefix, paths);
            }
        }
    }
}

fn with_last(prefix: &[String], last: &syn::Ident) -> Vec<String> {
    let mut path = prefix.to_vec();
    path.push(last.to_string());
    path
}

fn rust_files(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    files
}

fn paths_used_in(file: &Path) -> Vec<Vec<String>> {
    let source = fs::read_to_string(file).unwrap();
    let syntax = syn::parse_file(&source).unwrap();
    let mut collector = PathCollector::default();
    collector.visit_file(&syntax);
    collector.paths
}

fn breaks_rule(path: &[String], forbidden: &str) -> bool {
    if EXTERNAL_CRATES.contains(&forbidden) {
        return path.len() > 1
            && path.first().is_some_and(|root| {
                root == forbidden || root.starts_with(&format!("{forbidden}_"))
            });
    }
    let forbidden: Vec<&str> = forbidden.split("::").collect();
    path.len() >= forbidden.len()
        && path
            .iter()
            .zip(&forbidden)
            .all(|(segment, part)| segment == part)
}

fn assert_layer_avoids(layer: &str, forbidden: &[&str]) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join(layer);
    let mut violations = Vec::new();
    for file in rust_files(&folder) {
        for path in paths_used_in(&file) {
            for rule in forbidden.iter().filter(|rule| breaks_rule(&path, rule)) {
                violations.push(format!("{}: {} ({rule})", file.display(), path.join("::")));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "{layer} crosses a layer boundary:\n{}",
        violations.join("\n")
    );
}

#[test]
fn domain_knows_no_other_layer_and_no_outside_world() {
    assert_layer_avoids(
        "domain",
        &[
            "crate::services",
            "crate::storage",
            "crate::platform",
            "crate::commands",
            "crate::app",
            "tauri",
            "windows",
            "std::fs",
        ],
    );
}

#[test]
fn services_know_only_the_domain_and_their_ports() {
    assert_layer_avoids(
        "services",
        &[
            "crate::storage",
            "crate::platform",
            "crate::commands",
            "crate::app",
            "tauri",
            "windows",
            "std::fs",
        ],
    );
}

#[test]
fn storage_knows_no_tauri_windows_or_outer_layers() {
    assert_layer_avoids(
        "storage",
        &[
            "crate::platform",
            "crate::commands",
            "crate::app",
            "tauri",
            "windows",
        ],
    );
}

#[test]
fn platform_knows_no_storage_or_commands() {
    assert_layer_avoids("platform", &["crate::storage", "crate::commands"]);
}

#[test]
fn commands_know_no_platform_or_storage() {
    assert_layer_avoids("commands", &["crate::platform", "crate::storage"]);
}

#[test]
fn a_grouped_import_is_still_checked() {
    let syntax = syn::parse_file("use crate::{domain::Key, platform::clipboard};").unwrap();
    let mut collector = PathCollector::default();
    collector.visit_file(&syntax);
    assert!(
        collector
            .paths
            .iter()
            .any(|path| breaks_rule(path, "crate::platform"))
    );
}

#[test]
fn a_plugin_crate_counts_as_tauri() {
    let path = vec!["tauri_plugin_store".to_owned(), "StoreExt".to_owned()];
    assert!(breaks_rule(&path, "tauri"));
}
