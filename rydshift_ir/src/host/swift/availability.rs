//! Since when each of Apple's platforms has something, by version.

use super::ApplePlatform;

/// A version of one of Apple's platforms: `26.0`.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug,
)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
}

impl Version {
    /// `26` or `26.0`.
    pub fn parse(text: &str) -> Option<Version> {
        let (major, minor) = text.split_once('.').unwrap_or((text, "0"));
        Some(Version {
            major: major.parse().ok()?,
            minor: minor.parse().ok()?,
        })
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}.{}", self.major, self.minor)
    }
}

/// Since when one platform has something.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Since {
    /// Since before the oldest version the runtime supports.
    Always,
    Version(Version),
    /// The platform does not have it.
    Never,
}

/// Since when each of Apple's platforms has something: a type, a member, or what a token proves.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Availability {
    pub macos: Since,
    pub ios: Since,
    pub catalyst: Since,
}

impl Availability {
    /// What every platform has always had.
    pub const ALWAYS: Availability = Availability {
        macos: Since::Always,
        ios: Since::Always,
        catalyst: Since::Always,
    };

    pub const fn on(self, platform: ApplePlatform) -> Since {
        match platform {
            ApplePlatform::Macos => self.macos,
            ApplePlatform::Ios => self.ios,
            ApplePlatform::Catalyst => self.catalyst,
        }
    }

    /// `macOS 26.0, iOS 26.0`, as an attribute writes it: each platform named has it since its
    /// version, and each not named does not have it.
    pub fn parse(text: &str) -> Option<Availability> {
        let mut availability = Availability {
            macos: Since::Never,
            ios: Since::Never,
            catalyst: Since::Never,
        };
        for part in text.split(',') {
            let (name, version) = part.trim().split_once(' ')?;
            let platform = ApplePlatform::ALL
                .iter()
                .copied()
                .find(|platform| platform.swift_name() == name)?;
            let since = Since::Version(Version::parse(version.trim())?);
            let slot = match platform {
                ApplePlatform::Macos => &mut availability.macos,
                ApplePlatform::Ios => &mut availability.ios,
                ApplePlatform::Catalyst => &mut availability.catalyst,
            };
            if *slot != Since::Never {
                return None;
            }
            *slot = since;
        }
        Some(availability)
    }

    /// Whether what this proves is there wherever what `other` needs is, and since then.
    pub fn covers(self, other: Availability) -> bool {
        ApplePlatform::ALL
            .iter()
            .all(|platform| match (self.on(*platform), other.on(*platform)) {
                (_, Since::Always | Since::Never) => true,
                (_, Since::Version(needed)) if needed <= platform.baseline() => true,
                (Since::Version(proved), Since::Version(needed)) => proved >= needed,
                (Since::Always | Since::Never, Since::Version(_)) => false,
            })
    }

    /// Whether something with this availability is newer, on some platform, than the oldest
    /// version the runtime supports, so that only a proof of it reaches it.
    pub fn needs_proof(self) -> bool {
        ApplePlatform::ALL.iter().any(|platform| {
            matches!(self.on(*platform), Since::Version(version) if version > platform.baseline())
        })
    }
}
