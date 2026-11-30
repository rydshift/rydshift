//! Algebraic data type definitions.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::layout::IntegerExt;
use rustc_middle::ty::util::IntTypeExt;
use rustc_middle::ty::{GenericArgs, TyKind};
use rydshift_ir::adt::{
    Adt, AdtKind, Discriminant, Field, Fields, Opaque, Representation, Variant,
};
use rydshift_ir::types::{IntType, Type};

use super::super::Resolver;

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
    let span = tcx.def_span(def_id);
    let definition = tcx.adt_def(def_id);
    let projections = resolver
        .adt_projections(definition)
        .iter()
        .map(|projection| resolver.resolve_type(*projection, span))
        .chain(
            resolver
                .adt_contents(definition)
                .iter()
                .filter_map(|(trait_def, ty)| resolver.content(*trait_def, *ty, span)),
        )
        .collect();
    Some(Adt {
        symbol: resolver.symbol_of(def_id.to_def_id())?,
        destructor,
        generics: resolver.generics(def_id.to_def_id()),
        projections,
        representation,
        reachable: tcx.effective_visibilities(()).is_reachable(def_id),
    })
}

/// The variants of the struct or enum `def_id`, and each one's fields.
fn fields(resolver: &Resolver<'_>, def_id: LocalDefId) -> Fields {
    let tcx = resolver.tcx;
    let definition = tcx.adt_def(def_id);
    let identity = GenericArgs::identity_for_item(tcx, def_id);
    let span = tcx.def_span(def_id);
    let discriminant = match resolver.resolve_type(definition.repr().discr_type().to_ty(tcx), span)
    {
        Type::Int(int) => int,
        _ => {
            resolver.error(
                span,
                "rydshift: the discriminant of this type is not an integer",
            );
            IntType::Isize
        }
    };
    let discriminants: Vec<Discriminant> = if definition.is_enum() {
        definition
            .discriminants(tcx)
            .map(|(_, value)| match value.ty.kind() {
                TyKind::Int(int) => {
                    let signed = rustc_abi::Integer::from_int_ty(&tcx, *int)
                        .size()
                        .sign_extend(value.val);
                    Discriminant {
                        magnitude: signed.unsigned_abs(),
                        negative: signed < 0,
                    }
                }
                _ => Discriminant {
                    magnitude: value.val,
                    negative: false,
                },
            })
            .collect()
    } else {
        Vec::new()
    };
    let variants = definition
        .variants()
        .iter()
        .enumerate()
        .map(|(index, variant)| Variant {
            name: variant.name.as_str().to_string(),
            discriminant: discriminants.get(index).copied().unwrap_or(Discriminant {
                magnitude: 0,
                negative: false,
            }),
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
        discriminant,
        variants,
    }
}
