use std::{fs::OpenOptions, path::Path};

use syntect::{highlighting::ThemeSet, parsing::SyntaxSet};
use theme_set::Sets;

const INCLUDED_THEMES: &[&str] = &["Catppuccin Mocha", "Catppuccin Latte"];

fn load_themes() -> Result<ThemeSet, Box<dyn std::error::Error>> {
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

    Ok(theme_set)
}

fn load_syntaxes() -> Result<SyntaxSet, Box<dyn std::error::Error>> {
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

    Ok(syntax_set)
}

fn main() {
    let themes = load_themes().expect("failed to dump themes");
    let syntax = load_syntaxes().expect("failed to dump syntaxes");

    let sets = Sets { themes, syntax };

    let out_dir = std::env::var_os("OUT_DIR").expect("out dir");
    let out_path: &Path = out_dir.as_ref();
    let out_file = out_path.join("sets.bin");

    let file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(out_file)
        .unwrap();

    postcard::to_io(&sets, file).unwrap();
}
