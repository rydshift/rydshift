//! The records of the traits of `std::os::fd` and of `io::IsTerminal`, and a call of the one method
//! each has, which is always the record's.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::descriptors::DescriptorTrait;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, SpanId, StdPanicSite};
use rydshift_ir::types::{IntType, Type};

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::trait_records::TraitMethod;

/// Whose record of a trait of descriptors the runtime holds.
#[derive(Clone, Copy)]
enum Holder {
    /// What holds a descriptor, as a file is held.
    Held,
    /// A descriptor's number itself.
    Number,
    Stdin,
    Stdout,
    Stderr,
}

impl Holder {
    fn of(ty: &Type) -> Option<Self> {
        match ty {
            Type::Std(StdType::Fs(FsType::File), _) => Some(Self::Held),
            Type::Std(StdType::Process(held), _) if held.is_descriptor() => Some(Self::Held),
            Type::Int(IntType::I32) => Some(Self::Number),
            Type::Std(StdType::Stdin | StdType::StdinLock, _) => Some(Self::Stdin),
            Type::Std(StdType::Stdout | StdType::StdoutLock, _) => Some(Self::Stdout),
            Type::Std(StdType::Stderr | StdType::StderrLock, _) => Some(Self::Stderr),
            _ => None,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Held => "Held",
            Self::Number => "Number",
            Self::Stdin => "Stdin",
            Self::Stdout => "Stdout",
            Self::Stderr => "Stderr",
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// A call of `descriptor`'s method through the record `proof` hands.
    pub(in crate::calls) fn descriptor_call(
        &self,
        descriptor: DescriptorTrait,
        proof: &Proof,
        arguments: &[&Expression],
        caller: Option<CallerLocation>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        let located = (descriptor == DescriptorTrait::FromRawFd)
            .then(|| self.handed_caller(caller, span))
            .flatten();
        self.js.call(
            self.js
                .member(record, TraitMethod::Descriptor(descriptor).as_str()),
            self.operands(arguments).into_iter().chain(located),
        )
    }

    /// The record of the standard library's impl of `descriptor` that `bound` proves.
    pub(super) fn descriptor_record(
        &self,
        bound: &Proof,
        descriptor: DescriptorTrait,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let method = TraitMethod::Descriptor(descriptor).as_str();
        let value = RecordParameter::Value.as_str();
        let self_ty = &bound.trait_ref.self_ty;
        // A box, an `Rc` and an `Arc` are of what they hold.
        if let Some(held) = bound
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == bound.trait_ref.trait_id)
        {
            let dereferenced = self.deref_record(
                &Proof::standard(
                    TraitRef::of_types(TraitId::Std(StdTrait::Deref), self_ty.clone(), Vec::new()),
                    Vec::new(),
                ),
                StdTrait::Deref,
                span,
            )?;
            let read = js.call(
                js.member(dereferenced, TraitMethod::Deref.as_str()),
                [js.ident(value)],
            );
            let record = self.trait_record(held, span)?;
            return Some(js.object([(
                method.to_string(),
                js.arrow_expr(
                    vec![JsParam {
                        name: value.to_string(),
                        ty: Some(self.generic_argument_type(self_ty)),
                        optional: false,
                    }],
                    js.call(js.member(record, method), [read]),
                ),
            )]));
        }
        if descriptor == DescriptorTrait::FromRawFd
            && let Some(site) = checked_at(self_ty)
        {
            let at = self.caller_location(CallerLocation::Std(StdPanicSite::Library(site)), span);
            let process = |name: &str| self.runtime_member(RuntimeValue::Process, name);
            let made = js.call(
                process("descriptorFromNumber"),
                std::iter::once(js.ident(value)).chain(at),
            );
            let made = if matches!(self_ty, Type::Std(StdType::Process(ProcessType::Stdio), _)) {
                js.call(process("stdioFromFile"), [made])
            } else {
                made
            };
            return Some(js.object([(
                method.to_string(),
                js.arrow_expr(
                    vec![JsParam {
                        name: value.to_string(),
                        ty: Some(self.compile_type(&Type::Int(IntType::I32))),
                        optional: false,
                    }],
                    made,
                ),
            )]));
        }
        let Some(holder) = Holder::of(self_ty) else {
            self.error(
                span,
                "rydshift: a resolved standard impl of a trait of descriptors has no runtime record",
            );
            return None;
        };
        Some(self.runtime_member(
            RuntimeValue::Descriptor,
            &format!("{}{}", holder.name(), descriptor.runtime_name()),
        ))
    }
}

/// Where the library's `from_raw_fd` of `ty`, which tracks no caller, checks the number it is
/// given, for a type that calls another's to.
fn checked_at(ty: &Type) -> Option<LibrarySite> {
    match ty {
        Type::Std(StdType::Fs(FsType::File), _) => Some(LibrarySite::FileFromRawFd),
        Type::Std(
            StdType::Process(
                ProcessType::PipeReader | ProcessType::PipeWriter | ProcessType::Stdio,
            ),
            _,
        ) => Some(LibrarySite::DescriptorFromRawFd),
        _ => None,
    }
}
