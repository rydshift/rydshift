//! A protocol of Swift's that a trait stands for: its requirements, each a method of the trait the
//! platform calls, and what an impl of the trait must be to conform, through an adapter or itself.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{GenericArgs, Ty, TyKind, TypeVisitableExt, TypingEnv};
use rustc_span::Span;
use rydshift_ir::call::ConstArgument;
use rydshift_ir::host::swift::conformance::{
    BuilderTypes, ConformanceKind, RequirementAccess, SwiftConformance, SwiftRequirement,
};
use rydshift_ir::host::swift::{Conversion, Operand, SwiftHostType, SwiftPath};
use rydshift_ir::host::{HostPlatform, HostProtocol};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use crate::resolve::Resolver;
use crate::resolve::host::attribute::{AppleItem, HostItem};
use crate::resolve::paths::std_path;

impl<'tcx> Resolver<'tcx> {
    /// The protocol of Swift's the trait `def_id` stands for, and how an impl conforms to it,
    /// where its attribute says it is one.
    pub(in crate::resolve) fn conformance_of(
        &self,
        def_id: DefId,
    ) -> Option<(SwiftPath, ConformanceKind)> {
        match self.host_item(def_id)? {
            HostItem::Apple(AppleItem::Conformance { protocol, kind, .. }) => {
                Some((protocol, kind))
            }
            HostItem::Apple(_) | HostItem::Web(_) | HostItem::Rejected => None,
        }
    }

    /// The type of the impl `impl_id`, with each of the impl's type parameters that a protocol a
    /// type conforms to itself bounds made `()`: what that bound already holds to having no drop
    /// glue and changing behind no shared reference.
    fn with_conformers_met(&self, impl_id: LocalDefId) -> Ty<'tcx> {
        let tcx = self.tcx;
        let bounded: Vec<u32> = tcx
            .param_env(impl_id)
            .caller_bounds()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause))
            .filter(|clause| {
                matches!(
                    self.conformance_of(clause.def_id()),
                    Some((_, ConformanceKind::Direct))
                )
            })
            .filter_map(|clause| match clause.self_ty().kind() {
                TyKind::Param(param) => Some(param.index),
                _ => None,
            })
            .collect();
        let identity = GenericArgs::identity_for_item(tcx, impl_id);
        let args = tcx.mk_args_from_iter(identity.iter().map(|argument| {
            match argument.as_type().map(|ty| *ty.kind()) {
                Some(TyKind::Param(param)) if bounded.contains(&param.index) => {
                    tcx.types.unit.into()
                }
                _ => argument,
            }
        }));
        tcx.type_of(impl_id)
            .instantiate(tcx, args)
            .skip_normalization()
    }

    /// Whether the parameter at `index` of the binding `def_id` is declared of a type parameter
    /// bounded by a trait that stands for a protocol a type conforms to itself: any value that
    /// conforms, which Swift takes as itself.
    pub(in crate::resolve) fn conforms_directly(
        &self,
        def_id: DefId,
        index: usize,
    ) -> Option<(DefId, rydshift_ir::symbol::SymbolId)> {
        let tcx = self.tcx;
        let declared = tcx
            .instantiate_bound_regions_with_erased(
                tcx.fn_sig(def_id)
                    .instantiate_identity()
                    .skip_normalization(),
            )
            .inputs()
            .get(index)
            .map(|input| input.peel_refs());
        let Some(TyKind::Param(param)) = declared.map(|declared| *declared.kind()) else {
            return None;
        };
        tcx.param_env(def_id)
            .caller_bounds()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause))
            .filter(|clause| matches!(clause.self_ty().kind(), TyKind::Param(bounded) if *bounded == param))
            .find_map(|clause| {
                let direct = matches!(
                    self.conformance_of(clause.def_id()),
                    Some((_, ConformanceKind::Direct))
                );
                direct
                    .then(|| self.symbol_of(clause.def_id()).map(|symbol| (clause.def_id(), symbol)))
                    .flatten()
            })
    }

    /// Whether the direct Swift conformer of `impl_id` needs reference identity because its Rust
    /// value has drop glue or can change behind a shared reference.
    pub(in crate::resolve) fn boxed_conformer(&self, impl_id: LocalDefId) -> bool {
        let tcx = self.tcx;
        let direct = tcx.impl_opt_trait_ref(impl_id).is_some_and(|trait_ref| {
            matches!(
                self.conformance_of(trait_ref.skip_binder().def_id),
                Some((_, ConformanceKind::Direct))
            )
        });
        if !direct || self.is_platform_conformance(impl_id) {
            return false;
        }
        let typing_env = TypingEnv::post_analysis(tcx, impl_id);
        let self_ty = self.with_conformers_met(impl_id);
        let generics = self.generics(impl_id.to_def_id());
        let resolved = self.resolve_type(
            tcx.type_of(impl_id)
                .instantiate_identity()
                .skip_normalization(),
            tcx.def_span(impl_id),
        );
        // The type itself, for every value of each of its parameters: its type arguments are the
        // impl's own in order, and its const arguments distinct parameters.
        let own = matches!(&resolved, Type::Adt(_, arguments, constants)
            if arguments.len() == generics.params.len()
                && generics.params.iter().zip(arguments).all(|(declared, given)| {
                    matches!(given, Type::Parameter(id) if *id == declared.id)
                })
                && ConstArgument::distinct_parameters(constants));
        let implemented = tcx
            .impl_opt_trait_ref(impl_id)
            .map(|trait_ref| trait_ref.skip_binder().def_id);
        let boxed_for_bound = tcx
            .param_env(impl_id)
            .caller_bounds()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause))
            .any(|clause| {
                if Some(clause.def_id()) == implemented
                    || matches!(
                        self.conformance_of(clause.def_id()),
                        Some((_, ConformanceKind::Direct))
                    )
                {
                    return false;
                }
                !StdTrait::parse(&std_path(tcx, clause.def_id()))
                    .is_some_and(|std_trait| std_trait.is_marker())
            });
        self_ty.needs_drop(tcx, typing_env)
            || !self_ty.is_freeze(tcx, typing_env)
            || !own
            || boxed_for_bound
    }

    /// Whether the impl `impl_id` is the platform's own conformance of one of its types to a
    /// protocol of Swift's, which the bindings declare so that native code type-checks: the type
    /// conforms already, and nothing of the impl is translated.
    pub(in crate::resolve) fn is_platform_conformance(&self, impl_id: LocalDefId) -> bool {
        let tcx = self.tcx;
        let Some(trait_ref) = tcx.impl_opt_trait_ref(impl_id) else {
            return false;
        };
        let trait_def = trait_ref.skip_binder().def_id;
        let direct = matches!(
            self.conformance_of(trait_def),
            Some((_, ConformanceKind::Direct))
        );
        let self_ty = tcx
            .type_of(impl_id)
            .instantiate_identity()
            .skip_normalization();
        // Content a builder makes conform, a tuple, `()` or an optional, conforms as it makes it.
        let built = self.builder_of(trait_def).is_some()
            && match self_ty.kind() {
                TyKind::Tuple(_) => true,
                TyKind::Adt(adt, _) => {
                    StdType::parse(&std_path(tcx, adt.did())) == Some(StdType::Option)
                }
                _ => false,
            };
        direct
            && (built
                || matches!(self_ty.kind(), TyKind::Adt(adt, _) if self.is_host_type(adt.did())))
    }

    /// What the builders of the protocol the trait `def_id` stands for make of tuples and `()`,
    /// where it has builders.
    pub(in crate::resolve) fn builder_of(&self, def_id: DefId) -> Option<BuilderTypes> {
        match self.host_item(def_id)? {
            HostItem::Apple(AppleItem::Conformance { builder, .. }) => builder,
            HostItem::Apple(_) | HostItem::Web(_) | HostItem::Rejected => None,
        }
    }

    /// What a builder makes of the type parameter `param` of the item `def_id`, where a protocol
    /// with builders bounds it.
    pub(in crate::resolve) fn param_builder(
        &self,
        def_id: DefId,
        param: rustc_middle::ty::ParamTy,
    ) -> Option<BuilderTypes> {
        let tcx = self.tcx;
        tcx.param_env(def_id)
            .caller_bounds()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause))
            .filter(|clause| matches!(clause.self_ty().kind(), TyKind::Param(bounded) if *bounded == param))
            .find_map(|clause| self.builder_of(clause.def_id()))
    }

    /// The type the binding `def_id` declares the parameter at `index` of, or with `None` what it
    /// gives, where it is of a type parameter: a value Swift's generic code holds as Rust's
    /// representation of it, which crosses as itself whatever the type is, in a sequence or an
    /// optional too.
    pub(in crate::resolve) fn declared_generic(
        &self,
        def_id: DefId,
        index: Option<usize>,
    ) -> Option<Ty<'tcx>> {
        let tcx = self.tcx;
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate_identity()
                .skip_normalization(),
        );
        let declared = match index {
            Some(index) => signature.inputs().get(index).copied(),
            None => Some(signature.output()),
        }?;
        declared.has_param().then_some(declared)
    }

    /// What a builder makes of the parameter at `index` of the binding `def_id`, where it is
    /// declared of a type parameter a protocol with builders bounds.
    pub(in crate::resolve) fn declared_builder(
        &self,
        def_id: DefId,
        index: usize,
    ) -> Option<BuilderTypes> {
        let tcx = self.tcx;
        let declared = *tcx
            .instantiate_bound_regions_with_erased(
                tcx.fn_sig(def_id)
                    .instantiate_identity()
                    .skip_normalization(),
            )
            .inputs()
            .get(index)?;
        match declared.kind() {
            TyKind::Param(param) => self.param_builder(def_id, *param),
            _ => None,
        }
    }

    /// The protocol of Swift's the trait `def_id` stands for, where an impl conforms to it
    /// through an adapter.
    pub(in crate::resolve) fn adapter_of(&self, def_id: DefId) -> Option<SwiftPath> {
        match self.conformance_of(def_id)? {
            (protocol, ConformanceKind::Adapter) => Some(protocol),
            (_, ConformanceKind::Direct) => None,
        }
    }

    /// The protocol the trait `def_id` stands for, with how the platform calls each of its
    /// methods, where it is one: `None` where it is not, and `Some(None)` once what does not fit
    /// is reported.
    pub(in crate::resolve) fn host_protocol(
        &self,
        def_id: LocalDefId,
    ) -> Option<Option<HostProtocol>> {
        let (protocol, kind) = self.conformance_of(def_id.to_def_id())?;
        let span = self.tcx.def_span(def_id);
        if !self.reaches(HostPlatform::Apple, def_id.to_def_id(), span) {
            return Some(None);
        }
        let mut requirements = Vec::new();
        for associated in self.tcx.associated_items(def_id).in_definition_order() {
            // What a requirement gives as `impl View` is the method's own.
            if associated.is_impl_trait_in_trait() {
                continue;
            }
            let method = associated.def_id;
            // A binding of a protocol a type conforms to itself is an operation every conformer
            // has (a modifier of SwiftUI's), which a call names, and no requirement it writes.
            if kind == ConformanceKind::Direct
                && matches!(
                    self.host_item(method),
                    Some(HostItem::Apple(AppleItem::Binding(_)))
                )
            {
                continue;
            }
            if self.tcx.def_kind(method) != DefKind::AssocFn {
                self.error(
                    self.tcx.def_span(method),
                    "rydshift: a trait that stands for a protocol of Swift's has only the protocol's requirements",
                );
                return Some(None);
            }
            let Some(requirement) = self.requirement(method, kind) else {
                return Some(None);
            };
            requirements.push(requirement);
        }
        Some(Some(HostProtocol::Swift(SwiftConformance {
            protocol,
            kind,
            builder: self.builder_of(def_id.to_def_id()),
            requirements,
        })))
    }

    /// How the platform calls `method`, a requirement: on the conformer, or to make one where it
    /// is an initializer, handing it the proof that it runs on the main thread and each argument
    /// as Rust's, and taking back what it gives.
    fn requirement(&self, method: DefId, kind: ConformanceKind) -> Option<SwiftRequirement> {
        let tcx = self.tcx;
        let span = tcx.def_span(method);
        let item = self.host_item(method);
        // An attribute that meant nothing is reported already.
        if matches!(item, Some(HostItem::Rejected)) {
            return None;
        }
        let Some(HostItem::Apple(AppleItem::Requirement { spelled, access })) = item else {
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
        let is_self = |ty: Ty<'tcx>| matches!(ty.kind(), TyKind::Param(param) if param.index == 0);
        let mut inputs = signature.inputs().iter();
        let mut operands = Vec::new();
        // An initializer makes the conformer of the proofs it takes alone.
        if access == RequirementAccess::Initializer {
            if kind == ConformanceKind::Adapter {
                self.error(
                    span,
                    "rydshift: an adapter is made by `new`, and meets no initializer of its protocol",
                );
                return None;
            }
            if !is_self(signature.output()) || !spelled.labels.is_empty() {
                self.error(
                    span,
                    "rydshift: a requirement that is an initializer takes its proofs alone and gives `Self`",
                );
                return None;
            }
        } else {
            let shared_self = inputs.next().is_some_and(|receiver| match receiver.kind() {
                TyKind::Ref(_, pointee, rustc_middle::ty::Mutability::Not) => is_self(*pointee),
                _ => false,
            });
            if !shared_self {
                self.error(
                    span,
                    "rydshift: a requirement is a method of `&self`: the platform may call the adapter again while it runs",
                );
                return None;
            }
            operands.push(Operand::Conformer);
        }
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
                    | SwiftHostType::Error
                    | SwiftHostType::Opaque { .. }
                    | SwiftHostType::Pending { .. },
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
        self.check_platform_opaque(method, span);
        let output = signature.output();
        let conversion = if access == RequirementAccess::Initializer {
            Conversion::Same
        } else {
            self.swift_conversion(output, span)?
        };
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
            access,
            operands,
            output: conversion,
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
    pub(super) fn apple_type_of(&self, ty: Ty<'tcx>) -> Option<SwiftHostType> {
        match ty.peel_refs().kind() {
            TyKind::Adt(adt, _) => match self.host_item(adt.did())? {
                HostItem::Apple(AppleItem::Type(kind)) => Some(kind),
                HostItem::Apple(_) | HostItem::Web(_) | HostItem::Rejected => None,
            },
            _ => None,
        }
    }

    /// Whether the impl `impl_id`, of a trait that stands for a protocol of Swift's, can conform
    /// to it: an adapter is one class, holding a value of one type of the crate's, and a type that
    /// conforms itself is one Swift copies as it likes, which neither Rust's drop nor its clone
    /// is part of, and which a change behind a shared reference would leave each copy apart.
    pub(in crate::resolve) fn check_conformance(&self, impl_id: LocalDefId) {
        let tcx = self.tcx;
        let Some(trait_ref) = tcx.impl_opt_trait_ref(impl_id) else {
            return;
        };
        let trait_def = trait_ref.skip_binder().def_id;
        let Some((protocol, kind)) = self.conformance_of(trait_def) else {
            return;
        };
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
        let trait_name = tcx.def_path_str(trait_def);
        match kind {
            ConformanceKind::Adapter => {
                if !of_crate {
                    self.error(
                        span,
                        format!(
                            "rydshift: an impl of `{trait_name}`, which stands for a protocol of Swift's, is of one type of the crate's"
                        ),
                    );
                }
            }
            ConformanceKind::Direct => {
                if self.is_platform_conformance(impl_id) {
                    return;
                }
                let _ = protocol;
            }
        }
    }
}
