#![warn(clippy::all, clippy::pedantic, rust_2018_idioms)]
// Allow using single match instead of if let
// This allows us to circumvent the lifetime changes coming in rust 2024
#![allow(clippy::single_match_else)]
// Ignore this lint for now. Cases are not an issue,
// and it cannot be disabled for a single line AFAIK
#![allow(tail_expr_drop_order)]
// TODO: Replace regex with glob

pub mod calm_panic;
pub mod commands;
pub mod diagnostics;
pub mod errors;
pub mod float;
pub mod handlers;
pub mod limits;
pub mod logging;
pub mod matching;
pub mod models;
pub mod output;
pub mod validations;
pub mod wrappers;

// The following were ported from sprinkles
// This is here for my own reference
pub mod arch;
pub mod buckets;
pub mod cache;
pub mod config;
pub mod contexts;
pub mod env;
pub mod git;
pub mod handles;
pub mod hash;
pub mod packages;
pub mod progress;
pub mod proxy;
pub mod requests;
pub mod scripts;
pub mod shell;
pub mod system;
pub mod version;

use std::{
    io::IsTerminal,
    sync::atomic::{AtomicBool, Ordering},
};

use clap::Parser;

use arch::Architecture;
use commands::{Commands, Runnable};
use contexts::{AnyContext, ScoopContext, User};
use logging::Logger;
use validations::Validate;

#[cfg(feature = "contexts")]
use contexts::Global;

mod shadow {
    #![allow(clippy::large_const_arrays)]
    include!(concat!(env!("OUT_DIR"), "/shadow.rs"));
}

mod versions {
    pub const SFSU_LONG_VERSION: &str = include_str!(concat!(env!("OUT_DIR"), "/long_version.txt"));
}

#[macro_use]
extern crate log;

// TODO: Add dry-run option for debugging

/// Scoop utilities that can replace the slowest parts of Scoop, and run anywhere from 30-100 times faster
#[derive(Debug, Parser)]
#[clap(about, long_about, version, long_version = versions::SFSU_LONG_VERSION, author)]
#[allow(clippy::struct_excessive_bools)]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,

    #[clap(
        long,
        global = true,
        help = "Disable terminal formatting",
        env = "NO_COLOR"
    )]
    pub no_color: bool,

    #[clap(
        long,
        global = true,
        help = "Print in the raw JSON output, rather than a human readable format, if the command supports it"
    )]
    pub json: bool,

    #[clap(short, long, global = true, help = "Show more information in outputs")]
    pub verbose: bool,

    #[clap(long, global = true, help = "Enable debug logging")]
    pub debug: bool,

    #[clap(
        long,
        global = true,
        help = "Disable using git commands for certain parts of the program. Allows sfsu to work entirely if you don't have git installed, but can negatively affect performance",
        env = "DISABLE_GIT"
    )]
    pub disable_git: bool,

    #[cfg(feature = "contexts")]
    #[clap(short, long, global = true, help = "Use the global Scoop context")]
    pub global: bool,

    #[clap(
        long,
        global = true,
        help = "Use the specified architecture, if the app and command support it",
        default_value_t = Architecture::ARCH
    )]
    pub arch: Architecture,

    #[clap(
        global = true,
        short = 'y',
        long,
        help = "Assume \"yes\" as answer to prompts"
    )]
    pub assume_yes: bool,
}

pub static COLOR_ENABLED: AtomicBool = AtomicBool::new(true);

#[cfg(feature = "contexts")]
impl TryFrom<&Args> for AnyContext {
    type Error = anyhow::Error;

    fn try_from(args: &Args) -> anyhow::Result<Self> {
        Ok(if args.global {
            AnyContext::Global(Global::new()?)
        } else {
            AnyContext::User(User::new()?)
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        contexts::{ScoopContext, User},
        packages::{self, CreateManifest, InstallManifest},
    };

    #[test]
    fn test_list_install_manifests() {
        let ctx = User::new().unwrap();
        let app_paths = ctx.installed_apps().unwrap();

        app_paths
            .into_iter()
            .filter_map(|path| {
                let path = packages::metadata::resolve_install_path(path.join("current"));
                let result = InstallManifest::from_path(path);

                match result {
                    Ok(v) => Some(v),
                    // These are really the only errors we care about
                    Err(packages::Error::ParsingManifest(name, err)) => panic!("{name}: {err}"),
                    Err(_) => None,
                }
            })
            .for_each(drop);
    }
}
