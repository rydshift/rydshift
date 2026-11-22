//! The functions of the runtime's `Iter` namespace that make the record of `Default` of a standard
//! iterator.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IterDefault {
    Chain,
    Cloned,
    Copied,
    CrossedEnumerate,
    Deque,
    Enumerate,
    EnumerateWide,
    Flatten,
    FlattenInto,
    Fuse,
    FuseFused,
    IntoKeys,
    IntoValues,
    List,
    Listed,
    Ranged,
    RepeatN,
    Rev,
}

impl IterDefault {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Chain => "defaultChain",
            Self::Cloned => "defaultCloned",
            Self::Copied => "defaultCopied",
            Self::CrossedEnumerate => "defaultCrossedEnumerate",
            Self::Deque => "defaultDeque",
            Self::Enumerate => "defaultEnumerate",
            Self::EnumerateWide => "defaultEnumerateWide",
            Self::Flatten => "defaultFlatten",
            Self::FlattenInto => "defaultFlattenInto",
            Self::Fuse => "defaultFuse",
            Self::FuseFused => "defaultFuseFused",
            Self::IntoKeys => "defaultIntoKeys",
            Self::IntoValues => "defaultIntoValues",
            Self::List => "defaultList",
            Self::Listed => "defaultListed",
            Self::Ranged => "defaultRanged",
            Self::RepeatN => "defaultRepeatN",
            Self::Rev => "defaultRev",
        }
    }
}
