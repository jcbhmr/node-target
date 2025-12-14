#![no_std]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

mod arch;
mod endianness;
mod libc;
mod platform;

use core::{
    fmt::{self, Debug, Display, Formatter},
    str::FromStr,
};

pub use arch::{Arch, ParseError as ArchParseError};
pub use endianness::{Endianness, ParseError as EndiannessParseError};
pub use libc::{Libc, ParseError as LibcParseError};
pub use platform::{ParseError as PlatformParseError, Platform};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub struct Target {
    pub platform: Platform,
    pub arch: Arch,
    pub libc: Option<Libc>,
}

impl Target {
    pub fn new(platform: Platform, arch: Arch, libc: Option<Libc>) -> Self {
        Self {
            platform,
            arch,
            libc,
        }
    }

    pub fn with_libc(&self, libc: Libc) -> Self {
        Self {
            platform: self.platform,
            arch: self.arch,
            libc: Some(libc),
        }
    }

    pub fn endianness(&self) -> Endianness {
        match (self.platform, self.arch) {
            // "ppc64" is used for LE variant as well on "linux".
            (Platform::Linux, Arch::Ppc64) => Endianness::Little,
            (_, Arch::Arm) => Endianness::Little,
            (_, Arch::Arm64) => Endianness::Little,
            (_, Arch::Ia32) => Endianness::Little,
            (_, Arch::Loong64) => Endianness::Little,
            (_, Arch::Mips) => Endianness::Big,
            (_, Arch::Mipsel) => Endianness::Little,
            (_, Arch::Ppc64) => Endianness::Big,
            (_, Arch::Riscv64) => Endianness::Little,
            (_, Arch::S390) => Endianness::Big,
            (_, Arch::S390x) => Endianness::Big,
            (_, Arch::X64) => Endianness::Little,
        }
    }

    // https://github.com/nodejs/node/blob/main/BUILDING.md#platform-list
    pub const ALL: &[Self] = &[
        Target {
            platform: Platform::Linux,
            arch: Arch::X64,
            libc: Some(Libc::Glibc),
        },
        Target {
            platform: Platform::Linux,
            arch: Arch::X64,
            libc: Some(Libc::Musl),
        },
        Target {
            platform: Platform::Linux,
            arch: Arch::Ia32,
            libc: Some(Libc::Glibc),
        },
        Target {
            platform: Platform::Linux,
            arch: Arch::Arm64,
            libc: Some(Libc::Glibc),
        },
        Target {
            platform: Platform::Linux,
            arch: Arch::Arm,
            libc: Some(Libc::Glibc),
        },
        Target {
            platform: Platform::Linux,
            arch: Arch::Ppc64,
            libc: Some(Libc::Glibc),
        },
        Target {
            platform: Platform::Linux,
            arch: Arch::S390x,
            libc: Some(Libc::Glibc),
        },
        Target {
            platform: Platform::Linux,
            arch: Arch::Loong64,
            libc: Some(Libc::Glibc),
        },
        Target {
            platform: Platform::Win32,
            arch: Arch::X64,
            libc: None,
        },
        Target {
            platform: Platform::Win32,
            arch: Arch::Arm64,
            libc: None,
        },
        Target {
            platform: Platform::Darwin,
            arch: Arch::X64,
            libc: None,
        },
        Target {
            platform: Platform::Darwin,
            arch: Arch::Arm64,
            libc: None,
        },
        Target {
            platform: Platform::Sunos,
            arch: Arch::X64,
            libc: None,
        },
        Target {
            platform: Platform::Aix,
            arch: Arch::Ppc64,
            libc: None,
        },
        Target {
            platform: Platform::Freebsd,
            arch: Arch::X64,
            libc: None,
        },
        Target {
            platform: Platform::Openharmony,
            arch: Arch::Arm64,
            libc: None,
        },
    ];
}

impl Display for Target {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if let Some(libc) = &self.libc {
            write!(f, "{}-{}-{}", self.platform, self.arch, libc)
        } else {
            write!(f, "{}-{}", self.platform, self.arch)
        }
    }
}

#[derive(Debug, Copy, Clone, thiserror::Error, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ParseError {
    #[error("empty")]
    Empty,
    #[error("invalid char at {0}")]
    InvalidChar(usize),
    #[error("invalid format")]
    InvalidFormat,
    #[error("unknown platform")]
    UnknownPlatform,
    #[error("unknown arch")]
    UnknownArch,
    #[error("unknown libc")]
    UnknownLibc,
}

impl FromStr for Target {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(Self::Err::Empty);
        }
        let mut parts = s.split('-');
        let platform_str = parts.next().ok_or(Self::Err::InvalidFormat)?;
        let platform: Platform = platform_str.parse().map_err(|e| match e {
            PlatformParseError::Empty => Self::Err::InvalidFormat,
            PlatformParseError::InvalidChar(i) => Self::Err::InvalidChar(i),
            PlatformParseError::Unknown => Self::Err::UnknownPlatform,
        })?;
        let arch_str = parts.next().ok_or(Self::Err::InvalidFormat)?;
        let arch: Arch = arch_str.parse().map_err(|e| match e {
            ArchParseError::Empty => Self::Err::InvalidFormat,
            ArchParseError::InvalidChar(i) => Self::Err::InvalidChar(platform_str.len() + 1 + i),
            ArchParseError::Unknown => Self::Err::UnknownArch,
        })?;
        let libc_str = parts.next();
        let libc: Option<Libc> = libc_str
            .map(|libc_str| {
                libc_str.parse().map_err(|e| match e {
                    LibcParseError::Empty => Self::Err::InvalidFormat,
                    LibcParseError::InvalidChar(i) => {
                        Self::Err::InvalidChar(platform_str.len() + 1 + arch_str.len() + 1 + i)
                    }
                    LibcParseError::Unknown => Self::Err::UnknownLibc,
                })
            })
            .transpose()?;
        let mut parts = parts.peekable();
        if parts.peek().is_some() {
            return Err(Self::Err::InvalidFormat);
        }
        Ok(Target {
            platform,
            arch,
            libc,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_platform() {
        struct TestCase {
            input: &'static str,
            expected: Result<Target, ParseError>,
        }
        let table = [
            TestCase {
                input: "aix-x64",
                expected: Ok(Target {
                    platform: Platform::Aix,
                    arch: Arch::X64,
                    libc: None,
                }),
            },
            TestCase {
                input: "darwin-x64",
                expected: Ok(Target {
                    platform: Platform::Darwin,
                    arch: Arch::X64,
                    libc: None,
                }),
            },
            TestCase {
                input: "freebsd-x64",
                expected: Ok(Target {
                    platform: Platform::Freebsd,
                    arch: Arch::X64,
                    libc: None,
                }),
            },
            TestCase {
                input: "linux-x64",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::X64,
                    libc: None,
                }),
            },
            TestCase {
                input: "openbsd-x64",
                expected: Ok(Target {
                    platform: Platform::Openbsd,
                    arch: Arch::X64,
                    libc: None,
                }),
            },
            TestCase {
                input: "sunos-x64",
                expected: Ok(Target {
                    platform: Platform::Sunos,
                    arch: Arch::X64,
                    libc: None,
                }),
            },
            TestCase {
                input: "win32-x64",
                expected: Ok(Target {
                    platform: Platform::Win32,
                    arch: Arch::X64,
                    libc: None,
                }),
            },
            TestCase {
                input: "android-x64",
                expected: Ok(Target {
                    platform: Platform::Android,
                    arch: Arch::X64,
                    libc: None,
                }),
            },
        ];
        for case in table {
            let result = case.input.parse::<Target>();
            assert_eq!(result, case.expected, "input: {:?}", case.input);
        }
    }

    #[test]
    fn test_arch() {
        struct TestCase {
            input: &'static str,
            expected: Result<Target, ParseError>,
        }
        let table = [
            TestCase {
                input: "linux-arm",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::Arm,
                    libc: None,
                }),
            },
            TestCase {
                input: "linux-arm64",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::Arm64,
                    libc: None,
                }),
            },
            TestCase {
                input: "linux-ia32",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::Ia32,
                    libc: None,
                }),
            },
            TestCase {
                input: "linux-loong64",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::Loong64,
                    libc: None,
                }),
            },
            TestCase {
                input: "linux-mips",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::Mips,
                    libc: None,
                }),
            },
            TestCase {
                input: "linux-mipsel",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::Mipsel,
                    libc: None,
                }),
            },
            TestCase {
                input: "linux-ppc64",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::Ppc64,
                    libc: None,
                }),
            },
            TestCase {
                input: "linux-riscv64",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::Riscv64,
                    libc: None,
                }),
            },
            TestCase {
                input: "linux-s390",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::S390,
                    libc: None,
                }),
            },
            TestCase {
                input: "linux-s390x",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::S390x,
                    libc: None,
                }),
            },
            TestCase {
                input: "linux-x64",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::X64,
                    libc: None,
                }),
            },
        ];
        for case in table {
            let result = case.input.parse::<Target>();
            assert_eq!(result, case.expected, "input: {:?}", case.input);
        }
    }

    #[test]
    fn test_libc() {
        struct TestCase {
            input: &'static str,
            expected: Result<Target, ParseError>,
        }
        let table = [
            TestCase {
                input: "linux-x64",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::X64,
                    libc: None,
                }),
            },
            TestCase {
                input: "linux-x64-glibc",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::X64,
                    libc: Some(Libc::Glibc),
                }),
            },
            TestCase {
                input: "linux-x64-musl",
                expected: Ok(Target {
                    platform: Platform::Linux,
                    arch: Arch::X64,
                    libc: Some(Libc::Musl),
                }),
            },
        ];
        for case in table {
            let result = case.input.parse::<Target>();
            assert_eq!(result, case.expected, "input: {:?}", case.input);
        }
    }
}
