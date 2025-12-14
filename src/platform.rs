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
pub enum Platform {
    Aix,
    Darwin,
    Freebsd,
    Linux,
    Openbsd,
    Sunos,
    Win32,
    Android,
    Openharmony,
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
            "openharmony" => Platform::Openharmony,
            _ => return Err(Self::Err::Unknown),
        })
    }
}

cfg_if! {
    if #[cfg(feature = "platforms")] {
        #[derive(Debug, Copy, Clone, thiserror::Error, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[non_exhaustive]
        pub enum ToPlatformsError {
            #[error("imprecise")]
            Imprecise,
            #[error("unknown")]
            Unknown,
        }

        impl TryFrom<Platform> for platforms::OS {
            type Error = ToPlatformsError;
            fn try_from(value: Platform) -> Result<Self, Self::Error> {
                match value {
                    Platform::Aix => Ok(Self::Aix),
                    Platform::Android => Ok(Self::Android),
                    Platform::Darwin => Err(Self::Error::Imprecise),
                    Platform::Freebsd => Ok(Self::FreeBSD),
                    Platform::Linux => Ok(Self::Linux),
                    Platform::Openbsd => Ok(Self::OpenBSD),
                    Platform::Openharmony => Err(Self::Error::Unknown),
                    Platform::Sunos => Err(Self::Error::Imprecise),
                    Platform::Win32 => Ok(Self::Windows),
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

        impl TryFrom<platforms::OS> for Platform {
            type Error = FromPlatformsError;
            fn try_from(value: platforms::OS) -> Result<Self, Self::Error> {
                match value {
                    platforms::OS::Aix => Ok(Self::Aix),
                    platforms::OS::Android => Ok(Self::Android),
                    platforms::OS::iOS | platforms::OS::TvOS | platforms::OS::MacOS | platforms::OS::WatchOS | platforms::OS::VisionOS => Ok(Self::Darwin),
                    platforms::OS::FreeBSD => Ok(Self::Freebsd),
                    platforms::OS::Linux => Ok(Self::Linux),
                    platforms::OS::OpenBSD => Ok(Self::Openbsd),
                    platforms::OS::Solaris => Ok(Self::Sunos),
                    platforms::OS::Windows | platforms::OS::Cygwin => Ok(Self::Win32),
                    _ => Err(Self::Error::Unknown),
                }
            }
        }
    }
}

cfg_if! {
    if #[cfg(feature = "target-lexicon")] {
        #[derive(Debug, Copy, Clone, thiserror::Error, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[non_exhaustive]
        pub enum ToTargetLexiconError {
            #[error("imprecise")]
            Imprecise,
            #[error("unknown")]
            Unknown,
        }

        impl TryFrom<Platform> for target_lexicon::OperatingSystem {
            type Error = ToTargetLexiconError;
            fn try_from(value: Platform) -> Result<Self, Self::Error> {
                match value {
                    Platform::Aix => Ok(Self::Aix),
                    Platform::Android => Err(Self::Error::Unknown),
                    Platform::Darwin => Err(Self::Error::Imprecise),
                    Platform::Freebsd => Ok(Self::Freebsd),
                    Platform::Linux => Ok(Self::Linux),
                    Platform::Openbsd => Ok(Self::Openbsd),
                    Platform::Openharmony => Err(Self::Error::Unknown),
                    Platform::Sunos => Err(Self::Error::Imprecise),
                    Platform::Win32 => Ok(Self::Windows),
                }
            }
        }

        #[derive(Debug, Copy, Clone, thiserror::Error, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[non_exhaustive]
        pub enum FromTargetLexiconError {
            #[error("unknown")]
            Unknown,
        }

        impl TryFrom<target_lexicon::OperatingSystem> for Platform {
            type Error = FromTargetLexiconError;
            fn try_from(value: target_lexicon::OperatingSystem) -> Result<Self, Self::Error> {
                match value {
                    target_lexicon::OperatingSystem::Aix => Ok(Self::Aix),
                    os if os.is_like_darwin() => Ok(Self::Darwin),
                    target_lexicon::OperatingSystem::Freebsd => Ok(Self::Freebsd),
                    target_lexicon::OperatingSystem::Linux => Ok(Self::Linux),
                    target_lexicon::OperatingSystem::Openbsd => Ok(Self::Openbsd),
                    target_lexicon::OperatingSystem::Solaris => Ok(Self::Sunos),
                    target_lexicon::OperatingSystem::Windows | target_lexicon::OperatingSystem::Cygwin => Ok(Self::Win32),
                    _ => Err(Self::Error::Unknown),
                }
            }
        }
    }
}
