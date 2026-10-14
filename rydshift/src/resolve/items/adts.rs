//! Algebraic data type definitions.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::GenericArgs;

use super::super::Resolver;
use crate::ir::adt::{Adt, AdtKind, Field, Fields, Opaque, Representation, Variant};

pub(super) fn resolve_adt(resolver: &Resolver<'_>, def_id: LocalDefId) -> Option<Adt> {
    let tcx = resolver.tcx;
    let representation = match resolver.opaque(def_id.to_def_id()) {
        Some(drop) => Representation::Opaque(Opaque { drop: drop.clone() }),
        None if resolver.is_set_aside(def_id.to_def_id()) => return None,
        // The IR has fields for structs and enums only: a union's values stay in an island.
        None if tcx.adt_def(def_id).is_union() => {
            resolver.error(
                tcx.def_span(def_id),
                "rydshift: a union is translated only where its values stay in an island",
            );
            return None;
        }
        None => Representation::Fields(fields(resolver, def_id)),
    };
    // The island runs the destructor of a value that stays in it.
    let destructor = match representation {
        Representation::Fields(_) => tcx
            .adt_destructor(def_id.to_def_id())
            .and_then(|destructor| resolver.symbol_of(destructor.did)),
        Representation::Opaque(_) => None,
    };
    Some(Adt {
        symbol: resolver.symbol_of(def_id.to_def_id())?,
        destructor,
        generics: resolver.generics(def_id.to_def_id()),
        representation,
        reachable: tcx.effective_visibilities(()).is_reachable(def_id),
    })
}

/// The variants of the struct or enum `def_id`, and each one's fields.
fn fields(resolver: &Resolver<'_>, def_id: LocalDefId) -> Fields {
    let tcx = resolver.tcx;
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
    Fields {
        kind: if definition.is_struct() {
            AdtKind::Struct
        } else {
            AdtKind::Enum
        },
        variants,
    }
}
