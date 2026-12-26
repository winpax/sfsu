use std::fs::File;

use crate::{contexts::ScoopContext, output::json::JsonWriter, packages::reference::package};
use clap::Parser;

use crate::abandon;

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

        let file = File::open(manifest)?;

        let mut writer = JsonWriter::from_reader(file);
        writer.set_theme(if self.theme.is_light() {
            termbg::Theme::Light
        } else {
            termbg::Theme::Dark
        });
        let mut stdout = std::io::stdout();
        writer.write(&mut stdout)?;

        Ok(())
    }
}
