//! Helpers to maintain parity between git2 and gitoxide during the transition

use std::fmt::Display;

use jiff::{
    Timestamp, ZonedDateTime,
    tz::{Offset, TimeZone},
};

#[derive(Clone, PartialEq, Eq)]
/// A wrapper around a git signature that supports git2 and gitoxide
pub enum Signature {
    /// A git2 signature
    Git2(git2::Signature<'static>),
    /// A gitoxide signature
    Gitoxide(gix::actor::Signature),
}

impl<'a> From<git2::Signature<'a>> for Signature {
    fn from(signature: git2::Signature<'a>) -> Self {
        Self::Git2(signature.to_owned())
    }
}

impl TryFrom<gix::actor::SignatureRef<'_>> for Signature {
    type Error = gix::Error;

    fn try_from(signature: gix::actor::SignatureRef<'_>) -> Result<Self, Self::Error> {
        Ok(Self::Gitoxide(signature.to_owned()?))
    }
}

impl From<gix::actor::Signature> for Signature {
    fn from(signature: gix::actor::Signature) -> Self {
        Self::Gitoxide(signature)
    }
}

impl Signature {
    /// Return a wrapper around the signature that can be formatted
    pub fn display(&self) -> SignatureDisplay<'_> {
        SignatureDisplay {
            sig: self,
            show_emails: false,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
#[must_use = "This is a display wrapper. It does nothing unless used in formatting"]
/// Display implementation for [`Signature`]
pub struct SignatureDisplay<'a> {
    sig: &'a Signature,
    show_emails: bool,
}

impl SignatureDisplay<'_> {
    /// Show the email address of the signature
    pub fn show_emails(mut self) -> Self {
        self.show_emails = true;
        self
    }
}

impl Display for SignatureDisplay<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self.sig {
            Signature::Git2(sig) => sig.name().map(std::string::ToString::to_string),
            Signature::Gitoxide(sig) => Ok(sig.name.to_string()),
        }
        .expect("name is always set");

        let email = match self.sig {
            Signature::Git2(sig) => sig.email().map(std::string::ToString::to_string),
            Signature::Gitoxide(sig) => Ok(sig.email.to_string()),
        };

        if self.show_emails
            && let Ok(email) = email
        {
            return write!(f, "{name} <{email}>");
        }

        write!(f, "{name}")
    }
}

/// A wrapper around a git signature that supports git2 and gitoxide
pub enum Time {
    /// A git2 time
    Git2(git2::Time),
    /// A gitoxide time
    Gitoxide(gix::date::Time),
}

impl From<git2::Time> for Time {
    fn from(time: git2::Time) -> Self {
        Self::Git2(time)
    }
}

impl From<gix::date::Time> for Time {
    fn from(time: gix::date::Time) -> Self {
        Self::Gitoxide(time)
    }
}

impl Time {
    /// Get the time as a datetime
    pub fn to_zoned_datetime(&self) -> Result<ZonedDateTime, jiff::Error> {
        match self {
            Time::Git2(time) => Ok({
                let timestamp = Timestamp::from_second(time.seconds())?;

                let offset_seconds = time.offset_minutes() * 60;
                timestamp.to_zoned_datetime(TimeZone::fixed(Offset::from_seconds(offset_seconds)?))
            }),
            Time::Gitoxide(time) => Ok(time.to_zoned_datetime()?),
        }
    }
}
