use clap::Parser;

use crate::commands::app::cat::Theme;
use crate::output::json::JsonWriter;
use crate::{config, contexts::ScoopContext};

use crate::models::export::Export;

#[derive(Debug, Clone, Parser)]
/// Exports installed apps, buckets (and optionally configs) in JSON format
pub struct Args {
    #[clap(short, long, help = "Export the scoop config as well")]
    config: bool,

    #[command(flatten)]
    theme: Theme,
}

impl super::Command for Args {
    fn runner_sync(self, ctx: &impl ScoopContext<Config = config::Scoop>) -> anyhow::Result<()> {
        let export = {
            let mut export = Export::load(ctx)?;

            if !self.config {
                export.config = None;
            }

            export
        };

        let output = serde_json::to_string_pretty(&export)?;

        let mut writer = JsonWriter::from_string(output);
        if self.theme.is_light() {
            writer.set_theme(termbg::Theme::Light);
        } else {
            writer.set_theme(termbg::Theme::Dark);
        }

        writer.write(std::io::stdout())?;

        Ok(())
    }
}
