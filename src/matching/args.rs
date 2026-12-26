use std::{ops::Deref, str::FromStr};

use clap::Args;

use crate::{
    buckets::{self, Bucket},
    contexts::ScoopContext,
    matching::Matcher,
};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Missing query")]
    MissingQuery,
    #[error("{0}")]
    Buckets(#[from] buckets::Error),
}

#[derive(Debug, Args, Clone)]
pub struct ArgsMatcher {
    #[clap(help = "The package query")]
    pub query: QueryPattern,

    #[clap(
        short,
        long,
        help = "Whether or not the pattern should match case-sensitively"
    )]
    pub case_sensitive: bool,
}

impl Deref for ArgsMatcher {
    type Target = QueryPattern;

    fn deref(&self) -> &Self::Target {
        &self.query
    }
}

#[derive(Debug, Clone)]
pub struct QueryPattern {
    pub bucket: Option<String>,
    pub query: String,
}

impl QueryPattern {
    pub fn get_matcher(&self) -> super::pattern::Result<Matcher> {
        self.query.parse()
    }

    pub fn get_buckets(&self, ctx: &impl ScoopContext) -> Result<Vec<Bucket>> {
        if let Some(ref bucket) = self.bucket {
            let bucket = Bucket::from_name(ctx, bucket)?;

            Ok(vec![bucket])
        } else {
            Ok(Bucket::list_all(ctx)?)
        }
    }
}

impl FromStr for QueryPattern {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() || s.chars().all(char::is_whitespace) {
            return Err(Error::MissingQuery);
        }

        Ok(if let Some((bucket, pattern)) = s.split_once('/') {
            Self {
                bucket: Some(bucket.to_string()),
                query: pattern.to_string(),
            }
        } else {
            Self {
                bucket: None,
                query: s.to_string(),
            }
        })
    }
}
