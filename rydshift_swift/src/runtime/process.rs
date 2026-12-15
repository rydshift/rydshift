//! The runtime's descriptors and the witnesses of their traits (`fs/Descriptors.swift`,
//! `fs/DescriptorObjects.swift`, `process/ProcessDescriptors.swift`), and a command's iterators
//! (`process/ProcessCommandUnix.swift`).

use rydshift_ir::std_item::descriptors::DescriptorTrait;

/// A trait of descriptors whose object calls its method: the others take or make the value
/// itself, which an object cannot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum LentDescriptor {
    AsFd,
    AsRawFd,
    IsTerminal,
}

impl LentDescriptor {
    pub(crate) const fn of(trait_id: DescriptorTrait) -> Option<Self> {
        match trait_id {
            DescriptorTrait::AsFd => Some(Self::AsFd),
            DescriptorTrait::AsRawFd => Some(Self::AsRawFd),
            DescriptorTrait::IsTerminal => Some(Self::IsTerminal),
            DescriptorTrait::FromRawFd | DescriptorTrait::IntoRawFd => None,
        }
    }

    pub(crate) const fn trait_id(self) -> DescriptorTrait {
        match self {
            Self::AsFd => DescriptorTrait::AsFd,
            Self::AsRawFd => DescriptorTrait::AsRawFd,
            Self::IsTerminal => DescriptorTrait::IsTerminal,
        }
    }

    /// The member of its object that is the object's own impl.
    pub(crate) const fn witness_name(self) -> &'static str {
        match self {
            Self::AsFd => "AsFd",
            Self::AsRawFd => "AsRawFd",
            Self::IsTerminal => "IsTerminal",
        }
    }
}

/// A declaration of the runtime's of descriptors.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Descriptors {
    /// The impls of the standard library's, as members generic at what they are of.
    Impls,
    Witness(DescriptorTrait),
    Object(LentDescriptor),
}

impl Descriptors {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Impls => "Descriptors",
            Self::Witness(DescriptorTrait::AsFd) => "AsFdWitness",
            Self::Witness(DescriptorTrait::AsRawFd) => "AsRawFdWitness",
            Self::Witness(DescriptorTrait::FromRawFd) => "FromRawFdWitness",
            Self::Witness(DescriptorTrait::IntoRawFd) => "IntoRawFdWitness",
            Self::Witness(DescriptorTrait::IsTerminal) => "IsTerminalWitness",
            Self::Object(LentDescriptor::AsFd) => "DynAsFd",
            Self::Object(LentDescriptor::AsRawFd) => "DynAsRawFd",
            Self::Object(LentDescriptor::IsTerminal) => "DynIsTerminal",
        }
    }
}

/// `process::CommandArgs` and `process::CommandEnvs`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum CommandIterator {
    Args,
    Envs,
}

impl CommandIterator {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Args => "ProcessCommandArgs",
            Self::Envs => "ProcessCommandEnvs",
        }
    }
}
