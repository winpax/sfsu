use std::{rc::Rc, str::FromStr};

use clap::Args;

use crate::{
    buckets::{self, Bucket},
    contexts::ScoopContext,
    matching::{Matcher, pattern},
};

pub type Result<T, E = Error> = std::result::Result<T, E>;

pub mod matcher {
    use crate::{buckets::Bucket, matching::Matcher};

    #[derive(Debug, Clone)]
    pub struct QueryMatcher {
        pub bucket: Option<Bucket>,
        pub matcher: Matcher,
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Missing query")]
    MissingQuery,
    #[error("{0}")]
    Buckets(#[from] buckets::Error),
    #[error("{0}")]
    Pattern(#[from] pattern::Error),
}

#[derive(Debug, Args, Clone)]
pub struct ArgsMatcher {
    #[clap(help = "The package(s) query")]
    query: Vec<QueryPattern>,

    #[clap(
        short,
        long,
        help = "Whether or not the pattern should match case-sensitively"
    )]
    pub case_sensitive: bool,
}

impl ArgsMatcher {
    pub fn get_matchers(&self, ctx: &impl ScoopContext) -> Result<Vec<matcher::QueryMatcher>> {
        self.query
            .iter()
            .map(|query| {
                let matcher = query.get_matcher()?.case_sensitive(self.case_sensitive);
                let bucket = query
                    .bucket
                    .as_ref()
                    .map(|bucket_name| Bucket::from_name(ctx, bucket_name))
                    .transpose()?;

                Ok(matcher::QueryMatcher { bucket, matcher })
            })
            .collect()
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

    pub fn get_buckets(&self, ctx: &impl ScoopContext) -> Result<Rc<[Bucket]>> {
        if let Some(ref bucket) = self.bucket {
            let bucket = Bucket::from_name(ctx, bucket)?;

            Ok(Rc::new([bucket]))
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
