#![no_std]
#[cfg(feature = "std")]
extern crate std;
extern crate alloc;

use core::{str::FromStr, fmt::{self, Display, Debug, Formatter}};
use alloc::vec::Vec;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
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
}

impl Display for Platform {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let s = match self {
            Platform::Aix => "aix",
            Platform::Darwin => "darwin",
            Platform::Freebsd => "freebsd",
            Platform::Linux => "linux",
            Platform::Openbsd => "openbsd",
            Platform::Sunos => "sunos",
            Platform::Win32 => "win32",
            Platform::Android => "android",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq, Hash)]
pub enum PlatformFromStrError {
    #[error("unknown")]
    Unknown,
}

impl FromStr for Platform {
    type Err = PlatformFromStrError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "aix" => Ok(Platform::Aix),
            "darwin" => Ok(Platform::Darwin),
            "freebsd" => Ok(Platform::Freebsd),
            "linux" => Ok(Platform::Linux),
            "openbsd" => Ok(Platform::Openbsd),
            "sunos" => Ok(Platform::Sunos),
            "win32" => Ok(Platform::Win32),
            "android" => Ok(Platform::Android),
            _ => Err(PlatformFromStrError::Unknown),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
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

impl Display for Arch {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let s = match self {
            Arch::Arm => "arm",
            Arch::Arm64 => "arm64",
            Arch::Ia32 => "ia32",
            Arch::Loong64 => "loong64",
            Arch::Mips => "mips",
            Arch::Mipsel => "mipsel",
            Arch::Ppc64 => "ppc64",
            Arch::Riscv64 => "riscv64",
            Arch::S390 => "s390",
            Arch::S390x => "s390x",
            Arch::X64 => "x64",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq, Hash)]
pub enum ArchFromStrError {
    #[error("unknown")]
    Unknown,
}

impl FromStr for Arch {
    type Err = ArchFromStrError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "arm" => Ok(Arch::Arm),
            "arm64" => Ok(Arch::Arm64),
            "ia32" => Ok(Arch::Ia32),
            "loong64" => Ok(Arch::Loong64),
            "mips" => Ok(Arch::Mips),
            "mipsel" => Ok(Arch::Mipsel),
            "ppc64" => Ok(Arch::Ppc64),
            "riscv64" => Ok(Arch::Riscv64),
            "s390" => Ok(Arch::S390),
            "s390x" => Ok(Arch::S390x),
            "x64" => Ok(Arch::X64),
            _ => Err(ArchFromStrError::Unknown),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, derive_more::Display)]
#[non_exhaustive]
pub enum Libc {
    None,
    Glibc,
    Musl,
}

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq, Hash)]
pub enum LibcFromStrError {
    #[error("unknown")]
    Unknown,
}

impl FromStr for Libc {
    type Err = LibcFromStrError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "glibc" => Ok(Libc::Glibc),
            "musl" => Ok(Libc::Musl),
            _ => Err(LibcFromStrError::Unknown),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Target {
    pub platform: Platform,
    pub arch: Arch,
    pub libc: Libc,
}

impl Display for Target {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.platform == Platform::Linux && self.libc != Libc::None {
            write!(f, "{}-{}-{}", self.platform, self.arch, self.libc)
        } else {
            write!(f, "{}-{}", self.platform, self.arch)
        }
    }
}

impl Target {
    pub const ALL: &'static [Target] = &[
        // https://nodejs.org/download/release/
        Target { platform: Platform::Aix, arch: Arch::Ppc64, libc: Libc::Glibc },
        Target { platform: Platform::Darwin, arch: Arch::Arm64, libc: Libc::None },
        Target { platform: Platform::Darwin, arch: Arch::X64, libc: Libc::None },
        Target { platform: Platform::Linux, arch: Arch::Arm64, libc: Libc::Glibc },
        Target { platform: Platform::Linux, arch: Arch::Ppc64, libc: Libc::Glibc },
        Target { platform: Platform::Linux, arch: Arch::S390x, libc: Libc::Glibc },
        Target { platform: Platform::Linux, arch: Arch::X64, libc: Libc::Glibc },
        Target { platform: Platform::Win32, arch: Arch::Arm64, libc: Libc::None },
        Target { platform: Platform::Win32, arch: Arch::X64, libc: Libc::None },
        // https://unofficial-builds.nodejs.org/download/release/
        Target { platform: Platform::Linux, arch: Arch::Arm64, libc: Libc::Musl },
        Target { platform: Platform::Linux, arch: Arch::Loong64, libc: Libc::Glibc },
        Target { platform: Platform::Linux, arch: Arch::X64, libc: Libc::Musl },
    ];

    pub fn find(input: &str) -> Option<&'static Target> {
        let target: Target = input.parse().ok()?;
        Self::ALL.iter().find(|t| *t == &target)
    }
}

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq, Hash)]
pub enum TargetFromStrError {
    #[error("too few parts")]
    TooFewParts,
    #[error("too many parts")]
    TooManyParts,
    #[error("platform parse error: {0}")]
    Platform(#[from] PlatformFromStrError),
    #[error("arch parse error: {0}")]
    Arch(#[from] ArchFromStrError),
    #[error("libc parse error: {0}")]
    Libc(#[from] LibcFromStrError),
}

impl FromStr for Target {
    type Err = TargetFromStrError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<_> = s.split('-').collect();
        Ok(match &parts[..] {
            [] | [_] => return Err(TargetFromStrError::TooFewParts),
            [platform, arch] => {
                let platform = platform.parse()?;
                let arch = arch.parse()?;
                let libc = if platform == Platform::Linux {
                    Libc::Glibc
                } else {
                    Libc::None
                };
                Target {
                    platform,
                    arch,
                    libc,
                }
            }
            [platform, arch, libc] => {
                let platform = platform.parse()?;
                let arch = arch.parse()?;
                let libc = libc.parse()?;
                Target {
                    platform,
                    arch,
                    libc,
                }
            }
            _ => return Err(TargetFromStrError::TooManyParts),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_table() {
        let table = [
            (
                "win32-x64",
                Target {
                    platform: Platform::Win32,
                    arch: Arch::X64,
                    libc: Libc::None,
                },
            ),
            (
                "win32-arm64",
                Target {
                    platform: Platform::Win32,
                    arch: Arch::Arm64,
                    libc: Libc::None,
                },
            ),
            (
                "linux-x64-glibc",
                Target {
                    platform: Platform::Linux,
                    arch: Arch::X64,
                    libc: Libc::Glibc,
                },
            ),
            (
                "linux-x64-musl",
                Target {
                    platform: Platform::Linux,
                    arch: Arch::X64,
                    libc: Libc::Musl,
                },
            ),
            (
                "linux-arm64-glibc",
                Target {
                    platform: Platform::Linux,
                    arch: Arch::Arm64,
                    libc: Libc::Glibc,
                },
            ),
            (
                "linux-arm64-musl",
                Target {
                    platform: Platform::Linux,
                    arch: Arch::Arm64,
                    libc: Libc::Musl,
                },
            ),
            (
                "linux-x64",
                Target {
                    platform: Platform::Linux,
                    arch: Arch::X64,
                    libc: Libc::Glibc,
                },
            ),
            (
                "darwin-x64",
                Target {
                    platform: Platform::Darwin,
                    arch: Arch::X64,
                    libc: Libc::None,
                },
            ),
            (
                "darwin-arm64",
                Target {
                    platform: Platform::Darwin,
                    arch: Arch::Arm64,
                    libc: Libc::None,
                },
            ),
        ];
        for (input, expected) in table.iter() {
            let actual: Target = input
                .parse()
                .unwrap_or_else(|e| panic!("failed to parse {:?}: {}", input, e));
            assert_eq!(&actual, expected);

            let found = Target::find(input).unwrap_or_else(|| {
                panic!("failed to find target {:?} in Target::ALL", input)
            });
            assert_eq!(found, expected);
        }
    }
}
