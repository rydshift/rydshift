//! How a value of a Rust type crosses to Swift and back, read off rustc's type where an Apple
//! binding is called.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, GenericArgsRef, IntTy, Ty, TyKind, UintTy};
use rustc_span::Span;
use rydshift_ir::host::CallbackKind;
use rydshift_ir::host::swift::{Conversion, Delivery, RecordMember, SwiftHostType};
use rydshift_ir::std_item::StdType;

use crate::resolve::Resolver;
use crate::resolve::host::attribute::{AppleItem, HostItem};
use crate::resolve::paths::std_path;

impl<'tcx> Resolver<'tcx> {
    /// How a value of `ty` crosses to Swift, or `None` once it is reported that it cannot.
    pub(super) fn swift_conversion(&self, ty: Ty<'tcx>, span: Span) -> Option<Conversion> {
        let ty = self.normalized(ty);
        if self.platform_alias(ty).is_some() {
            return Some(Conversion::Same);
        }
        Some(match ty.kind() {
            TyKind::Tuple(fields) if fields.is_empty() => Conversion::Unit,
            // Swift has no tuple of one part.
            TyKind::Tuple(fields) if fields.len() == 1 => return self.crosses_not(ty, span),
            TyKind::Tuple(fields) => Conversion::Tuple(
                fields
                    .iter()
                    .map(|field| self.swift_conversion(field, span))
                    .collect::<Option<_>>()?,
            ),
            TyKind::Bool | TyKind::Float(_) => Conversion::Same,
            TyKind::Uint(UintTy::Usize) => Conversion::Count,
            TyKind::Int(IntTy::I128) | TyKind::Uint(UintTy::U128) => {
                return self.crosses_not(ty, span);
            }
            TyKind::Char => Conversion::Char,
            TyKind::Int(_) | TyKind::Uint(_) => Conversion::Same,
            TyKind::Str => Conversion::Text,
            TyKind::Ref(_, pointee, ty::Mutability::Not) => {
                self.swift_conversion(*pointee, span)?
            }
            TyKind::Slice(element) => self.swift_sequence(*element, span)?,
            // A value Swift's generic code holds as Rust's representation of it crosses as
            // itself, in a sequence or an optional too.
            TyKind::Param(_) => Conversion::Same,
            TyKind::Adt(adt, args) => return self.swift_adt(adt.did(), args, ty, span),
            _ => return self.crosses_not(ty, span),
        })
    }

    /// What a sequence of `element` crosses as: `Data` of bytes, an array of anything else.
    fn swift_sequence(&self, element: Ty<'tcx>, span: Span) -> Option<Conversion> {
        if matches!(self.normalized(element).kind(), TyKind::Uint(UintTy::U8)) {
            return Some(Conversion::Data);
        }
        Some(Conversion::Sequence(Box::new(
            self.swift_conversion(element, span)?,
        )))
    }

    fn swift_adt(
        &self,
        did: DefId,
        args: GenericArgsRef<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<Conversion> {
        match self.host_item(did) {
            Some(HostItem::Apple(item)) => return self.apple_adt(item, did, ty, span),
            Some(HostItem::Rejected) => return None,
            Some(HostItem::Web(_)) | None => {}
        }
        if self.is_user(did) {
            return self.crosses_not(ty, span);
        }
        let first = args.types().next();
        match (StdType::parse(&std_path(self.tcx, did)), first) {
            (Some(StdType::String), _) => Some(Conversion::Text),
            (Some(StdType::Option), Some(inner)) => Some(Conversion::Optional(Box::new(
                self.swift_conversion(inner, span)?,
            ))),
            (Some(StdType::Vec), Some(element)) => self.swift_sequence(element, span),
            _ => self.crosses_not(ty, span),
        }
    }

    /// A type of the crate's that an Apple attribute says how it crosses.
    fn apple_adt(
        &self,
        item: AppleItem,
        did: DefId,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<Conversion> {
        let adt = self.tcx.adt_def(did);
        match item {
            AppleItem::Type(
                SwiftHostType::Class { .. }
                | SwiftHostType::Existential { .. }
                | SwiftHostType::Structure { .. }
                | SwiftHostType::Error
                | SwiftHostType::Opaque { .. },
            ) => Some(Conversion::Same),
            // A proof is handed to nothing but where a binding takes it, and a future of what
            // Swift awaits is Rust's alone.
            AppleItem::Type(
                SwiftHostType::Platform
                | SwiftHostType::MainThread
                | SwiftHostType::Available(_)
                | SwiftHostType::Pending { .. },
            ) => self.crosses_not(ty, span),
            AppleItem::Raw { platform, kind } => {
                let field = adt.all_fields().next();
                let raw = field.map(|field| {
                    self.normalized(
                        self.tcx
                            .type_of(field.did)
                            .instantiate_identity()
                            .skip_normalization(),
                    )
                });
                if !adt.is_struct()
                    || adt.all_fields().count() != 1
                    || !raw
                        .is_some_and(|raw| matches!(raw.kind(), TyKind::Int(_) | TyKind::Uint(_)))
                {
                    self.error(
                        span,
                        format!(
                            "rydshift: `{ty}` holds a raw value, and is a struct of one integer"
                        ),
                    );
                    return None;
                }
                Some(Conversion::Raw {
                    adt: self.symbol_of(did)?,
                    platform,
                    kind,
                })
            }
            AppleItem::Cases(platform) => {
                let mut cases = Vec::new();
                for variant in adt.variants() {
                    match (self.host_item(variant.def_id), variant.fields.is_empty()) {
                        (Some(HostItem::Apple(AppleItem::Case(case))), true) => cases.push(case),
                        (Some(HostItem::Rejected), _) => return None,
                        _ => {
                            self.error(
                                self.tcx.def_span(variant.def_id),
                                "rydshift: a variant of cases holds nothing and names its case: `rydshift_tool::apple(case = \"..\")`",
                            );
                            return None;
                        }
                    }
                }
                Some(Conversion::Cases {
                    adt: self.symbol_of(did)?,
                    platform,
                    cases,
                })
            }
            AppleItem::Record(platform) => {
                let mut members = Vec::new();
                for (index, field) in adt.all_fields().enumerate() {
                    let name = match self.host_item(field.did) {
                        Some(HostItem::Apple(AppleItem::Member(name))) => name,
                        Some(HostItem::Rejected) => return None,
                        _ => {
                            self.error(
                                self.tcx.def_span(field.did),
                                "rydshift: a field of a record names its member: `rydshift_tool::apple(member = \"..\")`",
                            );
                            return None;
                        }
                    };
                    let field_ty = self
                        .tcx
                        .type_of(field.did)
                        .instantiate_identity()
                        .skip_normalization();
                    members.push(RecordMember {
                        field: index,
                        name,
                        conversion: self.swift_conversion(field_ty, span)?,
                    });
                }
                Some(Conversion::Record {
                    adt: self.symbol_of(did)?,
                    platform,
                    members,
                })
            }
            AppleItem::Case(_)
            | AppleItem::Member(_)
            | AppleItem::Binding(_)
            | AppleItem::Adapting(_)
            | AppleItem::Conformance { .. }
            | AppleItem::Requirement { .. } => self.crosses_not(ty, span),
        }
    }
}

impl<'tcx> Resolver<'tcx> {
    /// `Box<dyn FnMut(A) -> R>`, a closure the platform calls, which `delivery` says when and
    /// `gives` what its value is to the platform: `Some(None)` where `ty` is no closure, and
    /// `None` once what does not fit is reported.
    pub(super) fn swift_callback(
        &self,
        ty: Ty<'tcx>,
        delivery: Option<Delivery>,
        gives: Gives,
        span: Span,
    ) -> Option<Option<Conversion>> {
        let ty = self.normalized(ty);
        let TyKind::Adt(adt, args) = ty.kind() else {
            return Some(None);
        };
        if self.is_user(adt.did())
            || StdType::parse(&std_path(self.tcx, adt.did())) != Some(StdType::Box)
        {
            return Some(None);
        }
        let Some(TyKind::Dynamic(predicates, ..)) = args.types().next().map(Ty::kind) else {
            return Some(None);
        };
        let Some(principal) = predicates.principal() else {
            return Some(None);
        };
        let principal = self.tcx.instantiate_bound_regions_with_erased(principal);
        let kind = match self.tcx.fn_trait_kind_from_def_id(principal.def_id) {
            Some(ty::ClosureKind::Fn) => CallbackKind::Shared,
            Some(ty::ClosureKind::FnMut) => CallbackKind::Exclusive,
            Some(ty::ClosureKind::FnOnce) => CallbackKind::Once,
            None => return Some(None),
        };
        let Some(delivery) = delivery else {
            self.error(
                span,
                "rydshift: a binding that takes a closure says when the platform calls it: `callback = \"during\"`, `\"main\"` or `\"hopped\"`",
            );
            return None;
        };
        let Some(TyKind::Tuple(inputs)) = principal.args.types().next().map(Ty::kind) else {
            return self.crosses_not(ty, span).map(Some);
        };
        // `dyn FnMut(A)` always says its output, `()` when it writes none.
        let Some(output) = predicates.projection_bounds().find_map(|projection| {
            self.tcx
                .instantiate_bound_regions_with_erased(projection)
                .term
                .as_type()
        }) else {
            return self.crosses_not(ty, span).map(Some);
        };
        let mut arguments = Vec::new();
        for input in *inputs {
            // What the platform hands a closure becomes Rust's: it is taken by value.
            if input.is_ref() {
                self.error(
                    span,
                    format!("rydshift: a closure the platform calls takes what it is handed by value, and not `{input}`"),
                );
                return None;
            }
            if delivery == Delivery::Hopped && self.is_apple_class(input) {
                self.error(
                    span,
                    format!("rydshift: a closure the platform calls on another thread takes only what Swift can send there, and not `{input}`, a class's"),
                );
                return None;
            }
            arguments.push(self.swift_conversion(input, span)?);
        }
        let output = self.normalized(output);
        if delivery == Delivery::Hopped && !output.is_unit() {
            self.error(
                span,
                format!("rydshift: a closure the platform calls on another thread gives nothing back, and not `{output}`"),
            );
            return None;
        }
        let output = match gives {
            Gives::Converted => self.swift_conversion(output, span)?,
            Gives::Future => Conversion::Future,
        };
        Some(Some(Conversion::Callback {
            kind,
            delivery,
            arguments,
            output: Box::new(output),
        }))
    }

    /// Whether `ty` is an Apple class, a handle no other thread may be handed.
    fn is_apple_class(&self, ty: Ty<'tcx>) -> bool {
        matches!(
            self.normalized(ty).kind(),
            TyKind::Adt(adt, _) if matches!(
                self.host_item(adt.did()),
                Some(HostItem::Apple(AppleItem::Type(SwiftHostType::Class { .. })))
            )
        )
    }
}

/// What the value a closure the platform calls gives is to the platform.
#[derive(Clone, Copy)]
pub(super) enum Gives {
    /// Converted as a binding's own value is.
    Converted,
    /// A Rust future, the runtime's future of it.
    Future,
}
