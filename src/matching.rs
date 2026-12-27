use std::{fmt::Display, str::FromStr};

use globset::{Glob, GlobBuilder, GlobMatcher};
use regex::Regex;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Failed to parse regex pattern: {0}")]
    RegexParse(#[from] regex::Error),
    #[error("Failed to parse glob pattern: {0}")]
    GlobParse(#[from] globset::Error),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, Clone)]
pub enum PatternMatcher {
    Regex(Regex),
    Glob(GlobMatcher),
}

#[allow(dead_code)]
impl PatternMatcher {
    pub fn parse_regex(pattern: impl AsRef<str>) -> Result<Self> {
        let regex = Regex::new(pattern.as_ref())?;
        Ok(PatternMatcher::Regex(regex))
    }

    pub fn parse_regex_with(
        prefix: Option<&str>,
        pattern: impl AsRef<str>,
        suffix: Option<&str>,
    ) -> Result<Self> {
        let mut full_pattern = String::with_capacity(
            prefix.map_or(0, str::len) + pattern.as_ref().len() + suffix.map_or(0, str::len),
        );

        if let Some(p) = prefix {
            full_pattern.push_str(p);
        }

        full_pattern.push_str(pattern.as_ref());

        if let Some(s) = suffix {
            full_pattern.push_str(s);
        }

        let regex = Regex::new(&full_pattern)?;
        Ok(PatternMatcher::Regex(regex))
    }

    pub fn parse_glob(pattern: impl AsRef<str>) -> Result<Self> {
        let glob = Glob::new(pattern.as_ref())?;
        Ok(PatternMatcher::Glob(glob.compile_matcher()))
    }

    pub fn parse_glob_with(
        prefix: Option<&str>,
        pattern: impl AsRef<str>,
        suffix: Option<&str>,
    ) -> Result<Self> {
        let mut full_pattern = String::with_capacity(
            prefix.map_or(0, str::len) + pattern.as_ref().len() + suffix.map_or(0, str::len),
        );

        if let Some(p) = prefix {
            full_pattern.push_str(p);
        }

        full_pattern.push_str(pattern.as_ref());

        if let Some(s) = suffix {
            full_pattern.push_str(s);
        }

        let glob = Glob::new(&full_pattern)?;
        Ok(PatternMatcher::Glob(glob.compile_matcher()))
    }

    #[must_use]
    pub fn is_match(&self, input: &str) -> bool {
        match self {
            PatternMatcher::Regex(regex) => regex.is_match(input),
            PatternMatcher::Glob(glob) => glob.is_match(input),
        }
    }

    #[must_use]
    pub fn case_sensitive(&self, value: bool) -> Self {
        match self {
            PatternMatcher::Regex(regex) => {
                let new_re = if value {
                    Regex::new(&format!("(?i){}", regex.as_str())).unwrap()
                } else {
                    Regex::new(regex.as_str().trim_start_matches("(?i)")).unwrap()
                };
                PatternMatcher::Regex(new_re)
            }
            PatternMatcher::Glob(glob_matcher) => {
                let new_glob = GlobBuilder::new(glob_matcher.glob().glob())
                    .case_insensitive(!value)
                    .build()
                    .unwrap();
                PatternMatcher::Glob(new_glob.compile_matcher())
            }
        }
    }
}

impl Display for PatternMatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PatternMatcher::Regex(regex) => std::fmt::Display::fmt(regex, f),
            PatternMatcher::Glob(glob) => std::fmt::Display::fmt(glob.glob(), f),
        }
    }
}

#[cfg(not(feature = "breaking"))]
impl FromStr for PatternMatcher {
    type Err = anyhow::Error;

    fn from_str(pattern: &str) -> Result<Self, Self::Err> {
        if let Ok(regex) = Self::parse_regex(pattern) {
            Ok(regex)
        } else if let Ok(glob) = Self::parse_glob(pattern) {
            Ok(glob)
        } else {
            Err(anyhow::anyhow!("Invalid pattern"))
        }
    }
}

#[cfg(feature = "breaking")]
impl FromStr for PatternMatcher {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(glob) = Self::parse_glob(s) {
            Ok(glob)
        } else if let Ok(regex) = Self::parse_regex(s) {
            Ok(regex)
        } else {
            Err(anyhow::anyhow!("Invalid pattern"))
        }
    }
}
