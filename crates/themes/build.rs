use std::path::Path;

use syntect::{
    dumps::{dump_to_file, dump_to_uncompressed_file},
    highlighting::ThemeSet,
};

const INCLUDED_THEMES: &[&str] = &["Catppuccin Mocha", "Catppuccin Latte"];

fn dump_themes(path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
    let mut theme_set =
        ThemeSet::load_from_folder("assets/themes").expect("failed to load theme set");

    for key in theme_set.themes.keys().cloned().collect::<Vec<_>>() {
        if !INCLUDED_THEMES.contains(&key.as_str()) {
            println!("Removing theme: {}", key);
            theme_set.themes.remove(&key);
        }
    }

    println!("Loaded {} themes", theme_set.themes.len());
    dump_to_file(&theme_set, path).expect("failed to dump theme set");
    Ok(())
}

fn dump_syntaxes(path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
    let mut ssb = syntect::parsing::SyntaxSetBuilder::new();
    ssb.add_from_folder("assets/syntax", true).unwrap();
    let syntax_set = ssb.build();

    println!("Loaded {} syntaxes", syntax_set.syntaxes().len());
    dump_to_uncompressed_file(&syntax_set, path).expect("failed to dump syntax set");
    Ok(())
}

fn main() {
    let theme_path = std::env::var("OUT_DIR").unwrap() + "/themes.bin";
    dump_themes(theme_path).expect("failed to dump themes");

    let syntax_path = std::env::var("OUT_DIR").unwrap() + "/syntaxes.bin";
    dump_syntaxes(syntax_path).expect("failed to dump syntaxes");
}
