//! The witnesses of `std::process`'s types: each the runtime's own, named by its trait.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// The name of the runtime's witness of `trait_id` a type of `std::process` has.
fn named(trait_id: StdTrait) -> Option<&'static str> {
    [
        (StdTrait::Fmt(FmtTrait::Debug), "Debug"),
        (StdTrait::Fmt(FmtTrait::Display), "Display"),
        (StdTrait::Clone, "Clone"),
        (StdTrait::Copy, "Copy"),
        (StdTrait::PartialEq, "PartialEq"),
        (StdTrait::Default, "Default"),
    ]
    .into_iter()
    .find_map(|(named, name)| (named == trait_id).then_some(name))
}

impl SwiftCodegen<'_> {
    /// The witness of `proof`, a standard impl, where it is one of a type of `std::process`;
    /// `None` for any other.
    pub(super) fn process_witness(&self, proof: &Proof) -> Option<SwiftType> {
        let TraitId::Std(trait_id) = proof.trait_ref.trait_id else {
            return None;
        };
        // A shared reference is the value it refers to; a `&mut` of one forwards to its witness.
        let Type::Std(StdType::Process(process), _) =
            proof.trait_ref.self_ty.peel_shared_references()
        else {
            return None;
        };
        let runtime = match process {
            ProcessType::Command => Runtime::ProcessCommand,
            ProcessType::Stdio => Runtime::ProcessStdio,
            ProcessType::ExitStatus => Runtime::ProcessExitStatus,
            ProcessType::Output => Runtime::ProcessOutput,
        };
        named(trait_id).map(|name| runtime_type(runtime, Vec::new()).member(name, Vec::new()))
    }
}
