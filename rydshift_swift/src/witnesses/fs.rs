//! The witnesses of `std::fs`'s types: each the runtime's own, named by its trait. `ReadDir`'s is
//! its class's (`standard/state_debug.rs`), and a file's reading and writing are the readers'
//! and writers' (`readers.rs`, `writers.rs`).

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{FsName, Runtime};
use crate::swift::Type as SwiftType;

/// The name of the runtime's witness of `trait_id` a type of `std::fs` has. `TryLockError`'s
/// `Error` is named apart from its variant `Error`.
fn named(trait_id: StdTrait) -> Option<&'static str> {
    [
        (StdTrait::Fmt(FmtTrait::Debug), "Debug"),
        (StdTrait::Fmt(FmtTrait::Display), "Display"),
        (StdTrait::Clone, "Clone"),
        (StdTrait::Copy, "Copy"),
        (StdTrait::PartialEq, "PartialEq"),
        (StdTrait::Hash, "Hash"),
        (StdTrait::Default, "Default"),
        (StdTrait::Error, "ErrorImpl"),
    ]
    .into_iter()
    .find_map(|(named, name)| (named == trait_id).then_some(name))
}

impl SwiftCodegen<'_> {
    /// The witness of `proof`, a standard impl, where it is one of a type of `std::fs`; `None`
    /// for any other.
    pub(super) fn fs_witness(&self, proof: &Proof) -> Option<SwiftType> {
        let TraitId::Std(trait_id) = proof.trait_ref.trait_id else {
            return None;
        };
        // A shared reference is the value it refers to; a `&mut` of one forwards to its witness.
        let Type::Std(StdType::Fs(fs), _) = proof.trait_ref.self_ty.peel_shared_references() else {
            return None;
        };
        let runtime = match fs {
            FsType::File => Runtime::Fs(FsName::File),
            FsType::OpenOptions => Runtime::Fs(FsName::OpenOptions),
            FsType::Metadata => Runtime::Fs(FsName::Metadata),
            FsType::FileType => Runtime::Fs(FsName::FileType),
            FsType::Permissions => Runtime::Fs(FsName::Permissions),
            FsType::DirEntry => Runtime::Fs(FsName::DirEntry),
            FsType::DirBuilder => Runtime::Fs(FsName::DirBuilder),
            FsType::FileTimes => Runtime::Fs(FsName::FileTimes),
            FsType::TryLockError => Runtime::Fs(FsName::TryLockError),
        };
        named(trait_id).map(|name| runtime_type(runtime, Vec::new()).member(name, Vec::new()))
    }
}
