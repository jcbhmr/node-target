use core::str::FromStr;

use alloc::string::String;
use strum::{AsRefStr, EnumIs, EnumIter, IntoStaticStr};

#[derive(
    Debug, Copy, Clone, PartialEq, Eq, Hash, AsRefStr, strum::Display, EnumIs, IntoStaticStr,
)]
#[non_exhaustive]
pub enum Libc {
    #[strum(serialize = "glibc")]
    Glibc,
    #[strum(serialize = "musl")]
    Musl,
}

#[derive(Debug, Copy, Clone, thiserror::Error, PartialEq, Eq, Hash)]
pub enum ParseError {
    #[error("empty")]
    Empty,
    #[error("invalid char at {0}")]
    InvalidChar(usize),
    #[error("unknown")]
    Unknown,
}

impl FromStr for Libc {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();
        if let Some(first_char) = chars.next() {
            if !matches!(first_char, 'a'..='z') {
                return Err(Self::Err::InvalidChar(0));
            }
            for (i, c) in chars.enumerate() {
                if !matches!(c, 'a'..='z' | '0'..='9' | '_') {
                    return Err(Self::Err::InvalidChar(1 + i));
                }
            }
        } else {
            return Err(Self::Err::Empty);
        }
        Ok(match s {
            "glibc" => Libc::Glibc,
            "musl" => Libc::Musl,
            _ => return Err(Self::Err::Unknown),
        })
    }
}
