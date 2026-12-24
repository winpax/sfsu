use crate::{contexts::ScoopContext, shell::Shell};
use clap::Parser;
use quork::traits::list::ListVariants;

use super::CommandHooks as CommandsHooks;

#[derive(Debug, Clone, Parser)]
/// Generate hooks for the given shell
pub struct Args {
    #[clap(short = 'D', long, help = "The commands to disable")]
    disable: Vec<CommandsHooks>,

    #[clap(short = 'E', long, help = "The commands to exclusively enable")]
    enabled: Vec<CommandsHooks>,

    #[clap(short, long, help = "Print hooks for the given shell", default_value_t = Shell::Powershell)]
    shell: Shell,
}

impl super::Command for Args {
    fn runner_sync(self, _: &impl ScoopContext) -> Result<(), anyhow::Error> {
        let shell = self.shell;
        let shell_config = shell.config();
        let enabled_hooks: Vec<CommandsHooks> = {
            // Explicit binding here fixes type inference, as we explicitly cast it to a slice
            let enabled_hooks: &[CommandsHooks] = if self.enabled.is_empty() {
                &CommandsHooks::VARIANTS
            } else {
                &self.enabled
            };

            enabled_hooks
        }
        .iter()
        .filter(|variant| !self.disable.contains(variant))
        .copied()
        .collect();

        let mut output = String::new();
        shell.write_hooks(&mut output, &enabled_hooks)?;
        print!("{output}");

        Ok(())
    }
}
