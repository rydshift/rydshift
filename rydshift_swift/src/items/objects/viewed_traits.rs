//! The traits of the standard library's that the runtime has an object of, which a trait object of
//! the crate's views its supertraits as, and the associated type each names.

use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::descriptors::DescriptorTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::types::StdAssociatedType;

use crate::runtime::{Arithmetic, LentDescriptor, Viewed};

/// The runtime's witness that views an object as each trait of the standard library's a viewed
/// supertrait has an impl of.
const VIEWED: [(StdTrait, Viewed); 29] = [
    (StdTrait::Fmt(FmtTrait::Octal), Viewed::Octal),
    (StdTrait::Fmt(FmtTrait::LowerHex), Viewed::LowerHex),
    (StdTrait::Fmt(FmtTrait::UpperHex), Viewed::UpperHex),
    (StdTrait::Fmt(FmtTrait::Binary), Viewed::Binary),
    (StdTrait::Fmt(FmtTrait::LowerExp), Viewed::LowerExp),
    (StdTrait::Fmt(FmtTrait::UpperExp), Viewed::UpperExp),
    (StdTrait::Fmt(FmtTrait::Pointer), Viewed::Pointer),
    (StdTrait::PartialEq, Viewed::PartialEq),
    (StdTrait::PartialOrd, Viewed::PartialOrd),
    (StdTrait::View(ViewTrait::AsRef), Viewed::AsRef),
    (StdTrait::View(ViewTrait::Borrow), Viewed::Borrow),
    (StdTrait::View(ViewTrait::AsMut), Viewed::AsMut),
    (StdTrait::View(ViewTrait::BorrowMut), Viewed::BorrowMut),
    (StdTrait::Deref, Viewed::Deref),
    (StdTrait::DerefMut, Viewed::DerefMut),
    (StdTrait::ToString, Viewed::ToString),
    (StdTrait::Hasher, Viewed::Hasher),
    (StdTrait::BuildHasher, Viewed::BuildHasher),
    (StdTrait::IoWrite, Viewed::IoWrite),
    (StdTrait::IoRead, Viewed::IoRead),
    (StdTrait::BufRead, Viewed::IoBufRead),
    (StdTrait::Seek, Viewed::IoSeek),
    (StdTrait::FmtWrite, Viewed::FmtWrite),
    (StdTrait::Index, Viewed::Index),
    (StdTrait::IndexMut, Viewed::IndexMut),
    (StdTrait::Future, Viewed::Future),
    (
        StdTrait::Descriptor(DescriptorTrait::AsFd),
        Viewed::Descriptor(LentDescriptor::AsFd),
    ),
    (
        StdTrait::Descriptor(DescriptorTrait::AsRawFd),
        Viewed::Descriptor(LentDescriptor::AsRawFd),
    ),
    (
        StdTrait::Descriptor(DescriptorTrait::IsTerminal),
        Viewed::Descriptor(LentDescriptor::IsTerminal),
    ),
];

/// The associated type the runtime's object of a viewed supertrait names.
pub(super) fn viewed_member(trait_id: TraitId) -> Option<StdAssociatedType> {
    if let TraitId::Std(StdTrait::Deref | StdTrait::DerefMut) = trait_id {
        Some(StdAssociatedType::Target)
    } else if let TraitId::Std(StdTrait::Index | StdTrait::IndexMut | StdTrait::Future) = trait_id {
        Some(StdAssociatedType::Output)
    } else if trait_id == TraitId::Std(StdTrait::BuildHasher) {
        Some(StdAssociatedType::Hasher)
    } else {
        None
    }
}

/// The runtime's viewed witness of `asked`, where it has one.
pub(super) fn viewed_of(asked: StdTrait) -> Option<Viewed> {
    if let StdTrait::Assign(op) = asked {
        return Arithmetic::of(op).map(Viewed::Assign);
    }
    VIEWED
        .iter()
        .find(|(trait_id, _)| *trait_id == asked)
        .map(|(_, viewed)| *viewed)
}
