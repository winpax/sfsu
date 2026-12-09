use alloc::string::{String, ToString};
use core::fmt;

#[cfg(feature = "traits")]
pub use crate::traits::truncate::Truncation;

#[derive(Debug)]
#[must_use]
/// A wrapper that truncates its contents when used.
///
/// This should be used through the [`fmt::Display`] trait,
/// in [`println!`] and other formatting circumstances
///
/// # Examples
///
/// ```rust
/// # use quork::truncate::Truncate;
/// let name = Truncate::new("Juliette Cordor", 8);
///
/// assert_eq!(name.to_string(), "Juliette")
/// ```
pub struct Truncate<T> {
    length: usize,
    data: T,
    suffix: Option<String>,
}

impl<T> Truncate<T> {
    /// Construct a new [`Truncate`] from the provided data and length
    pub fn new(data: T, length: usize) -> Self {
        Self {
            length,
            data,
            suffix: None,
        }
    }

    /// Add a suffix to the provided [`Truncate`], to print after the truncation
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use quork::truncate::Truncate;
    /// let mut name = Truncate::new("Juliette Cordor", 8).with_suffix("...");
    ///
    /// assert_eq!(name.to_string(), "Julie...")
    /// ```
    pub fn with_suffix(self, suffix: impl fmt::Display) -> Self {
        Self {
            suffix: Some(suffix.to_string()),
            ..self
        }
    }
}

impl<T: fmt::Display> fmt::Display for Truncate<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let truncated = &self
            .data
            .to_string()
            .chars()
            .take(if let Some(ref suffix) = self.suffix {
                // Account for length of suffix
                self.length - suffix.len()
            } else {
                self.length
            })
            .collect::<String>();

        truncated.fmt(f)?;

        if let Some(ref suffix) = self.suffix {
            suffix.fmt(f)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Truncate;

    #[test]
    fn test_with_suffix() {
        let suffixed = Truncate::new("Hello, World!", 8).with_suffix("...");

        assert_eq!("Hello...", suffixed.to_string());
    }

    #[test]
    fn test_with_padding() {
        let truncated = Truncate::new("Hello, World!", 5);

        let padded = format!("{truncated:<10}");

        assert_eq!("Hello     ", padded);
    }

    // This used to crash, this test exists to ensure that doesn't happen again
    #[test]
    fn test_longer_length_than_string() {
        let truncated = Truncate::new("Hey", 15);

        assert_eq!("Hey", truncated.to_string());
    }
}
