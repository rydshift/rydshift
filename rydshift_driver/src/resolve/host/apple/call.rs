//! A call of an Apple binding: the operation Swift calls, what each of the binding's parameters
//! is to it, and where it runs.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgs, GenericArgsRef, Ty};
use rustc_span::Span;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::host::swift::{
    Access, Completion, Conversion, Delivery, Detection, Isolation, Operand, SwiftCall,
    SwiftHostType, SwiftOperation,
};
use rydshift_ir::host::{HostCall, HostPlatform};
use rydshift_ir::item::Param;

use super::conversion::Gives;
use crate::resolve::body::BodyResolver;
use crate::resolve::calls::{CallOperands, CallSite};
use crate::resolve::host::attribute::{AppleBinding, AppleOperation};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The body of the Apple binding `def_id`: its operation over `params`, for where the
    /// binding is a value rather than called.
    pub(in crate::resolve) fn apple_body(
        &mut self,
        def_id: DefId,
        binding: AppleBinding,
        params: &[Param],
    ) -> Expression {
        let tcx = self.resolver.tcx;
        let span = tcx.def_span(def_id);
        self.resolver.check_platform_opaque(def_id, span);
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate_identity()
                .skip_normalization(),
        );
        let inputs = signature.inputs().to_vec();
        let site = CallSite {
            span,
            fn_span: span,
            output: signature.output(),
            operands: inputs.clone(),
            underlying: inputs,
            thir: None,
        };
        let operands = params
            .iter()
            .map(|param| Expression {
                kind: ExpressionKind::Local(param.local),
                ty: param.ty.clone(),
                span: param.span,
            })
            .collect();
        self.apple_call(
            &site,
            def_id,
            GenericArgs::identity_for_item(tcx, def_id),
            binding,
            CallOperands::Resolved(operands),
        )
    }

    /// The call of the Apple binding `def_id` made at `site`.
    pub(in crate::resolve) fn apple_call(
        &mut self,
        site: &CallSite<'tcx>,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        binding: AppleBinding,
        operands: CallOperands<'_>,
    ) -> Expression {
        let span = site.span;
        if !self.resolver.reaches(HostPlatform::Apple, def_id, span) {
            return self.unsupported_value(site);
        }
        let tcx = self.resolver.tcx;
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate(tcx, generic_args)
                .skip_normalization(),
        );
        let Some(call) = self.swift_call(
            def_id,
            binding,
            signature.inputs(),
            signature.output(),
            span,
        ) else {
            return self.unsupported_value(site);
        };
        Expression {
            kind: ExpressionKind::Call {
                call: Call {
                    item: CallItem::Host(Box::new(HostCall::Swift(call))),
                    type_arguments: generic_args.types().map(|ty| self.ty(ty, span)).collect(),
                    selected_self_ty: None,
                    const_arguments: Vec::new(),
                    proofs: Vec::new(),
                    layouts: None,
                    // A value the platform cannot hold panics where the binding is called.
                    caller: Some(self.caller(site.fn_span)),
                    site: Some(self.caller(site.fn_span)),
                },
                arguments: self.resolved_operands(operands),
            },
            ty: self.ty(site.output, span),
            span: self.resolver.span(span),
        }
    }

    /// The Swift call `binding` makes over values of `inputs`, giving `output`: `None` once what
    /// does not fit is reported.
    fn swift_call(
        &self,
        def_id: DefId,
        binding: AppleBinding,
        inputs: &[Ty<'tcx>],
        output: Ty<'tcx>,
        span: Span,
    ) -> Option<SwiftCall> {
        let resolver = self.resolver;
        let receives = matches!(
            binding.operation,
            AppleOperation::Method(_)
                | AppleOperation::Property { .. }
                | AppleOperation::Subscript { .. }
                | AppleOperation::Upcast
                | AppleOperation::Downcast
                | AppleOperation::Identical
                | AppleOperation::Identity
        );
        // The clone of a proof is the proof, which an identity is on.
        if let AppleOperation::Identity = binding.operation
            && let [input] = inputs
            && matches!(
                self.apple_type(*input),
                Some(
                    SwiftHostType::Platform
                        | SwiftHostType::MainThread
                        | SwiftHostType::Available(_)
                )
            )
        {
            return Some(SwiftCall {
                operation: SwiftOperation::Identity,
                operands: vec![Operand::Receiver(Conversion::Same)],
                output: Conversion::Same,
                isolation: Isolation::Nonisolated,
                availability: binding.availability,
                module: binding.module,
                completion: Completion::Returned,
            });
        }
        let mut operands = Vec::new();
        let mut handed = Vec::new();
        let mut on_main_thread = false;
        let mut proofs = Vec::new();
        for input in inputs {
            match self.apple_type(*input) {
                Some(SwiftHostType::Platform) => operands.push(Operand::Token),
                Some(SwiftHostType::Available(proved)) => {
                    proofs.push(proved);
                    operands.push(Operand::Token);
                }
                Some(SwiftHostType::MainThread) => {
                    on_main_thread = true;
                    operands.push(Operand::Token);
                }
                Some(
                    SwiftHostType::Class { .. }
                    | SwiftHostType::Existential { .. }
                    | SwiftHostType::Structure { .. }
                    | SwiftHostType::Error
                    | SwiftHostType::Opaque { .. }
                    | SwiftHostType::Pending { .. },
                )
                | None => {
                    handed.push(operands.len());
                    operands.push(Operand::Token);
                }
            }
        }
        // The receiver is the first parameter handed to the platform; the rest are arguments.
        let (receiver, arguments) = match (receives, handed.split_first()) {
            (true, Some((first, rest))) => (Some(*first), rest.to_vec()),
            (true, None) => {
                return self.unfitting(span);
            }
            (false, _) => (None, handed.clone()),
        };
        let labels = match &binding.operation {
            AppleOperation::Initializer(labels)
            | AppleOperation::Subscript {
                labels,
                access: Access::Get,
            } => labels.clone(),
            AppleOperation::Method(spelled)
            | AppleOperation::StaticMethod(spelled)
            | AppleOperation::Function { spelled, .. } => spelled.labels.clone(),
            // The value written is unlabelled, after the subscript's own.
            AppleOperation::Subscript {
                labels,
                access: Access::Set,
            } => labels.iter().cloned().chain([None]).collect(),
            AppleOperation::Property {
                access: Access::Set,
                ..
            }
            | AppleOperation::StaticProperty {
                access: Access::Set,
                ..
            }
            | AppleOperation::Identical => vec![None],
            AppleOperation::Property {
                access: Access::Get,
                ..
            }
            | AppleOperation::StaticProperty {
                access: Access::Get,
                ..
            }
            | AppleOperation::Upcast
            | AppleOperation::Downcast
            | AppleOperation::Identity
            | AppleOperation::Detect(_)
            | AppleOperation::DetectAvailable => Vec::new(),
        };
        if labels.len() != arguments.len() {
            return self.unfitting(span);
        }
        let mut receiver_class = None;
        if let Some(index) = receiver
            && let Some(input) = inputs.get(index)
        {
            let receiver_ty = input.peel_refs();
            receiver_class = self.apple_type(receiver_ty);
            // A binding on any value that conforms to a protocol of Swift's itself, a SwiftUI
            // view's modifier, is on what conforms, which crosses as Swift's own value.
            if resolver.conforms_directly(def_id, index) {
                if let Some(slot) = operands.get_mut(index) {
                    *slot = Operand::Receiver(Conversion::Same);
                }
            } else {
                let receives_value = matches!(
                    receiver_class,
                    Some(
                        SwiftHostType::Class { .. }
                            | SwiftHostType::Existential { .. }
                            | SwiftHostType::Structure { .. }
                            | SwiftHostType::Error
                            | SwiftHostType::Opaque { .. }
                    )
                ) || self.record_of(receiver_ty).is_some();
                if !receives_value {
                    resolver.error(
                        span,
                        format!(
                            "rydshift: `{receiver_ty}` is not an Apple type, which this binding is on"
                        ),
                    );
                    return None;
                }
                let conversion = resolver.swift_conversion(receiver_ty, span)?;
                if let Some(slot) = operands.get_mut(index) {
                    *slot = Operand::Receiver(conversion);
                }
            }
        }
        let mut delivered = None;
        for (index, label) in arguments.iter().zip(labels) {
            let input = inputs.get(*index).copied()?;
            // Content a result builder takes is handed as a closure of it, once Rust made it.
            if let Some(label) = label
                .as_ref()
                .filter(|label| binding.builders.contains(label))
            {
                let Some(built) = resolver.declared_builder(def_id, *index) else {
                    resolver.error(
                        span,
                        format!("rydshift: `builder = \"{label}\"` names an argument of a type parameter a protocol with builders bounds"),
                    );
                    return None;
                };
                if let Some(slot) = operands.get_mut(*index) {
                    *slot = Operand::Argument {
                        label: Some(label.clone()),
                        conversion: Conversion::Built(built),
                    };
                }
                continue;
            }
            // Floats inside an optional or an array that Swift measures in `CGFloat`.
            if let Some(label) = label
                .as_ref()
                .filter(|label| binding.measured.contains(label))
            {
                let conversion = self.measured(input, span)?;
                if let Some(slot) = operands.get_mut(*index) {
                    *slot = Operand::Argument {
                        label: Some(label.clone()),
                        conversion,
                    };
                }
                continue;
            }
            // A future is handed as the runtime's future of it.
            if self.declares_future(def_id, *index) {
                if let Some(slot) = operands.get_mut(*index) {
                    *slot = Operand::Argument {
                        label,
                        conversion: Conversion::Future,
                    };
                }
                continue;
            }
            // A future the closure gives goes to the platform as the runtime's future of it.
            let gives = if self.declares_future_output(def_id, *index) {
                Gives::Future
            } else {
                Gives::Converted
            };
            let conversion = match resolver.swift_callback(input, binding.delivery, gives, span)? {
                Some(callback) => {
                    delivered = binding.delivery;
                    callback
                }
                None => resolver.swift_conversion(
                    resolver
                        .declared_generic(def_id, Some(*index))
                        .unwrap_or(input),
                    span,
                )?,
            };
            if let Some(slot) = operands.get_mut(*index) {
                *slot = Operand::Argument { label, conversion };
            }
        }
        // What Swift awaits runs once the call has given its future, so no closure of it is
        // called only during the call.
        if binding.completion == Completion::Awaited && delivered == Some(Delivery::During) {
            resolver.error(
                span,
                "rydshift: a binding Swift awaits calls its closure later, on the main thread: `callback = \"main\"`",
            );
            return None;
        }
        if binding.delivery.is_some() && delivered.is_none() {
            resolver.error(
                span,
                "rydshift: `callback` is said of a binding that takes a closure: `Box<dyn FnMut(..)>`",
            );
            return None;
        }
        let owner = || self.owner(def_id, span);
        let operation = match binding.operation.clone() {
            AppleOperation::Initializer(_) => SwiftOperation::Initializer(owner()?.0),
            AppleOperation::Method(spelled) => SwiftOperation::Method(spelled.name),
            // A static method of a protocol a type conforms to itself is of the conformer.
            AppleOperation::StaticMethod(spelled) if self.of_conformer(def_id) => {
                SwiftOperation::ConformerStatic(spelled.name)
            }
            AppleOperation::StaticMethod(spelled) => SwiftOperation::StaticMethod {
                owner: owner()?.0,
                name: spelled.name,
            },
            AppleOperation::Function { module, spelled } => SwiftOperation::Function {
                module,
                name: spelled.name,
            },
            AppleOperation::Property { name, access } => SwiftOperation::Property { name, access },
            AppleOperation::StaticProperty { name, access } => SwiftOperation::StaticProperty {
                owner: owner()?.0,
                name,
                access,
            },
            AppleOperation::Subscript { access, .. } => SwiftOperation::Subscript(access),
            AppleOperation::Upcast => SwiftOperation::Upcast(self.class_of(output, span)?),
            AppleOperation::Downcast => {
                let Some(held) = self.option_of(output) else {
                    resolver.error(span, "rydshift: a downcast gives `Option` of the class");
                    return None;
                };
                SwiftOperation::Downcast(self.class_of(held, span)?)
            }
            AppleOperation::Identical => SwiftOperation::Identical,
            AppleOperation::Identity => SwiftOperation::Identity,
            AppleOperation::Detect(detection) => SwiftOperation::Detect(detection),
            AppleOperation::DetectAvailable => {
                let proved =
                    self.option_of(output)
                        .and_then(|token| match self.apple_type(token) {
                            Some(SwiftHostType::Available(proved)) => Some(proved),
                            _ => None,
                        });
                let Some(proved) = proved else {
                    resolver.error(
                        span,
                        "rydshift: a detection gives `Option` of the token it detects",
                    );
                    return None;
                };
                SwiftOperation::Detect(Detection::Available(proved))
            }
        };
        // What is newer than the oldest versions the runtime supports is reached only with a
        // proof that the platform the program runs on has it.
        if binding.availability.needs_proof()
            && !proofs
                .iter()
                .any(|proved| proved.covers(binding.availability))
        {
            resolver.error(
                span,
                format!(
                    "rydshift: `{}` is newer than the oldest version the runtime supports, and takes a token of where it is",
                    resolver.tcx.def_path_str(def_id)
                ),
            );
            return None;
        }
        let given = self.given(&binding, def_id, output, span)?;
        let isolation = match (&operation, binding.isolation) {
            (SwiftOperation::Detect(_), _) => Isolation::Nonisolated,
            (_, Some(isolation)) => isolation,
            (
                SwiftOperation::Initializer(_)
                | SwiftOperation::StaticMethod { .. }
                | SwiftOperation::StaticProperty { .. },
                None,
            ) => owner()?.1,
            (_, None) => match receiver_class {
                Some(SwiftHostType::Class { isolation, .. }) => isolation,
                Some(_) | None => Isolation::Nonisolated,
            },
        };
        // A closure the platform calls later where it was handed from runs on the main thread
        // only where the binding does.
        if delivered == Some(Delivery::Main) && isolation != Isolation::MainActor {
            resolver.error(
                span,
                "rydshift: a binding whose closure the platform calls later where it was called runs on the main actor: `main_actor`",
            );
            return None;
        }
        // A value of a class of the main actor is held only on the main thread, so one received
        // proves the call is made there.
        let proven = on_main_thread
            || matches!(
                receiver_class,
                Some(SwiftHostType::Class {
                    isolation: Isolation::MainActor,
                    ..
                })
            );
        if isolation == Isolation::MainActor && !proven {
            resolver.error(
                span,
                format!(
                    "rydshift: `{}` runs on the main actor, and takes `MainThread`",
                    resolver.tcx.def_path_str(def_id)
                ),
            );
            return None;
        }
        Some(SwiftCall {
            operation,
            operands,
            output: given,
            isolation,
            availability: binding.availability,
            module: binding.module,
            completion: binding.completion,
        })
    }

    fn unfitting<T>(&self, span: Span) -> Option<T> {
        self.resolver.error(
            span,
            "rydshift: this host binding does not take the parameters its operation does",
        );
        None
    }
}
