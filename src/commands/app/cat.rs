use std::{fs::File, io::Read, sync::atomic::Ordering};

use crate::{contexts::ScoopContext, packages::reference::package};
use clap::Parser;
use syntect::{
    easy::HighlightLines,
    highlighting::Style,
    util::{LinesWithEndings, as_24_bit_terminal_escaped},
};

use crate::{COLOR_ENABLED, abandon};

#[derive(Debug, Clone, Parser)]
/// Show content of specified manifest
pub struct Args {
    #[clap(help = "The manifest to display")]
    package: package::Reference,

    #[command(flatten)]
    theme: Theme,
}

#[derive(Debug, Copy, Clone, Parser)]
#[group(required = false, multiple = false)]
pub struct Theme {
    #[arg(long, short = 'L')]
    light: bool,

    #[arg(long, short = 'D')]
    dark: bool,
}

impl Theme {
    pub fn is_light(self) -> bool {
        use std::time::Duration;

        if self.light {
            return true;
        }
        if self.dark {
            return false;
        }

        let timeout = Duration::from_millis(100);
        let theme = termbg::theme(timeout).unwrap_or(termbg::Theme::Dark);

        match theme {
            termbg::Theme::Light => true,
            termbg::Theme::Dark => false,
        }
    }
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
            let theme_data = themes::Sets::load()?;
            let theme = if self.theme.is_light() {
                theme_data.get_light_theme()
            } else {
                theme_data.get_dark_theme()
            };

            let syntax = theme_data.get_json();

            let mut highlighter = HighlightLines::new(syntax, theme);

            for line in LinesWithEndings::from(&manifest_content) {
                let ranges: Vec<(Style, &str)> = highlighter
                    .highlight_line(line, &theme_data.syntax)
                    .unwrap();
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
