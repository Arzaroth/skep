use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Bytes(pub u64);

impl Bytes {
    pub const fn kib(count: u64) -> Self {
        Self(count.saturating_mul(1 << 10))
    }

    pub const fn mib(count: u64) -> Self {
        Self(count.saturating_mul(1 << 20))
    }

    pub const fn gib(count: u64) -> Self {
        Self(count.saturating_mul(1 << 30))
    }

    pub const fn plus(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }

    pub const fn minus(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }

    pub fn as_option(self) -> String {
        [(1u64 << 30, "G"), (1 << 20, "M"), (1 << 10, "K")]
            .into_iter()
            .find(|(unit, _)| self.0 >= *unit && self.0.is_multiple_of(*unit))
            .map_or_else(
                || format!("{}K", self.0.div_ceil(1 << 10)),
                |(unit, name)| format!("{}{name}", self.0 / unit),
            )
    }
}

impl fmt::Display for Bytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (unit, name) = [(1u64 << 40, "TiB"), (1 << 30, "GiB"), (1 << 20, "MiB")]
            .into_iter()
            .find(|(unit, _)| self.0 >= *unit)
            .unwrap_or((1 << 10, "KiB"));
        let text = format!("{:.1}", self.0 as f64 / unit as f64);
        write!(f, "{} {name}", text.trim_end_matches(".0"))
    }
}

impl FromStr for Bytes {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let refuse = || format!("`{text}` is not a size, write it like 512M, 8G or 1.5T");
        let split = text
            .find(|c: char| c.is_ascii_alphabetic())
            .ok_or_else(refuse)?;
        let (number, unit) = text.split_at(split);
        let number = number.trim();
        if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit() || c == '.') {
            return Err(refuse());
        }
        let unit = match unit.to_ascii_lowercase().as_str() {
            "k" | "kib" => 1u64 << 10,
            "m" | "mib" => 1 << 20,
            "g" | "gib" => 1 << 30,
            "t" | "tib" => 1 << 40,
            _ => return Err(refuse()),
        };
        let count: f64 = number.parse().map_err(|_| refuse())?;
        Ok(Self((count * unit as f64).ceil() as u64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sizes_in_binary_units() {
        assert_eq!("8G".parse(), Ok(Bytes::gib(8)));
        assert_eq!("512 MiB".parse(), Ok(Bytes::mib(512)));
        assert_eq!("1.5t".parse(), Ok(Bytes::gib(1536)));
        assert_eq!("4k".parse(), Ok(Bytes::kib(4)));
    }

    #[test]
    fn refuses_what_could_be_misread() {
        for text in ["8", "", "G", "-1G", "8GB", "1.2.3G", "8 G G", "infG"] {
            assert!(text.parse::<Bytes>().is_err(), "{text}");
        }
    }

    #[test]
    fn prints_the_largest_unit_that_fits() {
        assert_eq!(Bytes::gib(8).to_string(), "8 GiB");
        assert_eq!(Bytes::mib(2867).to_string(), "2.8 GiB");
        assert_eq!(Bytes::gib(2048).to_string(), "2 TiB");
        assert_eq!(Bytes::mib(543).to_string(), "543 MiB");
        assert_eq!(Bytes(0).to_string(), "0 KiB");
    }

    #[test]
    fn stays_at_the_maximum_instead_of_wrapping() {
        assert_eq!(Bytes::gib(u64::MAX), Bytes(u64::MAX));
        assert_eq!(Bytes(u64::MAX).plus(Bytes(1)), Bytes(u64::MAX));
    }
}
