# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.19.0]

### Changed

- Updated missing error message for virustotal command
- Added request caching to virustotal command
- Added a new pattern matcher
  - In search this means that you can use multiple queries,
    each with an optional bucket, glob or regex pattern
    (i.e `sfsu search sfsu* extras/scoop-*`)

### Fixed
- New pattern matcher is also used in the cleanup command, which will allow for `sfsu cleanup *` to work properly 

## [1.18.4]

### Changed

- Added light theme to `sfsu cat` (Catppuccin Latte)
- Compile against native Windows tls

## [1.18.3]

### Fixed

- Release issues with build uploads
- Weird code borrowed from other display implementations used for VTable header lengths.
- Full support for any shim config package

### Changed

- Skip serialising `use_isolated_path`, `root_path` and `global_path` in Scoop if it is set to the default option.
- Full support for using globs in user facing commands.
  - Regex will still take precedent until v2
- Replaced `vt3` crate with custom async implementation
  - Should result in slightly lower overhead, and faster compile times due to less crates being included
- Replaced `bat` crate with direct use of `syntect` for syntax highlighting
  - Should result in a smaller binary and lower overhead in the `cat` command

## [1.18.2]

### Fixed

- Synchronous commands would have increased overhead due to using `async fn`
- Support new shim config format in development Scoop branch

### Changed

- Updated Rust to version 1.100.1

## [1.18.1]

### Fixed

- Arm64 architecture serialised with capital A instead of lowercase

### Changed

- Updated Rust version to 1.99.0

## [1.18.0]

### Changed

- Various dependency updates
- Add support for scoop-prefixed metadata names
  - Thanks @Locietta

## [1.17.4]

### Changed

- Use gix for fetch in pull
- Replace toml_edit with toml crate
- Update sprinkles library to 0.23.0
- Use gitoxide for fetching during bucket update
- Build with latest Rust v1.97.1

### Fixed

- Use install manifest write time instead of app directory write time
  for "last update" time if available
- Temporary fix for failed parsing of certain package names containing non-alphanumeric characters
  - Thanks @Locietta
- Temporary fix for update removing from and adding to config [#1123](https://github.com/winpax/sfsu/issues/1123)

## [1.17.2]

### Fixed

- `bucket update` command no longer attempts to update Scoop
- `update` command no longer discourages use
- cache commands not including non-package archive files
- cache commands not including all files by default due to regex error
- `cache rm` would by default remove all cache entries due to reused arguments from list
- fixed reverse alphabetical sorting in `cache`, `bucket list` and `outdated` commands
- updated `cache list` columns to align with new Scoop cache file names
- fixed `cache list` bug that would error when showing loose cache entries
- update rust version to `1.91`

## [1.17.1]

### Fixed

- Reverse ordering for `sfsu status` command.

## [1.17.0]

### Added

- Added `app cleanup` command for removing old versions and cache entries

### Changed

- Major refactor of `Structured` output struct
  - This includes an updated design for the output string
- Updated dependencies
- `app list` now sorts item in ascending order in line with scoop
- `app list` now sorts case-insensitive
- `app list` now sorts using unstable sorting
  (this may result in inconsistent results between invocations, and in comparison to scoop,
  in cases where there are two apps with equal sorting fields)
- `app list` now sorts `Unknown` source first
- `app list` now uses the `semver` crate for proper semantic version sorting

## [1.16.0] - 2025-19-01

### Fixes

- Fix match arms on disabled commands with certain feature flags

### Added

- Added config validations.
  - sfsu will now crash with an error message if `no_junction` is enabled.
- Added `app download --outdated` flag to download new versions of all outdated apps
- Returned logs in debug assertions going into current directory
- Warnings in search command for deprecated usage
- Support `json` flag in `search` command
- Warning to help message for `json` flag calling out that it only works for certain commands
- Progress reporting for `bucket add` command when not using `git` command

### Changed

- Removed `json` flag from `app download` command
- Download progress bars now show app name instead of url leaf
- Download hash checks now report to a progress bar rather than a print message for each
- Renamed `packages` parameter to `apps` in `app download` command (this should not affect usage at all)
- Logs will now go into `<PWD>/logs` if running with debug assertions
- `search` command no longer hides `[installed]` label if only searching for installed apps
- Removed `disable_git` flag from `bucket add` command
  - `bucket add` command now always uses gitoxide to clone the bucket
- `update` command renamed to `bucket update`

### Removed

- `sfsu_macros` crate

## [1.15.1] - 2025-18-01

- Update `sprinkles` to v0.20
- Update various other dependencies

## [1.15.0] - 2024-03-11

### Fixed

- Deprecation warning typo

### Added

- When passed no apps, the purge command will now offer to purge all uninstalled apps
- Purge command now has a dry run option

### Changed

- Minor performance improvements by removing `Cow` -> `String` conversion in `update` command
- Internal: Remove `Deref` from `Author`
- Updated dependencies
- Renamed `cache show` to `cache list` (alias to `show` added to avoid breaking change)
- Purge confirmation now shows both bucket and app name
- Purge command can now handle multiple apps
- Renamed `--verbose` to `--debug`
- `--verbose` flag help info changed to more accurately represent what it does
- Updated information does not show up by default in `app info` command as gathering the updated info is very slow
  - The user must pass `--verbose` to see the updated information
- Minor internal changes to `VTable` struct
- Change `app` subcommands hooks to use `app` subcommands

### Removed

- Short `-d` flags for debug and dry-run flags

## [1.14.0] - 2024-06-12

### Added

- Purge command for removing persist folders
- Added dependabot config
- `MinInfo` struct from sprinkles library
- MIT license option in addition to Apache-2.0 license
- More detailed sprinkles version in clap output
- Added sprinkles contributors to credits
- Enable `contexts` feature by default
- Logs are now moved to the new logging directory if any are found in the old location
- `app` command for managing apps

### Changed

- Moved sprinkles library to seperate repo
- Renamed sfsu-derive to sfsu-macros
- Updated sprinkles library
- Use Rust nightly toolchain
- Logs now go into `LocalAppData\sfsu\logs` instead of `<sfsu install folder>\logs`
- Run debug build on push and only run release build on release
- Internal: Do not make `wrappers` module public
- Moved `purge` command into `app` subcommand
- Internal: allow dead code in `Signature` impl (functions reserved for future use)
- Moved all app related commands into `app` subcommand, and added aliases in root command
- Internal: move command docs to structs for modularity
- Use spinner for manifest gen

### Removed

- `info-difftrees` feature flag
- Bot contributions from contributors list

### Fixed

- CI builds
- Re-run build.rs if executable manifest changes
- Remove redundant features of `bat` crate

For older version's changelogs, see the [releases](https://github.com/winpax/sfsu/releases) page.

[Unreleased]: https://github.com/winpax/sfsu/compare/v1.18.4...HEAD
[1.19.0]: https://github.com/winpax/sfsu/releases/tag/v1.19.0
[1.18.4]: https://github.com/winpax/sfsu/releases/tag/v1.18.4
[1.18.3]: https://github.com/winpax/sfsu/releases/tag/v1.18.3
[1.18.2]: https://github.com/winpax/sfsu/releases/tag/v1.18.2
[1.18.1]: https://github.com/winpax/sfsu/releases/tag/v1.18.1
[1.18.0]: https://github.com/winpax/sfsu/releases/tag/v1.18.0
[1.17.4]: https://github.com/winpax/sfsu/releases/tag/v1.17.4
[1.17.2]: https://github.com/winpax/sfsu/releases/tag/v1.17.2
[1.17.1]: https://github.com/winpax/sfsu/releases/tag/v1.17.1
[1.17.0]: https://github.com/winpax/sfsu/releases/tag/v1.17.0
[1.16.0]: https://github.com/winpax/sfsu/releases/tag/v1.16.0
[1.15.1]: https://github.com/winpax/sfsu/releases/tag/v1.15.1
[1.15.0]: https://github.com/winpax/sfsu/releases/tag/v1.15.0
[1.14.0]: https://github.com/winpax/sfsu/releases/tag/v1.14.0
