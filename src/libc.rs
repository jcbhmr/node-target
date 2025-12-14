use core::str::FromStr;

use cfg_if::cfg_if;
use strum::{AsRefStr, EnumIs, IntoStaticStr};

#[derive(
    Debug, Copy, Clone, PartialEq, Eq, Hash, AsRefStr, strum::Display, EnumIs, IntoStaticStr,
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[strum(serialize_all = "lowercase")]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[non_exhaustive]
pub enum Libc {
    Glibc,
    Musl,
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

cfg_if! {
    if #[cfg(feature = "platforms")] {
        impl From<Libc> for platforms::Env {
            fn from(value: Libc) -> Self {
                match value {
                    Libc::Glibc => Self::Gnu,
                    Libc::Musl => Self::Musl,
                }
            }
        }

        #[derive(Debug, Copy, Clone, thiserror::Error, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[non_exhaustive]
        pub enum FromPlatformsError {
            #[error("unknown")]
            Unknown,
        }

        impl TryFrom<platforms::Env> for Libc {
            type Error = FromPlatformsError;
            fn try_from(value: platforms::Env) -> Result<Self, Self::Error> {
                match value {
                    platforms::Env::Gnu => Ok(Self::Glibc),
                    platforms::Env::Musl => Ok(Self::Musl),
                    _ => Err(Self::Error::Unknown),
                }
            }
        }
    }
}
