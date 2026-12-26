use clap::Parser;

use crate::output::json::JsonWriter;
use crate::{config, contexts::ScoopContext};

use crate::models::export::Export;

#[derive(Debug, Clone, Parser)]
/// Exports installed apps, buckets (and optionally configs) in JSON format
pub struct Args {
    #[clap(short, long, help = "Export the scoop config as well")]
    config: bool,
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

        let writer = JsonWriter::from_string(output);
        writer.write(std::io::stdout())?;

        Ok(())
    }
}
