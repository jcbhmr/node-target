use core::str::FromStr;

use alloc::string::String;
use strum::{AsRefStr, EnumIs, EnumIter, IntoStaticStr};

#[derive(
    Debug, Copy, Clone, PartialEq, Eq, Hash, AsRefStr, strum::Display, EnumIs, IntoStaticStr,
)]
#[non_exhaustive]
pub enum Platform {
    #[strum(serialize = "aix")]
    Aix,
    #[strum(serialize = "darwin")]
    Darwin,
    #[strum(serialize = "freebsd")]
    Freebsd,
    #[strum(serialize = "linux")]
    Linux,
    #[strum(serialize = "openbsd")]
    Openbsd,
    #[strum(serialize = "sunos")]
    Sunos,
    #[strum(serialize = "win32")]
    Win32,
    #[strum(serialize = "android")]
    Android,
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

impl FromStr for Platform {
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
            "aix" => Platform::Aix,
            "darwin" => Platform::Darwin,
            "freebsd" => Platform::Freebsd,
            "linux" => Platform::Linux,
            "openbsd" => Platform::Openbsd,
            "sunos" => Platform::Sunos,
            "win32" => Platform::Win32,
            "android" => Platform::Android,
            _ => return Err(Self::Err::Unknown),
        })
    }
}
