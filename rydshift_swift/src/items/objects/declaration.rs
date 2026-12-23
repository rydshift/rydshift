//! The existential protocol of a trait object and its witness-generic conformers.
//!
//! This module declares an object's protocol and namespace from the parts its children give:
//! `protocol` the protocol, `conformer` each holder's conformer, and the rest what those reach.

mod bounded;
mod conformer;
pub(crate) mod crossed;
mod erased;
mod formatting;
mod iterator;
mod member_bounds;
mod members;
pub(crate) mod placed;
mod protocol;
mod std_witnesses;
mod supertraits;
mod support;
mod viewed;
mod viewed_user;
mod witness;
pub(super) use witness::generics::{owner_member_index, owner_opened, witness_generic};

use rydshift_ir::generics::{GenericParamId, ParamOwner, Placeholder};
use rydshift_ir::item::RequirementCaller;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use self::std_witnesses::{any_witness, error_witness, format_witness};
use super::shape::{Formatted, ObjectMethod, ObjectShape, opened_object};
use super::viewed::ReachedStandard;
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::items::inout::requirement_place;
use crate::runtime::Runtime;
use crate::swift::{Declaration, Param, Type as SwiftType};

const GLUE: &str = "glue";
const VALUE_FIELD: &str = "value";
/// The `Rc` of the object a method taking `self: Rc<Self>` is called through, and its type.
const COUNTED: &str = "counted";
const COUNTED_OBJECT: &str = "CountedObject";

#[derive(Clone, Copy)]
pub(super) enum Holder {
    Boxed,
    Placed,
    Lent,
}

fn param(name: &str, ty: SwiftType) -> Param {
    Param {
        escaping: true,
        label: None,
        name: name.to_owned(),
        ty,
        inout: false,
    }
}

fn witness_value(witness: &SwiftType) -> SwiftType {
    witness.clone().member(VALUE, Vec::new())
}

pub(super) fn object_method_name(trait_name: &str, method: &str) -> String {
    format!("{trait_name}_{method}")
}

fn format_method_name(formatted: Formatted) -> &'static str {
    match formatted {
        Formatted::Display => "Display_fmt",
        Formatted::Debug => "Debug_fmt",
    }
}

pub(super) struct Signature {
    pub(super) params: Vec<(SwiftType, bool)>,
    pub(super) output: SwiftType,
}

/// The object of `shape` that fixes each of its members at the Swift name of the member.
fn associated_parameters(shape: &ObjectShape<'_>) -> TraitObject {
    opened_object(
        shape.symbol,
        &shape.associated,
        &shape.parameters,
        |_, associated| {
            Type::Parameter(GenericParamId {
                index: 0,
                name: associated.name.clone(),
                is_self: false,
                owner: ParamOwner::Placeholder(Placeholder::ObjectMember),
            })
        },
    )
}

/// A holder of a trait object being declared: which one, the witness of the impl it calls, the
/// associated types the object fixes, and where it is reported.
#[derive(Clone, Copy)]
struct Conformer<'a> {
    holder: Holder,
    witness: &'a SwiftType,
    opened: &'a TraitObject,
    place: SpanId,
    /// The `PartialOrd` supertraits the object views the value as, whose `PartialEq` impl the
    /// conformer is generic at.
    implied: &'a [ReachedStandard],
}

impl<'ir> SwiftCodegen<'ir> {
    pub(super) fn vtable_signature(
        &self,
        method: &ObjectMethod<'_>,
        shape: &ObjectShape<'_>,
        fixed: &TraitObject,
        span: Option<SpanId>,
    ) -> Option<Signature> {
        let mut params = Vec::new();
        for (position, ty) in method.method.params.iter().enumerate().skip(1) {
            let passed = requirement_place(method.method, position);
            params.push((
                self.object_member_type(
                    shape,
                    (method.method.symbol, passed.unwrap_or(ty)),
                    fixed,
                    passed.is_some(),
                    span,
                )?,
                passed.is_some(),
            ));
        }
        if method.method.caller == RequirementCaller::Tracked {
            params.push((Runtime::Location.ty(Vec::new()), false));
        }
        let output = (method.method.symbol, &method.method.output);
        let output = self.object_member_type(shape, output, fixed, false, span)?;
        Some(Signature { params, output })
    }

    pub(super) fn object_declaration(&self, shape: &ObjectShape<'ir>) -> Option<Vec<Declaration>> {
        let span = self.symbol_span(shape.symbol);
        let Some(place) = span else {
            self.error_unplaced("rydshift: a trait with no place in the source");
            return None;
        };
        let (_, namespace_name) = self.object_name(shape.symbol, span)?;
        let (_, protocol_name) = self.object_protocol_name(shape.symbol, span)?;
        let trait_name = self.object_trait_name(shape.symbol)?;
        let opened = associated_parameters(shape);
        let object = self.object_type_of(&opened, span)?;
        // The protocol and its conformers name the witness of a bound of an associated type as an
        // associated type of the protocol's.
        let member_bounds = self.object_member_bounds(shape, &opened)?;
        let mut witnesses = Self::member_bound_witnesses(&member_bounds);
        witnesses.extend(self.supertrait_member_witnesses(shape, &opened, place)?);
        let (protocol, mut namespace_members) = self.with_member_witnesses(witnesses, || {
            let protocol = self.object_protocol_declaration(
                shape,
                protocol_name,
                &trait_name,
                &opened,
                place,
            )?;
            let mut conformers = Vec::new();
            for holder in [Holder::Boxed, Holder::Placed, Holder::Lent] {
                conformers.push(self.object_conformer(shape, holder, &opened, place)?);
            }
            Some((protocol, conformers))
        })?;
        if shape.complete {
            // The object's witnesses are generic at the impl of each bound of an associated type or
            // a parameter.
            let witnesses = self.object_witness_bound_generics(shape, place)?;
            let declared = self.with_member_witnesses(witnesses, || {
                let mut declared = vec![self.object_witness_declaration(shape, span)?];
                declared.extend(self.supertrait_witnesses(shape, place)?);
                Some(declared)
            })?;
            namespace_members.extend(declared);
        }
        for formatted in &shape.formats {
            namespace_members.push(format_witness(*formatted, &object, shape));
        }
        namespace_members.extend(self.iterator_view(shape, &object, &opened, place)?);
        namespace_members.extend(self.object_views(shape, &object, &opened, place)?);
        if shape.errors {
            namespace_members.push(error_witness(&object, shape));
        }
        if self.object_holds_any(shape) {
            namespace_members.push(any_witness(&object, shape));
        }
        Some(vec![
            protocol,
            Declaration::Namespace {
                name: namespace_name,
                members: namespace_members,
            },
        ])
    }
}
