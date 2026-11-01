//! The conversions between a `NonZero` and the integer it holds, which a back end holds the
//! `NonZero` as: `From` and `Into` give the integer as it is, and `TryFrom` and `TryInto` check
//! that it is not zero.

use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rydshift_ir::call::StdTraitMethodName;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::non_zero::NonZeroFunction;

use super::super::body::BodyResolver;
use super::super::paths::std_path;

/// Which way a conversion goes between the trait's `Self` and its argument.
enum Direction {
    /// `From` and `TryFrom`: from the argument to `Self`.
    IntoSelf,
    /// `Into` and `TryInto`: from `Self` to the argument.
    OutOfSelf,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The function of `NonZero` a call of `method` at `generic_args` is, where it converts
    /// between a `NonZero` and the integer it holds.
    pub(super) fn non_zero_conversion(
        &self,
        method: StdTraitMethodName,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<NonZeroFunction> {
        let (direction, checked) = match method {
            StdTraitMethodName::From => (Direction::IntoSelf, false),
            StdTraitMethodName::TryFrom => (Direction::IntoSelf, true),
            StdTraitMethodName::Into => (Direction::OutOfSelf, false),
            StdTraitMethodName::TryInto => (Direction::OutOfSelf, true),
            StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::IndexMut
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::Index
            | StdTraitMethodName::Hash
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::RangeBounds(_) => return None,
        };
        let mut types = generic_args.types();
        let (implementer, argument) = (types.next()?, types.next()?);
        let (source, target) = match direction {
            Direction::IntoSelf => (argument, implementer),
            Direction::OutOfSelf => (implementer, argument),
        };
        if checked {
            (self.non_zero_integer(target) == Some(source)).then_some(NonZeroFunction::TryFrom)
        } else {
            (self.non_zero_integer(source) == Some(target)).then_some(NonZeroFunction::Get)
        }
    }

    /// The integer `ty` holds, where it is a `NonZero` of one.
    fn non_zero_integer(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let TyKind::Adt(adt, arguments) = ty.kind() else {
            return None;
        };
        if StdType::parse(&std_path(self.resolver.tcx, adt.did())) != Some(StdType::NonZero) {
            return None;
        }
        arguments.types().next().filter(|held| held.is_integral())
    }
}
