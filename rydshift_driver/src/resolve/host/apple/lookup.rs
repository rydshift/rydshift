//! What a binding's types are to the platform: the Apple type a Rust type is, and the class, record,
//! option or result of one a binding is of.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{FloatTy, Ty, TyKind, Unnormalized};
use rustc_span::Span;
use rydshift_ir::host::swift::conformance::ConformanceKind;
use rydshift_ir::host::swift::{Conversion, Isolation, SwiftHostType, SwiftPath};
use rydshift_ir::std_item::{StdTrait, StdType};

use crate::resolve::body::BodyResolver;
use crate::resolve::host::attribute::{AppleItem, HostItem};
use crate::resolve::paths::std_path;
use crate::resolve::selection::std_trait_def;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The Apple type `ty` is, where it is one.
    pub(super) fn apple_type(&self, ty: Ty<'tcx>) -> Option<SwiftHostType> {
        match ty.peel_refs().kind() {
            TyKind::Adt(adt, _) => match self.resolver.host_item(adt.did()) {
                Some(HostItem::Apple(AppleItem::Type(kind))) => Some(kind),
                _ => None,
            },
            _ => None,
        }
    }

    /// How `ty`, `f64` inside options and slices, crosses where Swift measures it in `CGFloat`.
    pub(super) fn measured(&self, ty: Ty<'tcx>, span: Span) -> Option<Conversion> {
        let ty = ty.peel_refs();
        match ty.kind() {
            TyKind::Float(FloatTy::F64) => Some(Conversion::Measure),
            TyKind::Adt(adt, arguments)
                if StdType::parse(&std_path(self.resolver.tcx, adt.did()))
                    == Some(StdType::Option) =>
            {
                let held = arguments.types().next()?;
                Some(Conversion::Optional(Box::new(self.measured(held, span)?)))
            }
            TyKind::Slice(element) => Some(Conversion::Sequence(Box::new(
                self.measured(*element, span)?,
            ))),
            _ => {
                self.resolver.error(
                    span,
                    format!("rydshift: `measured` names an argument of `{ty}`, which holds no `f64` Swift measures in `CGFloat`"),
                );
                None
            }
        }
    }

    /// Whether `def_id` is a method of a trait that stands for a protocol a type conforms to
    /// itself, which every conformer has.
    pub(super) fn of_conformer(&self, def_id: DefId) -> bool {
        self.resolver
            .tcx
            .trait_of_assoc(def_id)
            .and_then(|trait_def| self.resolver.conformance_of(trait_def))
            .is_some_and(|(_, kind)| kind == ConformanceKind::Direct)
    }

    /// The type the impl of `def_id` is of, and where its members run: what an initializer, a
    /// static method or a static property is of.
    pub(super) fn owner(&self, def_id: DefId, span: Span) -> Option<(SwiftPath, Isolation)> {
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
                    | SwiftHostType::Available(_)
                    | SwiftHostType::Opaque { .. }
                    | SwiftHostType::Pending { .. },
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
    pub(super) fn record_of(&self, ty: Ty<'tcx>) -> Option<SwiftPath> {
        match ty.peel_refs().kind() {
            TyKind::Adt(adt, _) => match self.resolver.host_item(adt.did()) {
                Some(HostItem::Apple(AppleItem::Record(path))) => Some(path),
                _ => None,
            },
            _ => None,
        }
    }

    /// The class `ty` is.
    pub(super) fn class_of(&self, ty: Ty<'tcx>, span: Span) -> Option<SwiftPath> {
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
    pub(super) fn option_of(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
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

    /// Whether the binding `def_id` declares the parameter at `index` of a type parameter
    /// `Future` bounds: a Rust future, handed as the runtime's future of what it gives.
    pub(super) fn declares_future(&self, def_id: DefId, index: usize) -> bool {
        self.resolver
            .declared_generic(def_id, Some(index))
            .is_some_and(|declared| self.bounded_by_future(def_id, declared))
    }

    /// Whether the closure the binding `def_id` takes at `index`, `Box<dyn FnMut(..) -> F>`, is
    /// declared to give `F`, a type parameter `Future` bounds.
    pub(super) fn declares_future_output(&self, def_id: DefId, index: usize) -> bool {
        let tcx = self.resolver.tcx;
        let Some(TyKind::Adt(_, args)) = self
            .resolver
            .declared_generic(def_id, Some(index))
            .map(|declared| *declared.kind())
        else {
            return false;
        };
        let Some(TyKind::Dynamic(predicates, ..)) = args.types().next().map(|held| *held.kind())
        else {
            return false;
        };
        predicates
            .projection_bounds()
            .filter_map(|projection| {
                tcx.instantiate_bound_regions_with_erased(projection)
                    .term
                    .as_type()
            })
            .any(|output| self.bounded_by_future(def_id, output))
    }

    /// Whether `declared`, a type of the binding `def_id`'s signature, is a type parameter
    /// `Future` bounds.
    fn bounded_by_future(&self, def_id: DefId, declared: Ty<'tcx>) -> bool {
        let tcx = self.resolver.tcx;
        let TyKind::Param(param) = declared.kind() else {
            return false;
        };
        let future = std_trait_def(tcx, StdTrait::Future);
        tcx.param_env(def_id)
            .caller_bounds()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause))
            .any(|clause| {
                Some(clause.def_id()) == future
                    && matches!(clause.self_ty().kind(), TyKind::Param(bounded) if bounded == param)
            })
    }

    /// `T` of `Pending<T>`, what an operation Swift awaits gives.
    pub(super) fn awaited_of(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        match ty.kind() {
            TyKind::Adt(_, args)
                if matches!(self.apple_type(ty), Some(SwiftHostType::Pending { .. })) =>
            {
                args.types().next()
            }
            _ => None,
        }
    }

    /// `T` of `Result<T, Error>`, `Error` the Apple type of what Swift throws.
    pub(super) fn thrown(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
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
