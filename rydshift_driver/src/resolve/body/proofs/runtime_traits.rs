//! The traits a proof of which the program holds at run time.

use rustc_hir::def_id::DefId;
use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::StdTrait;

use super::ProofCx;
use crate::resolve::paths::std_path;

impl ProofCx<'_, '_> {
    pub(super) fn runtime_trait(&self, trait_id: DefId) -> bool {
        let path = std_path(self.resolver.tcx, trait_id);
        matches!(
            StdTrait::parse(&path),
            Some(
                StdTrait::Fmt(_)
                    | StdTrait::Copy
                    | StdTrait::Clone
                    | StdTrait::PartialEq
                    | StdTrait::PartialOrd
                    | StdTrait::Ord
                    | StdTrait::Hash
                    | StdTrait::Hasher
                    | StdTrait::FmtWrite
                    | StdTrait::IoWrite
                    | StdTrait::IoRead
                    | StdTrait::BufRead
                    | StdTrait::Seek
                    | StdTrait::BuildHasher
                    | StdTrait::Default
                    | StdTrait::Iterator
                    | StdTrait::Binary(_)
                    | StdTrait::Assign(_)
                    | StdTrait::Unary(_)
                    | StdTrait::Deref
                    | StdTrait::DerefMut
                    | StdTrait::Index
                    | StdTrait::IndexMut
                    | StdTrait::From
                    | StdTrait::FromStr
                    | StdTrait::TryFrom
                    | StdTrait::Into
                    | StdTrait::TryInto
                    | StdTrait::IntoIterator
                    | StdTrait::FromIterator
                    | StdTrait::Drop
                    | StdTrait::Future
                    | StdTrait::Error
                    | StdTrait::Any
                    | StdTrait::View(_)
                    | StdTrait::ToString
                    | StdTrait::ToOwned
                    | StdTrait::DoubleEndedIterator
                    | StdTrait::ExactSizeIterator
                    | StdTrait::Sum
                    | StdTrait::Product
                    | StdTrait::Extend
                    | StdTrait::Termination
                    | StdTrait::Wake
                    | StdTrait::LocalWake
                    | StdTrait::Descriptor(_)
                    | StdTrait::RangeBounds
                    | StdTrait::SliceIndex
                    | StdTrait::Try
                    | StdTrait::FromResidual
                    | StdTrait::Residual
            )
        ) || self.resolver.is_user(trait_id)
    }

    pub(super) fn runtime_trait_id(&self, trait_id: TraitId) -> bool {
        match trait_id {
            TraitId::Std(trait_id) => !trait_id.is_marker(),
            TraitId::User(_) => true,
        }
    }
}
