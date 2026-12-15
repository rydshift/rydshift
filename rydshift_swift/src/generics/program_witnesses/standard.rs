//! The runtime's witness of each trait of the standard library's a value of the program's held as
//! a function is read by.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::GenericArgument;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;

use super::super::programs::ProgramCallable;
use crate::runtime::{Arithmetic, ProgramName};
use crate::witnesses::Witnessed;

/// The runtime's witness of `proof`'s trait that gives what holds `program`'s value itself, where
/// `proof` is of the standard library's impl of `Borrow`, `BorrowMut`, `From` or `Into` of every
/// type at itself.
pub(super) fn itself(proof: &Proof, program: &ProgramCallable) -> Option<ProgramName> {
    if !matches!(proof.source, ProofSource::Standard | ProofSource::Builtin)
        || !matches!(proof.trait_ref.arguments.as_slice(), [GenericArgument::Type(argument)] if *argument == program.program)
    {
        return None;
    }
    match proof.trait_ref.trait_id {
        TraitId::Std(StdTrait::View(ViewTrait::Borrow)) => Some(ProgramName::BorrowSelf),
        TraitId::Std(StdTrait::View(ViewTrait::BorrowMut)) => Some(ProgramName::BorrowMutSelf),
        TraitId::Std(StdTrait::From) => Some(ProgramName::FromSelf),
        TraitId::Std(StdTrait::Into) => Some(ProgramName::IntoSelf),
        TraitId::Std(_) | TraitId::User(_) => None,
    }
}

/// The runtime's witness of `proof`'s trait that gathers values of `program`'s own type, where
/// `proof` is of `Sum`, `Product`, `FromIterator` or `Extend` of them.
pub(super) fn gathering_values(proof: &Proof, program: &ProgramCallable) -> Option<ProgramName> {
    if proof.trait_ref.types().next() != Some(&program.program) {
        return None;
    }
    match proof.trait_ref.trait_id {
        TraitId::Std(StdTrait::Sum) => Some(ProgramName::SumSelf),
        TraitId::Std(StdTrait::Product) => Some(ProgramName::ProductSelf),
        TraitId::Std(StdTrait::FromIterator) => Some(ProgramName::FromIteratorSelf),
        TraitId::Std(StdTrait::Extend) => Some(ProgramName::ExtendSelf),
        TraitId::Std(_) | TraitId::User(_) => None,
    }
}

/// The runtime's witness of `trait_id`, a trait of the standard library's, of a value of the
/// program's read through what holds it as a function: a reader, a writer, an iterator or a
/// hasher reads and changes the place it holds the value in, and an `Ord` calls the impl's own
/// `max`, `min` and `clamp`, which are the trait's where it writes none.
pub(crate) fn std_program_witness(trait_id: StdTrait) -> Option<ProgramName> {
    let forwarded = [
        (StdTrait::IoWrite, ProgramName::IoWrite),
        (StdTrait::IoRead, ProgramName::IoRead),
        (StdTrait::BufRead, ProgramName::IoBufRead),
        (StdTrait::Seek, ProgramName::IoSeek),
        (StdTrait::FmtWrite, ProgramName::FmtWrite),
        (StdTrait::BuildHasher, ProgramName::BuildHasher),
        (StdTrait::Iterator, ProgramName::Iterator),
        (
            StdTrait::DoubleEndedIterator,
            ProgramName::DoubleEndedIterator,
        ),
        (StdTrait::ExactSizeIterator, ProgramName::ExactSizeIterator),
        (StdTrait::IntoIterator, ProgramName::IntoIterator),
        (StdTrait::Extend, ProgramName::Extend),
        (StdTrait::Error, ProgramName::Error),
        (StdTrait::ToString, ProgramName::ToString),
        (StdTrait::Into, ProgramName::Into),
        (StdTrait::TryInto, ProgramName::TryInto),
        (StdTrait::Deref, ProgramName::Deref),
        (StdTrait::DerefMut, ProgramName::DerefMut),
        (StdTrait::Index, ProgramName::Index),
        (StdTrait::IndexMut, ProgramName::IndexMut),
        (StdTrait::SliceIndex, ProgramName::SliceIndex),
        (StdTrait::RangeBounds, ProgramName::RangeBounds),
        (StdTrait::Termination, ProgramName::Termination),
        (StdTrait::Any, ProgramName::Any),
        (StdTrait::Default, ProgramName::Default),
        (StdTrait::From, ProgramName::From),
        (StdTrait::TryFrom, ProgramName::TryFrom),
        (StdTrait::FromStr, ProgramName::FromStr),
        (StdTrait::FromIterator, ProgramName::FromIterator),
        (StdTrait::Sum, ProgramName::Sum),
        (StdTrait::Product, ProgramName::Product),
        (StdTrait::Future, ProgramName::Future),
        (StdTrait::ToOwned, ProgramName::ToOwnedSelf),
        (StdTrait::Try, ProgramName::Try),
        (StdTrait::FromResidual, ProgramName::FromResidual),
        (StdTrait::Residual, ProgramName::Residual),
    ];
    if let Some((_, name)) = forwarded.iter().find(|(known, _)| *known == trait_id) {
        return Some(*name);
    }
    if let StdTrait::Descriptor(descriptor) = trait_id {
        return Some(ProgramName::Descriptor(descriptor));
    }
    if let StdTrait::Binary(op) = trait_id {
        return Arithmetic::of(op).map(ProgramName::Operator);
    }
    if let StdTrait::Assign(op) = trait_id {
        return Arithmetic::of(op).map(ProgramName::Assign);
    }
    if let StdTrait::Unary(op) = trait_id {
        return Some(ProgramName::Unary(op));
    }
    if let StdTrait::View(view) = trait_id {
        return Some(match view {
            ViewTrait::AsRef => ProgramName::AsRef,
            ViewTrait::AsMut => ProgramName::AsMut,
            ViewTrait::Borrow => ProgramName::Borrow,
            ViewTrait::BorrowMut => ProgramName::BorrowMut,
        });
    }
    Some(match Witnessed::of(TraitId::Std(trait_id))? {
        Witnessed::Format(format) => match format {
            FmtTrait::Debug => ProgramName::Debug,
            FmtTrait::Display => ProgramName::Display,
            FmtTrait::Octal => ProgramName::Octal,
            FmtTrait::LowerHex => ProgramName::LowerHex,
            FmtTrait::UpperHex => ProgramName::UpperHex,
            FmtTrait::Binary => ProgramName::Binary,
            FmtTrait::LowerExp => ProgramName::LowerExp,
            FmtTrait::UpperExp => ProgramName::UpperExp,
            FmtTrait::Pointer => ProgramName::Pointer,
        },
        Witnessed::PartialEq => ProgramName::PartialEq,
        Witnessed::PartialOrd => ProgramName::PartialOrd,
        Witnessed::Ord => ProgramName::OrdOwn,
        Witnessed::Hash => ProgramName::Hash,
        Witnessed::Hasher => ProgramName::Hasher,
        Witnessed::Clone => ProgramName::Clone,
        Witnessed::Copy => ProgramName::Copy,
    })
}

/// The witness of `name`'s trait that takes the value's own type where the trait's argument is
/// it: gathering values of it, viewing it, and the standard library's impls of every type at
/// itself.
pub(crate) fn self_argument_variant(name: ProgramName) -> Option<ProgramName> {
    let variants = [
        (ProgramName::Sum, ProgramName::SumSelf),
        (ProgramName::Product, ProgramName::ProductSelf),
        (ProgramName::FromIterator, ProgramName::FromIteratorSelf),
        (ProgramName::Extend, ProgramName::ExtendSelf),
        (ProgramName::Borrow, ProgramName::BorrowSelf),
        (ProgramName::BorrowMut, ProgramName::BorrowMutSelf),
        (ProgramName::From, ProgramName::FromSelf),
        (ProgramName::Into, ProgramName::IntoSelf),
        (ProgramName::AsRef, ProgramName::AsRefSelf),
        (ProgramName::AsMut, ProgramName::AsMutSelf),
    ];
    variants
        .iter()
        .find(|(plain, _)| *plain == name)
        .map(|(_, variant)| *variant)
}
