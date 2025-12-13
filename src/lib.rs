#![no_std]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

mod arch;
mod libc;
mod platform;

use core::{
    fmt::{self, Debug, Display, Formatter},
    str::FromStr,
};

pub use arch::{Arch, ParseError as ArchParseError};
pub use libc::{Libc, ParseError as LibcParseError};
pub use platform::{ParseError as PlatformParseError, Platform};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Target {
    pub platform: Platform,
    pub arch: Arch,
    pub libc: Option<Libc>,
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
        let libc: Option<Libc> = if let Some(libc_str) = libc_str {
            Some(libc_str.parse().map_err(|e| match e {
                LibcParseError::Empty => Self::Err::InvalidFormat,
                LibcParseError::InvalidChar(i) => {
                    Self::Err::InvalidChar(platform_str.len() + 1 + arch_str.len() + 1 + i)
                }
                LibcParseError::Unknown => Self::Err::UnknownLibc,
            })?)
        } else {
            None
        };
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
