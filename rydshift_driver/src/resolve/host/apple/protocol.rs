//! A protocol of Swift's that a trait stands for: its requirements, each a method of the trait the
//! platform calls on an adapter, and the binding that makes an adapter of a value whose impl of the
//! trait conforms to the protocol.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{GenericArgs, GenericArgsRef, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::host::swift::adapter::{SwiftAdapter, SwiftRequirement};
use rydshift_ir::host::swift::{
    Conversion, Isolation, Operand, SwiftCall, SwiftHostType, SwiftOperation, SwiftPath,
};
use rydshift_ir::host::{HostCall, HostPlatform, HostProtocol};
use rydshift_ir::item::Param;

use crate::resolve::Resolver;
use crate::resolve::body::BodyResolver;
use crate::resolve::calls::{CallOperands, CallSite};
use crate::resolve::host::attribute::{Adapting, AppleItem, HostItem};

impl<'tcx> Resolver<'tcx> {
    /// The protocol of Swift's the trait `def_id` stands for, where its attribute says it is one.
    pub(in crate::resolve) fn adapter_of(&self, def_id: DefId) -> Option<SwiftPath> {
        match self.host_item(def_id)? {
            HostItem::Apple(AppleItem::Adapter(path)) => Some(path),
            HostItem::Apple(_) | HostItem::Web(_) | HostItem::Rejected => None,
        }
    }

    /// The protocol the trait `def_id` stands for, with how the platform calls each of its
    /// methods, where it is one: `None` where it is not, and `Some(None)` once what does not fit
    /// is reported.
    pub(in crate::resolve) fn host_protocol(
        &self,
        def_id: LocalDefId,
    ) -> Option<Option<HostProtocol>> {
        let protocol = self.adapter_of(def_id.to_def_id())?;
        let span = self.tcx.def_span(def_id);
        if !self.reaches(HostPlatform::Apple, def_id.to_def_id(), span) {
            return Some(None);
        }
        let mut requirements = Vec::new();
        for associated in self.tcx.associated_items(def_id).in_definition_order() {
            let method = associated.def_id;
            if self.tcx.def_kind(method) != DefKind::AssocFn {
                self.error(
                    self.tcx.def_span(method),
                    "rydshift: a trait that stands for a protocol of Swift's has only the protocol's requirements",
                );
                return Some(None);
            }
            let Some(requirement) = self.requirement(method) else {
                return Some(None);
            };
            requirements.push(requirement);
        }
        Some(Some(HostProtocol::Swift(SwiftAdapter {
            protocol,
            requirements,
        })))
    }

    /// How the platform calls `method`, a requirement: on the conformer, handing it the proof
    /// that it runs on the main thread and each argument as Rust's, and taking back what it gives.
    fn requirement(&self, method: DefId) -> Option<SwiftRequirement> {
        let tcx = self.tcx;
        let span = tcx.def_span(method);
        let Some(HostItem::Apple(AppleItem::Requirement(spelled))) = self.host_item(method) else {
            self.error(
                span,
                "rydshift: a method of a trait that stands for a protocol of Swift's is a requirement of it: `requirement = \"name(label:)\"`",
            );
            return None;
        };
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(method)
                .instantiate_identity()
                .skip_normalization(),
        );
        let mut inputs = signature.inputs().iter();
        let receiver = inputs.next();
        let shared_self = receiver.is_some_and(|receiver| match receiver.kind() {
            TyKind::Ref(_, pointee, rustc_middle::ty::Mutability::Not) => {
                matches!(pointee.kind(), TyKind::Param(param) if param.index == 0)
            }
            _ => false,
        });
        if !shared_self {
            self.error(
                span,
                "rydshift: a requirement is a method of `&self`: the platform may call the adapter again while it runs",
            );
            return None;
        }
        let mut operands = vec![Operand::Conformer];
        let mut labels = spelled.labels.into_iter();
        for input in inputs {
            match self.apple_type_of(*input) {
                Some(SwiftHostType::MainThread | SwiftHostType::Platform) => {
                    operands.push(Operand::Token);
                }
                Some(SwiftHostType::Available(_)) => {
                    self.error(
                        span,
                        "rydshift: the platform hands a requirement no token of availability",
                    );
                    return None;
                }
                Some(
                    SwiftHostType::Class { .. }
                    | SwiftHostType::Existential { .. }
                    | SwiftHostType::Structure { .. }
                    | SwiftHostType::Error,
                )
                | None => {
                    let Some(label) = labels.next() else {
                        return self.unlabelled(span);
                    };
                    operands.push(Operand::Argument {
                        label,
                        conversion: self.swift_conversion(*input, span)?,
                    });
                }
            }
        }
        if labels.next().is_some() {
            return self.unlabelled(span);
        }
        let output = signature.output();
        if output.is_ref() {
            self.error(
                span,
                format!("rydshift: a requirement gives `{output}`, a borrow: what it gives the platform is a value"),
            );
            return None;
        }
        Some(SwiftRequirement {
            method: self.symbol_of(method)?,
            name: spelled.name,
            operands,
            output: self.swift_conversion(output, span)?,
        })
    }

    fn unlabelled<T>(&self, span: Span) -> Option<T> {
        self.error(
            span,
            "rydshift: a requirement takes the arguments its name labels, after its proofs",
        );
        None
    }

    /// The Apple type `ty` is, where it is one.
    fn apple_type_of(&self, ty: Ty<'tcx>) -> Option<SwiftHostType> {
        match ty.peel_refs().kind() {
            TyKind::Adt(adt, _) => match self.host_item(adt.did())? {
                HostItem::Apple(AppleItem::Type(kind)) => Some(kind),
                HostItem::Apple(_) | HostItem::Web(_) | HostItem::Rejected => None,
            },
            _ => None,
        }
    }

    /// Whether the impl `impl_id`, of a trait that stands for a protocol of Swift's, can conform
    /// to it: an adapter is one class, holding a value of one type of the crate's.
    pub(in crate::resolve) fn check_conformance(&self, impl_id: LocalDefId) {
        let tcx = self.tcx;
        let Some(trait_ref) = tcx.impl_opt_trait_ref(impl_id) else {
            return;
        };
        let trait_def = trait_ref.skip_binder().def_id;
        if self.adapter_of(trait_def).is_none() {
            return;
        }
        let span = tcx.def_span(impl_id);
        if !self.reaches(HostPlatform::Apple, trait_def, span) {
            return;
        }
        let self_ty = tcx
            .type_of(impl_id)
            .instantiate_identity()
            .skip_normalization();
        let of_crate = match self_ty.kind() {
            TyKind::Adt(adt, _) => !self.is_host_type(adt.did()),
            _ => false,
        };
        if tcx.generics_of(impl_id).count() != 0 || !of_crate {
            self.error(
                span,
                format!(
                    "rydshift: an impl of `{}`, which stands for a protocol of Swift's, is of one type of the crate's, and not generic",
                    tcx.def_path_str(trait_def)
                ),
            );
        }
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The body of the adapter's binding `def_id`: its call over `params`, for where the binding
    /// is a value rather than called.
    pub(in crate::resolve) fn adapting_body(
        &mut self,
        def_id: DefId,
        adapting: Adapting,
        params: &[Param],
    ) -> Expression {
        let tcx = self.resolver.tcx;
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate_identity()
                .skip_normalization(),
        );
        let inputs = signature.inputs().to_vec();
        let site = CallSite {
            span: tcx.def_span(def_id),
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
        self.adapting_call(
            &site,
            def_id,
            GenericArgs::identity_for_item(tcx, def_id),
            adapting,
            CallOperands::Resolved(operands),
        )
    }

    /// The call of the adapter's binding `def_id` made at `site`, handed the proof of its type
    /// parameter's bound, which selects the impl the adapter calls.
    pub(in crate::resolve) fn adapting_call(
        &mut self,
        site: &CallSite<'tcx>,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        adapting: Adapting,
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
        let Some(call) = self.adapt(
            def_id,
            adapting,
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
                    proofs: self.call_proofs(def_id, generic_args, span),
                    layouts: None,
                },
                arguments: self.resolved_operands(operands),
            },
            ty: self.ty(site.output, span),
            span: self.resolver.span(span),
        }
    }

    /// The call an adapter's binding `def_id` makes over values of `inputs`, giving `output`: the
    /// proof that it runs on the main thread, then the value the adapter holds, of the binding's
    /// type parameter, whose bound is the trait that stands for the protocol it gives.
    fn adapt(
        &self,
        def_id: DefId,
        adapting: Adapting,
        inputs: &[Ty<'tcx>],
        output: Ty<'tcx>,
        span: Span,
    ) -> Option<SwiftCall> {
        let resolver = self.resolver;
        let tcx = resolver.tcx;
        let declared = tcx
            .instantiate_bound_regions_with_erased(
                tcx.fn_sig(def_id)
                    .instantiate_identity()
                    .skip_normalization(),
            )
            .inputs()
            .to_vec();
        let adapted = declared.iter().find_map(|input| match input.kind() {
            TyKind::Param(param) => Some(*param),
            _ => None,
        });
        // The protocol of the trait that bounds the value's type.
        let protocol = adapted.and_then(|param| {
            tcx.param_env(def_id)
                .caller_bounds()
                .filter_map(|clause| clause.as_trait_clause())
                .map(|clause| tcx.instantiate_bound_regions_with_erased(clause))
                .filter(|clause| {
                    matches!(clause.self_ty().kind(), TyKind::Param(bounded) if *bounded == param)
                })
                .find_map(|clause| resolver.adapter_of(clause.def_id()))
        });
        let Some(protocol) = protocol else {
            resolver.error(
                span,
                "rydshift: an adapter is of a value whose type's bound is a trait that stands for a protocol of Swift's",
            );
            return None;
        };
        let mut operands = Vec::new();
        let mut on_main_thread = false;
        for (input, declared) in inputs.iter().zip(&declared) {
            match (resolver.apple_type_of(*input), declared.kind()) {
                (Some(SwiftHostType::MainThread), _) => {
                    on_main_thread = true;
                    operands.push(Operand::Token);
                }
                (_, TyKind::Param(_)) => operands.push(Operand::Conformer),
                _ => return self.unfitting_adapter(span),
            }
        }
        let gives = matches!(
            resolver.apple_type_of(output),
            Some(SwiftHostType::Existential { path, .. }) if path == protocol
        );
        if !gives
            || operands
                .iter()
                .filter(|operand| matches!(operand, Operand::Conformer))
                .count()
                != 1
        {
            return self.unfitting_adapter(span);
        }
        // An adapter is an object of the main actor's, which only the main thread makes.
        if !on_main_thread {
            resolver.error(
                span,
                format!(
                    "rydshift: `{}` runs on the main actor, and takes `MainThread`",
                    tcx.def_path_str(def_id)
                ),
            );
            return None;
        }
        Some(SwiftCall {
            operation: SwiftOperation::Adapt(protocol),
            operands,
            output: Conversion::Same,
            isolation: Isolation::MainActor,
            availability: adapting.availability,
            module: adapting.module,
        })
    }

    fn unfitting_adapter<T>(&self, span: Span) -> Option<T> {
        self.resolver.error(
            span,
            "rydshift: an adapter's binding takes `MainThread` and a value of its type parameter, and gives the protocol's `any`",
        );
        None
    }

    /// Whether a call of `def_id`, a method of a trait, may be made: a requirement of a protocol
    /// of Swift's is called only on a type whose impl writes it, since one an impl leaves out is
    /// the platform's alone. Reported at `span` where it may not.
    pub(in crate::resolve) fn requirement_reached(
        &self,
        def_id: DefId,
        target: Option<DefId>,
        span: Span,
    ) -> bool {
        let tcx = self.resolver.tcx;
        let Some(trait_def) = tcx.trait_of_assoc(def_id) else {
            return true;
        };
        if self.resolver.adapter_of(trait_def).is_none()
            || target.is_some_and(|target| tcx.impl_of_assoc(target).is_some())
        {
            return true;
        }
        self.resolver.error(
            span,
            format!(
                "rydshift: `{}` is a requirement of a protocol of Swift's, called where no impl that writes it is known: one an impl leaves out is the platform's alone",
                tcx.def_path_str(def_id)
            ),
        );
        false
    }
}
