#![allow(dead_code)]

use std::fs;
use std::path::Path;

pub fn rust_sources(dir: impl AsRef<Path>) -> Vec<(String, String)> {
    let mut found = Vec::new();

    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();

        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "target") {
                found.extend(rust_sources(&path));
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let text = fs::read_to_string(&path).unwrap();

            found.push((path.display().to_string(), text));
        }
    }

    found
}

pub fn has_crowded_item(text: &str) -> bool {
    const STARTS: [&str; 8] = [
        "fn ",
        "pub fn ",
        "pub(crate) fn ",
        "impl",
        "struct ",
        "pub struct ",
        "pub enum ",
        "#[",
    ];

    let lines: Vec<&str> = text.lines().map(str::trim).collect();

    lines
        .windows(2)
        .any(|pair| pair[0] == "}" && STARTS.iter().any(|start| pair[1].starts_with(start)))
}

pub fn crowded_items(crates: &str) -> Vec<String> {
    rust_sources(crates)
        .into_iter()
        .filter(|(path, _)| !path.ends_with("style.rs"))
        .filter(|(_, text)| has_crowded_item(text))
        .map(|(path, _)| path)
        .collect()
}
