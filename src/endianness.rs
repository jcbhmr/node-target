use core::str::FromStr;

use cfg_if::cfg_if;
use strum::{AsRefStr, EnumIs, IntoStaticStr};

#[derive(
    Debug, Copy, Clone, PartialEq, Eq, Hash, AsRefStr, strum::Display, EnumIs, IntoStaticStr,
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Endianness {
    #[strum(serialize = "LE")]
    Little,
    #[strum(serialize = "BE")]
    Big,
}

#[derive(Debug, Copy, Clone, thiserror::Error, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ParseError {
    #[error("empty")]
    Empty,
    #[error("invalid char at {0}")]
    InvalidChar(usize),
    #[error("unknown")]
    Unknown,
}

impl FromStr for Endianness {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(Self::Err::Empty);
        }
        for (i, c) in s.chars().enumerate() {
            if !c.is_ascii_alphabetic() {
                return Err(Self::Err::InvalidChar(i));
            }
        }
        Ok(match s {
            "LE" => Endianness::Little,
            "BE" => Endianness::Big,
            _ => return Err(Self::Err::Unknown),
        })
    }
}

cfg_if! {
    if #[cfg(feature = "platforms")] {
        impl From<Endianness> for platforms::Endian {
            fn from(value: Endianness) -> Self {
                match value {
                    Endianness::Big => Self::Big,
                    Endianness::Little => Self::Little,
                }
            }
        }
        impl From<platforms::Endian> for Endianness {
            fn from(value: platforms::Endian) -> Self {
                match value {
                    platforms::Endian::Big => Self::Big,
                    platforms::Endian::Little => Self::Little,
                    // platforms::Endian is marked #[non_exhaustive]. We treat it as exhaustive here.
                    _ => panic!("missing match arm: {:?} not covered", value),
                }
            }
        }
    }
}

cfg_if! {
    if #[cfg(feature = "target-lexicon")] {
        impl From<Endianness> for target_lexicon::Endianness {
            fn from(value: Endianness) -> Self {
                match value {
                    Endianness::Big => Self::Big,
                    Endianness::Little => Self::Little,
                }
            }
        }
        impl From<target_lexicon::Endianness> for Endianness {
            fn from(value: target_lexicon::Endianness) -> Self {
                match value {
                    target_lexicon::Endianness::Big => Self::Big,
                    target_lexicon::Endianness::Little => Self::Little,
                }
            }
        }
    }
}
