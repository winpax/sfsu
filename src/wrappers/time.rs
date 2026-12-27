//! Nicer ways to display times

use std::{
    fmt::{Debug, Display},
    time::SystemTime,
};

use derive_more::{AsMut, AsRef, Deref, DerefMut};
use jiff::{Timestamp, ZonedDateTime, tz::TimeZone};
use serde::Serialize;

use super::serialize::SerializeDisplay;

#[derive(Debug, Clone, AsRef, AsMut, Deref, DerefMut)]
/// A nicer way to display times
pub struct NicerTime(ZonedDateTime);

impl From<SystemTime> for NicerTime {
    fn from(time: SystemTime) -> Self {
        Self(
            Timestamp::try_from(time)
                .map(|ts| ts.to_zoned_datetime(TimeZone::system()))
                .expect("time to have not gone backwards"),
        )
    }
}

impl From<ZonedDateTime> for NicerTime {
    fn from(time: ZonedDateTime) -> Self {
        Self(time)
    }
}

impl Display for NicerTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(
            &self
                .0
                .with_time_zone(TimeZone::system())
                .strftime("%Y-%m-%d %H:%M:%S"),
            f,
        )
    }
}

impl Serialize for NicerTime {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        SerializeDisplay::from(self).serialize(serializer)
    }
}
