use std::{fs::File, io::Read, sync::atomic::Ordering};

use crate::{contexts::ScoopContext, packages::reference::package};
use clap::Parser;
use syntect::{
    easy::HighlightLines,
    highlighting::{Style, Theme, ThemeSet},
    parsing::{SyntaxDefinition, SyntaxReference, SyntaxSet, SyntaxSetBuilder},
    util::{LinesWithEndings, as_24_bit_terminal_escaped},
};

use crate::{COLOR_ENABLED, abandon};

#[derive(Debug, Clone, Parser)]
/// Show content of specified manifest
pub struct Args {
    #[clap(help = "The manifest to display")]
    package: package::Reference,
}

impl super::Command for Args {
    fn runner_sync(self, ctx: &impl ScoopContext) -> Result<(), anyhow::Error> {
        let manifests = self.package.list_manifest_paths(ctx);

        if manifests.is_empty() {
            abandon!("No manifests found for {}", self.package);
        }

        let manifest = &manifests[0];

        let manifest_content = {
            let mut buf = String::new();

            let mut file = File::open(manifest)?;
            file.read_to_string(&mut buf)?;

            buf
        };

        if COLOR_ENABLED.load(Ordering::Relaxed) {
            const TS_DATA: &[u8] = include_bytes!("../../../assets/themes.themedump");
            const SS_DATA: &[u8] = include_bytes!("../../../assets/syntax.packdump");

            let ts: ThemeSet = syntect::dumps::from_binary(TS_DATA);
            let theme = ts.themes.get("Catppuccin Mocha").unwrap();

            let ps: SyntaxSet = syntect::dumps::from_uncompressed_data(SS_DATA)?;
            let syntax = ps.find_syntax_by_extension("json").unwrap();

            let mut highlighter = HighlightLines::new(syntax, theme);

            for line in LinesWithEndings::from(&manifest_content) {
                let ranges: Vec<(Style, &str)> = highlighter.highlight_line(line, &ps).unwrap();
                print!("{}", as_24_bit_terminal_escaped(&ranges[..], true));
            }

            // Clear the formatting
            println!("\x1b[0m");
        } else {
            print!("{manifest_content}");
        }

        Ok(())
    }
}
