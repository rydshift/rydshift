//! The numbers an island takes for the names its C library and its `libc` crate share with the C
//! library of the target the program is compiled for: errors, the flags of files and descriptors,
//! the families, kinds, levels and options of sockets, the events of a poll and the failures of a
//! lookup. An island is a WASI program whose code reads the target's numbers, as the program it is
//! part of does; its C library hands WASI and the host WASI's at each call and takes them back.

mod names;

pub use names::LibcName;

/// How wide a name's value is in C.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CWidth {
    Int,
    Short,
}

impl CWidth {
    /// The bits a flag of this width may take: all but the sign's.
    const fn flag_bits(self) -> u32 {
        match self {
            CWidth::Int => 31,
            CWidth::Short => 15,
        }
    }
}

/// The names whose values are told apart from one another, as the values of one argument are.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Family {
    Errno,
    OpenFlag,
    FileCommand,
    DescriptorFlag,
    AtDirectory,
    AtFlag,
    PollEvent,
    SocketType,
    SocketFlag,
    Level,
    SocketOption,
    IpOption,
    Ipv6Option,
    TcpOption,
    Shutdown,
    MessageFlag,
    AddressFamily,
    AddressInfoError,
}

impl Family {
    /// Whether its names are bits that a value holds together, rather than one value each.
    pub const fn is_bits(self) -> bool {
        match self {
            Family::OpenFlag
            | Family::DescriptorFlag
            | Family::AtFlag
            | Family::PollEvent
            | Family::SocketFlag
            | Family::MessageFlag => true,
            Family::Errno
            | Family::FileCommand
            | Family::AtDirectory
            | Family::SocketType
            | Family::Level
            | Family::SocketOption
            | Family::IpOption
            | Family::Ipv6Option
            | Family::TcpOption
            | Family::Shutdown
            | Family::AddressFamily
            | Family::AddressInfoError => false,
        }
    }
}

/// The value the target the program is compiled for gives each name it has: what an island
/// compiled for it takes. Empty where the target is not unix's, whose island keeps WASI's.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct Numbering(Vec<(LibcName, i64)>);

impl Numbering {
    /// The numbering of the values `values` gives, each name once.
    pub fn of(values: impl IntoIterator<Item = (LibcName, i64)>) -> Self {
        let mut values: Vec<(LibcName, i64)> = values.into_iter().collect();
        values.sort_by_key(|(name, _)| *name);
        values.dedup_by_key(|(name, _)| *name);
        Self(values)
    }

    /// The value the target gives `name`, where it has the name.
    pub fn value(&self, name: LibcName) -> Option<i64> {
        self.0
            .binary_search_by_key(&name, |(held, _)| *held)
            .ok()
            .and_then(|index| self.0.get(index))
            .map(|(_, value)| *value)
    }

    /// Whether the island keeps WASI's numbering.
    pub fn is_wasi(&self) -> bool {
        self.0.is_empty()
    }

    /// The value the island gives each name, in `LibcName::ALL`'s order: the target's, or, for a
    /// name the target lacks, one no name of its family has on the target. A family the target
    /// has no name of keeps WASI's values, which are then no other's.
    pub fn island(&self) -> Vec<(LibcName, i64)> {
        if self.is_wasi() {
            return LibcName::ALL
                .iter()
                .map(|name| (*name, name.wasi()))
                .collect();
        }
        let mut taken: Vec<(Family, i64)> = LibcName::ALL
            .iter()
            .filter_map(|name| Some((name.family(), self.value(*name)?)))
            .collect();
        let mut island = Vec::new();
        for name in LibcName::ALL {
            let value = match self.value(*name) {
                Some(value) => value,
                None => {
                    let family = name.family();
                    let of_family = || {
                        taken
                            .iter()
                            .filter(move |(held, _)| *held == family)
                            .map(|(_, value)| *value)
                    };
                    let value = if of_family().next().is_none() {
                        name.wasi()
                    } else if family.is_bits() {
                        free_bit(of_family().fold(0, |union, value| union | value), *name)
                    } else {
                        free_value(of_family())
                    };
                    taken.push((family, value));
                    value
                }
            };
            island.push((*name, value));
        }
        island
    }
}

/// A flag of no bit `union` holds for `name`, which keeps WASI's 0 where WASI's flag is none.
fn free_bit(union: i64, name: LibcName) -> i64 {
    if name.wasi() == 0 {
        return 0;
    }
    (0..name.width().flag_bits())
        .filter_map(|bit| 1_i64.checked_shl(bit))
        .find(|flag| union & flag == 0)
        .unwrap_or(0)
}

/// A value none of `values` is: past the greatest, or, where they are none of them positive and
/// some negative, as the failures of a lookup are on Linux, below the least.
fn free_value(values: impl Iterator<Item = i64> + Clone) -> i64 {
    let negative = values.clone().any(|value| value < 0) && values.clone().all(|value| value <= 0);
    if negative {
        values.min().unwrap_or(0).saturating_sub(1)
    } else {
        values.max().unwrap_or(0).saturating_add(1)
    }
}

#[cfg(test)]
mod tests {
    use super::{Family, LibcName, Numbering};

    fn island_value(numbering: &Numbering, name: LibcName) -> Option<i64> {
        numbering
            .island()
            .into_iter()
            .find(|(held, _)| *held == name)
            .map(|(_, value)| value)
    }

    #[test]
    fn reads_the_value_of_each_name_once() {
        let numbering = Numbering::of([
            (LibcName::Enoent, 2),
            (LibcName::Eagain, 11),
            (LibcName::Enoent, 9),
        ]);
        assert_eq!(numbering.value(LibcName::Enoent), Some(2));
        assert_eq!(numbering.value(LibcName::Eagain), Some(11));
        assert_eq!(numbering.value(LibcName::AfInet), None);
        assert_eq!(LibcName::parse("O_NONBLOCK"), Some(LibcName::ONonblock));
        assert_eq!(LibcName::ONonblock.name(), "O_NONBLOCK");
        assert_eq!(LibcName::parse("O_NOTHING"), None);
    }

    #[test]
    fn a_target_of_no_numbering_keeps_wasi_s() {
        let numbering = Numbering::default();
        assert_eq!(island_value(&numbering, LibcName::Enoent), Some(44));
        assert_eq!(
            island_value(&numbering, LibcName::OWronly),
            Some(0x1000_0000)
        );
        assert_eq!(island_value(&numbering, LibcName::EaiSystem), Some(-11));
    }

    #[test]
    fn a_name_the_target_lacks_takes_a_value_no_other_of_its_family_has() {
        // Linux's open flags, which lack `O_EXEC` and `O_SEARCH`.
        let numbering = Numbering::of([
            (LibcName::Enoent, 2),
            (LibcName::Eagain, 11),
            (LibcName::ORdonly, 0),
            (LibcName::OWronly, 1),
            (LibcName::ORdwr, 2),
            (LibcName::OAccmode, 3),
            (LibcName::OCreat, 0o100),
            (LibcName::OExcl, 0o200),
            (LibcName::ONoctty, 0o400),
            (LibcName::OTrunc, 0o1000),
            (LibcName::OAppend, 0o2000),
            (LibcName::ONonblock, 0o4000),
            (LibcName::ODsync, 0o10000),
            (LibcName::ODirectory, 0o200_000),
            (LibcName::ONofollow, 0o400_000),
            (LibcName::OCloexec, 0o2_000_000),
            (LibcName::OSync, 0o4_010_000),
            (LibcName::ORsync, 0o4_010_000),
            (LibcName::EaiNoname, -2),
            (LibcName::EaiSystem, -11),
        ]);
        assert_eq!(island_value(&numbering, LibcName::Enoent), Some(2));
        let enotcapable = island_value(&numbering, LibcName::Enotcapable);
        let e2big = island_value(&numbering, LibcName::E2big);
        assert!(enotcapable.is_some_and(|value| value > 11));
        assert!(e2big.is_some_and(|value| value > 11));
        assert_ne!(enotcapable, e2big);
        assert_eq!(island_value(&numbering, LibcName::OExec), Some(4));
        assert_eq!(island_value(&numbering, LibcName::OSearch), Some(8));
        // WASI's flag of none stays none where the target lacks it.
        let sparse = Numbering::of([(LibcName::OWronly, 1)]);
        assert_eq!(island_value(&sparse, LibcName::OCloexec), Some(0));
        assert_eq!(island_value(&numbering, LibcName::EaiBadflags), Some(-12));
        // A family the target has no name of keeps WASI's values.
        assert_eq!(island_value(&numbering, LibcName::AfInet6), Some(2));
        assert!(LibcName::ALL.iter().all(
            |name| name.family() != Family::Errno || island_value(&numbering, *name).is_some()
        ));
    }
}
