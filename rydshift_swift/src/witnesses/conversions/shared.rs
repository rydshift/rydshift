//! The witnesses of a `From` that hands on what it is made of: a child's stream over a descriptor,
//! and a waker over what an `Arc` shares.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{Runtime, Wakers};
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of the `From` of a waker made of an `Arc`, whose `Wake` is among what the impl
    /// `proof` selects is bound by, or `None` where `target` is no waker of `source`.
    pub(super) fn waker_from(
        &self,
        source: &Type,
        target: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let (Type::Std(made, _), Type::Std(StdType::Rc, held)) = (target, source) else {
            return None;
        };
        let waker = match made {
            StdType::Waker => Wakers::WakerOfShared,
            StdType::RawWaker => Wakers::RawWakerOfShared,
            _ => return None,
        };
        Some(self.shared_waker(waker, held.first()?, proof, span))
    }

    /// The witness of `waker`, made of an `Arc` of a `held`.
    fn shared_waker(
        &self,
        waker: Wakers,
        held: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let wake = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Wake));
        let Some(wake) = wake else {
            self.error(span, "rydshift: a waker of an `Arc` without its `Wake`");
            return None;
        };
        Some(runtime_type(
            Runtime::Wakers(waker),
            vec![
                self.witness_type(wake, span)?,
                self.drop_glue_type(held, span)?,
            ],
        ))
    }
}

/// The witness of a child's stream made of a descriptor the program holds.
pub(super) fn stream_from(source: &Type, target: &Type) -> Option<SwiftType> {
    let (Type::Std(held, _), Type::Std(StdType::Process(ProcessType::Stdio), _)) = (source, target)
    else {
        return None;
    };
    let name = match held {
        StdType::Fs(FsType::File) => "FromFile",
        StdType::Process(ProcessType::ChildStdin) => "FromChildStdin",
        StdType::Process(ProcessType::ChildStdout) => "FromChildStdout",
        StdType::Process(ProcessType::ChildStderr) => "FromChildStderr",
        StdType::Stdout => "FromStdout",
        StdType::Stderr => "FromStderr",
        _ => return None,
    };
    Some(
        runtime_type(Runtime::ProcessHeld(ProcessType::Stdio), Vec::new()).member(name, Vec::new()),
    )
}
