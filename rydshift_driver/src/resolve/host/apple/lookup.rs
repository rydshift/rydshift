//! What a binding's types are to the platform: the Apple type a Rust type is, and the class, record,
//! option or result of one a binding is of.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{Ty, TyKind, Unnormalized};
use rustc_span::Span;
use rydshift_ir::host::swift::{Isolation, SwiftHostType, SwiftPath};
use rydshift_ir::std_item::StdType;

use crate::resolve::body::BodyResolver;
use crate::resolve::host::attribute::{AppleItem, HostItem};
use crate::resolve::paths::std_path;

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
                    | SwiftHostType::Opaque { .. },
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
