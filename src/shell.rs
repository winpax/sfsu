//! Shell related utilities

use itertools::Itertools;
use strum::Display;

use crate::commands::CommandHooks;

#[derive(Debug, Default, Copy, Clone, Display, PartialEq, Eq)]
#[strum(serialize_all = "snake_case")]
#[allow(missing_docs)]
/// A supported shell
pub enum Shell {
    #[default]
    Powershell,
    Bash,
    Zsh,
    Nu,
    Cmd,
}

impl clap::ValueEnum for Shell {
    fn value_variants<'a>() -> &'a [Self] {
        &[Self::Powershell, Self::Bash, Self::Zsh, Self::Nu, Self::Cmd]
    }
    fn to_possible_value<'a>(&self) -> Option<clap::builder::PossibleValue> {
        match self {
            Self::Powershell => Some(clap::builder::PossibleValue::new("powershell")),
            Self::Bash => Some(clap::builder::PossibleValue::new("bash")),
            Self::Zsh => Some(clap::builder::PossibleValue::new("zsh")),
            Self::Nu => Some(clap::builder::PossibleValue::new("nu")),
            Self::Cmd => Some(clap::builder::PossibleValue::new("cmd").alias("command prompt")),
        }
    }
}

impl Shell {
    #[must_use]
    /// Get the shell config path
    pub fn config(self) -> ShellConfig {
        ShellConfig::new(self)
    }

    pub fn write_hooks(
        self,
        writer: &mut impl std::fmt::Write,
        hooks: &[CommandHooks],
    ) -> std::fmt::Result {
        if self == Shell::Cmd {
            writeln!(
                writer,
                "@echo off\n\
                setlocal"
            )?;
            writeln!(
                writer,
                r#"set "HOOK_COMMANDS={}""#,
                hooks.iter().map(|hook| hook.hook()).join(" ")
            )?;

            if std::env::var_os("SCOOP").is_some() {
                writeln!(writer, r#"set "REAL_SCOOP=%SCOOP%\scoop\shims\scoop.cmd""#)
            } else {
                writeln!(
                    writer,
                    r#"set "REAL_SCOOP=%USERPROFILE%\scoop\shims\scoop.cmd""#
                )
            }?;

            writeln!(writer, r#"if "%~1"=="" goto :use_scoop"#)?;

            writeln!(
                writer,
                "for %%S in (%PASSTHROUGH%) do (\n\
                    if /i \"%~1\"==\"%%S\" goto :use_scoop\n\
                )\n\
                :use_sfsu\n\
                sfsu %*\n\
                exit /b %ERRORLEVEL%\n\
                :use_scoop\n\
                call \"\n\
                    % REAL_SCOOP\n\
                    % \" %*\n\
                exit /b %ERRORLEVEL%\n\
                "
            )?;
        } else {
            self.hook_prefix(writer)?;

            for hook in hooks {
                self.write_hook(writer, *hook)?;
            }

            self.hook_suffix(writer)?;
        }

        Ok(())
    }

    pub fn hook_prefix(self, writer: &mut impl std::fmt::Write) -> std::fmt::Result {
        match self {
            Shell::Powershell => write!(writer, "function scoop {{ switch ($args[0]) {{ "),
            Shell::Bash | Shell::Zsh => writeln!(
                writer,
                "SCOOP_EXEC=$(which scoop) \n\
                    scoop () {{ \n\
                    case $1 in"
            ),
            Shell::Nu | Shell::Cmd => Ok(()),
        }
    }

    pub fn hook_suffix(self, writer: &mut impl std::fmt::Write) -> std::fmt::Result {
        let shell_config = self.config();
        match self {
            Shell::Powershell => writeln!(writer, "default {{ scoop.ps1 @args }} }} }}"),
            Shell::Bash | Shell::Zsh => writeln!(
                writer,
                "(*) $SCOOP_EXEC $@ ;; \n\
                    esac \n\
                    }} \n\n\
                    # Add the following to the end of your ~/.{shell_config} \n\
                    #   source <(sfsu.exe hook --shell {self})"
            ),
            Shell::Nu => writeln!(
                writer,
                "\n# To add this to your config, run `sfsu hook --shell {self} | save ~/.cache/sfsu.nu`\n\
                        # And then in your {shell_config} add the following line to the end:\n\
                        #   source ~/.cache/sfsu.nu"
            ),
            Shell::Cmd => todo!(),
        }
    }

    pub fn write_hook(
        self,
        writer: &mut impl std::fmt::Write,
        command: CommandHooks,
    ) -> std::fmt::Result {
        match self {
            Shell::Powershell => write!(
                writer,
                "  '{hook}' {{ return sfsu.exe {command} @($args | Select-Object -Skip 1) }} ",
                hook = command.hook(),
                command = command.command(),
            ),
            Shell::Bash | Shell::Zsh => writeln!(
                writer,
                "({hook}) sfsu.exe {command} ${{@:2}} ;;",
                hook = command.hook(),
                command = command.command(),
            ),
            Shell::Nu => writeln!(
                writer,
                "def --wrapped \"scoop {hook}\" [...rest] {{ sfsu {command} ...$rest }}",
                hook = command.hook(),
                command = command.command(),
            ),
            Shell::Cmd => Ok(()),
        }
    }
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
/// The shell config path
pub struct ShellConfig(Shell);

impl ShellConfig {
    #[must_use]
    /// Create a new shell config path from the provided [`Shell`]
    pub fn new(shell: Shell) -> Self {
        Self(shell)
    }

    #[must_use]
    /// Get the shell config path
    pub fn path(self) -> &'static str {
        match self.0 {
            Shell::Powershell => "$PROFILE",
            Shell::Bash => "bashrc",
            Shell::Zsh => "zshrc",
            Shell::Nu => "$nu.config-path",
            Shell::Cmd => todo!(),
        }
    }
}

impl std::fmt::Display for ShellConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.path())
    }
}
