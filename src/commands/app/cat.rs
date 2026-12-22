use std::{fs::File, io::Read, sync::atomic::Ordering};

use crate::{contexts::ScoopContext, packages::reference::package};
use clap::Parser;
use syntect::{
    easy::HighlightLines,
    highlighting::Style,
    util::{LinesWithEndings, as_24_bit_terminal_escaped},
};

use crate::{COLOR_ENABLED, abandon, output::theme};

#[derive(Debug, Clone, Parser)]
/// Show content of specified manifest
pub struct Args {
    #[clap(help = "The manifest to display")]
    package: package::Reference,

    #[clap(
        long,
        help = "Syntax theme to use (e.g. 'Catppuccin Latte', 'Catppuccin Mocha'). Auto-detected from terminal background when omitted.",
        env = "SFSU_THEME"
    )]
    theme: Option<String>,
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
            let ts = themes::load_themes()?;
            let theme_name = self
                .theme
                .as_deref()
                .unwrap_or_else(|| theme::default_theme_name());
            let theme = ts
                .themes
                .get(theme_name)
                .ok_or_else(|| anyhow::anyhow!("Theme '{theme_name}' not found. Available: {:?}", ts.themes.keys().collect::<Vec<_>>()))?;

            let ps = themes::load_syntaxes()?;
            let syntax = ps.find_syntax_by_extension("json").unwrap();

            let mut highlighter = HighlightLines::new(syntax, theme);

            for line in LinesWithEndings::from(&manifest_content) {
                let ranges: Vec<(Style, &str)> = highlighter.highlight_line(line, &ps).unwrap();
                print!("{}", as_24_bit_terminal_escaped(&ranges[..], false));
            }

            // Clear the formatting
            println!("\x1b[0m");
        } else {
            print!("{manifest_content}");
        }

        Ok(())
    }
}
