use syntect::{
    dumps::{dump_to_file, dump_to_uncompressed_file},
    highlighting::ThemeSet,
};

fn dump_themes() -> Result<(), Box<dyn std::error::Error>> {
    let mut theme_set =
        ThemeSet::load_from_folder("assets/themes").expect("failed to load theme set");

    for key in theme_set.themes.keys().cloned().collect::<Vec<_>>() {
        if key != "Catppuccin Mocha" {
            println!("Removing theme: {}", key);
            theme_set.themes.remove(&key);
        }
    }

    println!("Loaded {} themes", theme_set.themes.len());
    dump_to_file(&theme_set, "assets/themes.themedump").expect("failed to dump theme set");
    Ok(())
}

fn dump_syntaxes() -> Result<(), Box<dyn std::error::Error>> {
    let mut ssb = syntect::parsing::SyntaxSetBuilder::new();
    ssb.add_from_folder("assets/syntax", true).unwrap();
    let syntax_set = ssb.build();

    println!("Loaded {} syntaxes", syntax_set.syntaxes().len());
    dump_to_uncompressed_file(&syntax_set, "assets/syntax.packdump")
        .expect("failed to dump syntax set");
    Ok(())
}

fn main() {
    dump_themes().expect("failed to dump themes");
    dump_syntaxes().expect("failed to dump syntaxes");
}
