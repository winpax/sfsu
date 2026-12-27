use std::{
    fs::{File, OpenOptions},
    path::Path,
};

use syntect::highlighting::ThemeSet;

const INCLUDED_THEMES: &[&str] = &["Catppuccin Mocha", "Catppuccin Latte"];

fn open_dump(path: impl AsRef<Path>) -> std::io::Result<File> {
    OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)
}

fn dump_themes(path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
    let mut theme_set =
        ThemeSet::load_from_folder("assets/themes").expect("failed to load theme set");

    for key in theme_set.themes.keys().cloned().collect::<Vec<_>>() {
        if !INCLUDED_THEMES.contains(&key.as_str()) {
            println!("Removing theme: {}", key);
            theme_set.themes.remove(&key);
        }
    }

    let theme_count = theme_set.themes.len();
    println!("Loaded {theme_count} themes");
    if theme_count == 0 {
        println!("cargo::error=Missing themes. Check that submodules have been initialised")
    }
    let output = open_dump(path)?;

    postcard::to_io(&theme_set, output)?;
    Ok(())
}

fn dump_syntaxes(path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
    let mut ssb = syntect::parsing::SyntaxSetBuilder::new();
    ssb.add_from_folder("assets/syntax", true).unwrap();
    let syntax_set = ssb.build();

    let syntax_count = syntax_set.syntaxes().len();
    println!("Loaded {syntax_count} syntaxes");
    if syntax_count == 0 {
        println!("cargo::error=Missing syntax definitions")
    }
    if syntax_set.find_syntax_by_extension("json").is_none() {
        println!("cargo::error=Missing JSON syntax definition")
    }

    let output = open_dump(path)?;
    postcard::to_io(&syntax_set, output)?;

    Ok(())
}

fn main() {
    let theme_path = std::env::var("OUT_DIR").unwrap() + "/themes.bin";
    dump_themes(theme_path).expect("failed to dump themes");

    let syntax_path = std::env::var("OUT_DIR").unwrap() + "/syntaxes.bin";
    dump_syntaxes(syntax_path).expect("failed to dump syntaxes");
}
