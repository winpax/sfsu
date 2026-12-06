use std::{
    fs::File,
    io::{BufRead, Read},
    sync::atomic::Ordering,
};

use crate::{contexts::ScoopContext, packages::reference::package};
use clap::Parser;
use syntect::{
    easy::HighlightFile,
    highlighting::{Style, ThemeSet},
    util::as_24_bit_terminal_escaped,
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
            let mut buf = vec![];

            let mut file = File::open(manifest)?;
            file.read_to_end(&mut buf)?;

            buf
        };

        if COLOR_ENABLED.load(Ordering::Relaxed) {
            let ts = ThemeSet::load_defaults();
            let theme = ts.themes.get("InspiredGitHub").unwrap();
            let ss = syntect::parsing::SyntaxSet::load_defaults_newlines();
            let mut highlighter = HighlightFile::new(manifest, &ss, theme)?;

            // We use read_line instead of `for line in highlighter.reader.lines()` because that
            // doesn't return strings with a `\n`, and including the `\n` gets us more robust highlighting.
            // See the documentation for `SyntaxSetBuilder::add_from_folder`.
            // It also allows re-using the line buffer, which should be a tiny bit faster.
            let mut line = String::new();
            while highlighter.reader.read_line(&mut line).unwrap() > 0 {
                {
                    let regions: Vec<(Style, &str)> = highlighter
                        .highlight_lines
                        .highlight_line(&line, &ss)
                        .unwrap();
                    print!("{}", as_24_bit_terminal_escaped(&regions[..], true));
                }
                line.clear();
            }

            // Clear the formatting
            println!("\x1b[0m");
        } else {
            print!("{}", String::from_utf8_lossy(&manifest_content));
        }

        Ok(())
    }
}
