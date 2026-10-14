//! Algebraic data type definitions.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::GenericArgs;

use super::super::Resolver;
use crate::ir::adt::{Adt, AdtKind, Field, Variant};

pub(super) fn resolve_adt(resolver: &Resolver<'_>, def_id: LocalDefId) -> Option<Adt> {
    let tcx = resolver.tcx;
    if resolver.is_set_aside(def_id.to_def_id()) {
        return None;
    }
    let definition = tcx.adt_def(def_id);
    let identity = GenericArgs::identity_for_item(tcx, def_id);
    let variants = definition
        .variants()
        .iter()
        .map(|variant| Variant {
            name: variant.name.as_str().to_string(),
            fields: variant
                .fields
                .iter()
                .map(|field| Field {
                    name: field
                        .name
                        .as_str()
                        .parse::<usize>()
                        .err()
                        .map(|_| field.name.as_str().to_string()),
                    ty: resolver.resolve_type(
                        field.ty(tcx, identity).skip_normalization(),
                        tcx.def_span(field.did),
                    ),
                })
                .collect(),
        })
        .collect();
    Some(Adt {
        symbol: resolver.symbol_of(def_id.to_def_id())?,
        destructor: tcx
            .adt_destructor(def_id.to_def_id())
            .and_then(|destructor| resolver.symbol_of(destructor.did)),
        generics: resolver.generics(def_id.to_def_id()),
        kind: if definition.is_struct() {
            AdtKind::Struct
        } else {
            AdtKind::Enum
        },
        variants,
        reachable: tcx.effective_visibilities(()).is_reachable(def_id),
    })
}
