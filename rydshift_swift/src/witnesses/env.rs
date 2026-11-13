//! The witnesses of `std::env`'s errors: each the runtime's own, named by its trait. Its
//! iterators' are their classes' (`standard/state_debug.rs`).

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::env::EnvType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// The name of the runtime's witness of `trait_id` an error of the environment has.
fn named(trait_id: StdTrait) -> Option<&'static str> {
    [
        (StdTrait::Fmt(FmtTrait::Debug), "Debug"),
        (StdTrait::Fmt(FmtTrait::Display), "Display"),
        (StdTrait::Clone, "Clone"),
        (StdTrait::PartialEq, "PartialEq"),
        (StdTrait::Error, "Error"),
    ]
    .into_iter()
    .find_map(|(named, name)| (named == trait_id).then_some(name))
}

impl SwiftCodegen<'_> {
    /// The witness of `proof`, a standard impl, where it is one of an error of the environment;
    /// `None` for any other.
    pub(super) fn env_witness(&self, proof: &Proof) -> Option<SwiftType> {
        let TraitId::Std(trait_id) = proof.trait_ref.trait_id else {
            return None;
        };
        // A shared reference is the value it refers to; a `&mut` of one forwards to its witness.
        let Type::Std(StdType::Env(env), _) = proof.trait_ref.self_ty.peel_shared_references()
        else {
            return None;
        };
        let runtime = match env {
            EnvType::VarError => Runtime::VarError,
            EnvType::JoinPathsError => Runtime::JoinPathsError,
        };
        named(trait_id).map(|name| runtime_type(runtime, Vec::new()).member(name, Vec::new()))
    }
}
