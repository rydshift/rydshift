//! A call of an Apple binding: the operation Swift calls, what each of the binding's parameters
//! is to it, and where it runs.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgs, GenericArgsRef, Ty, TyKind, Unnormalized};
use rustc_span::Span;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::host::swift::{
    Access, Conversion, Delivery, Detection, Isolation, Operand, SwiftCall, SwiftHostType,
    SwiftOperation, SwiftPath,
};
use rydshift_ir::host::{HostCall, HostPlatform};
use rydshift_ir::item::Param;
use rydshift_ir::std_item::StdType;

use crate::resolve::body::BodyResolver;
use crate::resolve::calls::{CallOperands, CallSite};
use crate::resolve::host::attribute::{AppleBinding, AppleItem, AppleOperation, HostItem};
use crate::resolve::paths::std_path;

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
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate_identity()
                .skip_normalization(),
        );
        let inputs = signature.inputs().to_vec();
        let site = CallSite {
            span,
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
                    const_arguments: Vec::new(),
                    proofs: Vec::new(),
                    layouts: None,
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
                Some(_) | None => {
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
            let receives_value = matches!(
                receiver_class,
                Some(
                    SwiftHostType::Class { .. }
                        | SwiftHostType::Existential { .. }
                        | SwiftHostType::Structure { .. }
                        | SwiftHostType::Error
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
        let mut delivered = None;
        for (index, label) in arguments.iter().zip(labels) {
            let input = inputs.get(*index).copied()?;
            let conversion = match resolver.swift_callback(input, binding.delivery, span)? {
                Some(callback) => {
                    delivered = binding.delivery;
                    callback
                }
                None => resolver.swift_conversion(input, span)?,
            };
            if let Some(slot) = operands.get_mut(*index) {
                *slot = Operand::Argument { label, conversion };
            }
        }
        if binding.delivery.is_some() && delivered.is_none() {
            resolver.error(
                span,
                "rydshift: `callback` is said of a binding that takes a closure: `Box<dyn FnMut(..)>`",
            );
            return None;
        }
        let owner = || self.owner(def_id, span);
        let operation = match binding.operation {
            AppleOperation::Initializer(_) => SwiftOperation::Initializer(owner()?.0),
            AppleOperation::Method(spelled) => SwiftOperation::Method(spelled.name),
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
        // What Swift gives is copied into Rust's representation, and borrows nothing.
        if output.is_ref() {
            resolver.error(
                span,
                format!("rydshift: an Apple binding gives `{output}`, a borrow: what Swift gives is copied, and given as a value"),
            );
            return None;
        }
        let output = match &operation {
            SwiftOperation::Detect(_) => Conversion::Same,
            _ if binding.throws => {
                let Some(value) = self.thrown(output) else {
                    resolver.error(
                        span,
                        "rydshift: an Apple binding that throws gives `Result<T, Error>`, `Error` what it throws",
                    );
                    return None;
                };
                Conversion::Throws(Box::new(resolver.swift_conversion(value, span)?))
            }
            _ => resolver.swift_conversion(output, span)?,
        };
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
            output,
            isolation,
            availability: binding.availability,
            module: binding.module,
        })
    }

    fn unfitting<T>(&self, span: Span) -> Option<T> {
        self.resolver.error(
            span,
            "rydshift: this host binding does not take the parameters its operation does",
        );
        None
    }

    /// The Apple type `ty` is, where it is one.
    fn apple_type(&self, ty: Ty<'tcx>) -> Option<SwiftHostType> {
        match ty.peel_refs().kind() {
            TyKind::Adt(adt, _) => match self.resolver.host_item(adt.did()) {
                Some(HostItem::Apple(AppleItem::Type(kind))) => Some(kind),
                _ => None,
            },
            _ => None,
        }
    }

    /// The type the impl of `def_id` is of, and where its members run: what an initializer, a
    /// static method or a static property is of.
    fn owner(&self, def_id: DefId, span: Span) -> Option<(SwiftPath, Isolation)> {
        let tcx = self.resolver.tcx;
        let owner = tcx.impl_of_assoc(def_id).and_then(|implementation| {
            let ty = tcx
                .type_of(implementation)
                .instantiate_identity()
                .skip_normalization();
            if let Some(path) = self.record_of(ty) {
                return Some((path, Isolation::Nonisolated));
            }
            match self.apple_type(ty) {
                Some(
                    SwiftHostType::Class {
                        path, isolation, ..
                    }
                    | SwiftHostType::Existential {
                        path, isolation, ..
                    },
                ) => Some((path, isolation)),
                Some(SwiftHostType::Structure { path, .. }) => Some((path, Isolation::Nonisolated)),
                Some(
                    SwiftHostType::Error
                    | SwiftHostType::Platform
                    | SwiftHostType::MainThread
                    | SwiftHostType::Available(_),
                )
                | None => None,
            }
        });
        if owner.is_none() {
            self.resolver.error(
                span,
                "rydshift: an initializer, a static method or a static property is in an impl of the Apple type it belongs to",
            );
        }
        owner
    }

    /// The structure of Swift's whose members `ty`'s fields are, where it is a record.
    fn record_of(&self, ty: Ty<'tcx>) -> Option<SwiftPath> {
        match ty.peel_refs().kind() {
            TyKind::Adt(adt, _) => match self.resolver.host_item(adt.did()) {
                Some(HostItem::Apple(AppleItem::Record(path))) => Some(path),
                _ => None,
            },
            _ => None,
        }
    }

    /// The class `ty` is.
    fn class_of(&self, ty: Ty<'tcx>, span: Span) -> Option<SwiftPath> {
        match self.apple_type(ty) {
            Some(SwiftHostType::Class { path, .. }) => Some(path),
            _ => {
                self.resolver.error(
                    span,
                    format!("rydshift: `{ty}` is not a class, which a cast gives"),
                );
                None
            }
        }
    }

    /// `T` of `Option<T>`.
    fn option_of(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        match ty.kind() {
            TyKind::Adt(adt, args)
                if StdType::parse(&std_path(tcx, adt.did())) == Some(StdType::Option) =>
            {
                args.types().next()
            }
            _ => None,
        }
    }

    /// `T` of `Result<T, Error>`, `Error` the Apple type of what Swift throws.
    fn thrown(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        let ty = tcx
            .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(ty))
            .unwrap_or(ty);
        match ty.kind() {
            TyKind::Adt(adt, args)
                if StdType::parse(&std_path(tcx, adt.did())) == Some(StdType::Result) =>
            {
                let mut types = args.types();
                let (value, error) = (types.next()?, types.next()?);
                matches!(self.apple_type(error), Some(SwiftHostType::Error)).then_some(value)
            }
            _ => None,
        }
    }
}
