//! The witnesses of the traits of descriptors of the standard library's types: a file's, a pipe's
//! end's, a child's stream's, an `OwnedFd`'s and a `BorrowedFd`'s by what holds the number, a
//! standard stream's by its number, a `RawFd`'s by itself, and those of a reference, a box and an
//! `Rc` or `Arc` by what they reach.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::descriptors::DescriptorTrait;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{Descriptors, FsName, Runtime};
use crate::swift::Type as SwiftType;
use crate::types::mutable_reference_is_object;

/// The runtime's type of what holds a descriptor, where `ty` is one.
pub(crate) fn holder_type(ty: &Type) -> Option<SwiftType> {
    match ty {
        Type::Std(StdType::Fs(FsType::File), _) => {
            Some(runtime_type(Runtime::Fs(FsName::File), Vec::new()))
        }
        Type::Std(StdType::Process(process), _) if process.is_descriptor() => {
            Some(runtime_type(Runtime::ProcessHeld(*process), Vec::new()))
        }
        _ => None,
    }
}

fn impls(member: &str, arguments: Vec<SwiftType>) -> SwiftType {
    runtime_type(Runtime::Descriptors(Descriptors::Impls), Vec::new()).member(member, arguments)
}

/// The witness of a `From` of one holder of a descriptor of another, or of a `Stdio` of one.
pub(crate) fn descriptor_from(source: &Type, target: &Type) -> Option<SwiftType> {
    let held = holder_type(source)?;
    if let Type::Std(StdType::Process(ProcessType::Stdio), _) = target {
        return Some(
            runtime_type(Runtime::ProcessHeld(ProcessType::Stdio), Vec::new())
                .member("FromHeld", vec![held]),
        );
    }
    Some(impls("Converted", vec![held, holder_type(target)?]))
}

impl SwiftCodegen<'_> {
    /// The runtime's witness of `proof`, a standard impl of `descriptor`.
    pub(super) fn descriptor_witness(
        &self,
        descriptor: DescriptorTrait,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let self_ty = &proof.trait_ref.self_ty;
        let named = match descriptor {
            DescriptorTrait::AsFd => "AsFd",
            DescriptorTrait::AsRawFd => "AsRawFd",
            DescriptorTrait::FromRawFd => "FromRawFd",
            DescriptorTrait::IntoRawFd => "IntoRawFd",
            DescriptorTrait::IsTerminal => "IsTerminal",
        };
        if let Some(held) = holder_type(self_ty) {
            return match (descriptor, self_ty) {
                (DescriptorTrait::FromRawFd, Type::Std(StdType::Fs(FsType::File), _)) => {
                    Some(impls("FileFromRawFd", Vec::new()))
                }
                (
                    DescriptorTrait::FromRawFd,
                    Type::Std(StdType::Process(ProcessType::OwnedFd), _),
                ) => Some(impls("OwnedFromRawFd", vec![held])),
                (DescriptorTrait::FromRawFd, _) => Some(impls("PipeFromRawFd", vec![held])),
                (
                    DescriptorTrait::AsFd
                    | DescriptorTrait::AsRawFd
                    | DescriptorTrait::IntoRawFd
                    | DescriptorTrait::IsTerminal,
                    _,
                ) => Some(impls(&format!("Held{named}"), vec![held])),
            };
        }
        match self_ty {
            Type::Std(StdType::Process(ProcessType::Stdio), _)
                if descriptor == DescriptorTrait::FromRawFd =>
            {
                Some(impls("StdioFromRawFd", Vec::new()))
            }
            Type::Int(IntType::I32) => Some(impls(&format!("Number{named}"), Vec::new())),
            Type::Std(
                StdType::Stdin
                | StdType::StdinLock
                | StdType::Stdout
                | StdType::StdoutLock
                | StdType::Stderr
                | StdType::StderrLock,
                _,
            ) => Some(impls(
                &format!("Standard{named}"),
                vec![self.swift_type(self_ty, Some(span))?],
            )),
            Type::Reference { mutable, pointee } => {
                let inner = self.reached_descriptor(descriptor, proof, pointee, span)?;
                if !*mutable || mutable_reference_is_object(pointee) {
                    return Some(inner);
                }
                Some(impls(
                    &format!("Pointed{named}"),
                    vec![self.swift_type(self_ty, Some(span))?, inner],
                ))
            }
            Type::Std(StdType::Box | StdType::Rc, parts) => {
                let Some(pointee) = parts.first() else {
                    self.error(span, "rydshift: a pointer without what it points to");
                    return None;
                };
                let inner = self.reached_descriptor(descriptor, proof, pointee, span)?;
                Some(impls(
                    &format!("Pointed{named}"),
                    vec![self.swift_type(self_ty, Some(span))?, inner],
                ))
            }
            _ => {
                self.error(
                    span,
                    "rydshift: an impl of a trait of descriptors of a type the standard library has none for",
                );
                None
            }
        }
    }

    /// The witness of the impl of `descriptor` of `pointee`, which the impl of what points to it
    /// calls.
    fn reached_descriptor(
        &self,
        descriptor: DescriptorTrait,
        proof: &Proof,
        pointee: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        let nested = proof.nested.iter().find(|nested| {
            nested.trait_ref.trait_id == TraitId::Std(StdTrait::Descriptor(descriptor))
                && nested.trait_ref.self_ty == *pointee
        });
        let Some(nested) = nested else {
            self.error(
                span,
                "rydshift: an impl of a trait of descriptors through a pointer without the impl of what it reaches",
            );
            return None;
        };
        self.witness_type(nested, span)
    }
}
