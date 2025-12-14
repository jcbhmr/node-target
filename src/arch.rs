use core::str::FromStr;

use strum::{AsRefStr, EnumIs, IntoStaticStr};

#[derive(
    Debug, Copy, Clone, PartialEq, Eq, Hash, AsRefStr, strum::Display, EnumIs, IntoStaticStr,
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[strum(serialize_all = "lowercase")]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[non_exhaustive]
pub enum Arch {
    Arm,
    Arm64,
    Ia32,
    Loong64,
    Mips,
    Mipsel,
    Ppc64,
    Riscv64,
    S390,
    S390x,
    X64,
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

impl FromStr for Arch {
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
            "arm" => Arch::Arm,
            "arm64" => Arch::Arm64,
            "ia32" => Arch::Ia32,
            "loong64" => Arch::Loong64,
            "mips" => Arch::Mips,
            "mipsel" => Arch::Mipsel,
            "ppc64" => Arch::Ppc64,
            "riscv64" => Arch::Riscv64,
            "s390" => Arch::S390,
            "s390x" => Arch::S390x,
            "x64" => Arch::X64,
            _ => return Err(Self::Err::Unknown),
        })
    }
}
