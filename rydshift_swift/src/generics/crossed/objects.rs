//! A trait object of a trait of the crate's crossing a call, where it names a closure the two
//! sides hold otherwise: the module's conformer of the trait's object protocol, generic at the
//! types the side it reaches holds the object's members as and at the original's, made of the
//! original and of a closure crossing each value a requirement takes or gives that names a member
//! (`items/objects/declaration/crossed.rs`). The original is dropped where the conformer is.

use rydshift_ir::body::ObjectProofs;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::remade::named_bound;
use super::{CROSSING, Held, Instantiation, Toward};
use crate::body::Lowering;
use crate::generics::callables::callable;
use crate::generics::handed::iterated::converted::ImplForm;
use crate::generics::proofs::Taken;
use crate::items::objects::{Bounded, CrossingWay, ORIGINAL, Slot, SlotKind};
use crate::runtime::Runtime;
use crate::swift::{Argument, Cast, Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::iterators::yielded;

/// What a crossing site meets where the body holds no proof of a method's own bounds at the object
/// it crosses: the driver proves those of every object a body's values hold.
const UNPROVED: &str =
    "rydshift: a trait object crossing generic code without the proofs of its methods' own bounds";

impl Lowering<'_, '_> {
    /// `value`, an object of `declared`, of a trait of the crate's, as the side `toward` holds it.
    pub(super) fn crossed_object(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Type::TraitObject(object) = declared else {
            return self.module.unsupported(Some(span), CROSSING);
        };
        let TraitId::User(symbol) = object.trait_id else {
            return self.module.unsupported(Some(span), CROSSING);
        };
        let shape = self.module.object_shape_at(symbol, Some(span))?;
        // The other side's protocol asks for the witness of a bound of a parameter it names what
        // gives, of that side's form of the parameter, which no impl has.
        if !self.module.named_parameter_bounds(&shape)?.is_empty() {
            return self.module.unsupported(Some(span), CROSSING);
        }
        // The proofs of the methods' own bounds at the object, as the caller holds it.
        let body = self.body;
        let instantiated = instantiation.instantiated(declared);
        let proved = match &instantiated {
            Type::TraitObject(held) => self.module.proved_object(&body.objects, held),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Projection { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => None,
        };
        let mut members = Vec::new();
        for associated in &shape.associated {
            let Some(member) = associated.fixed(object) else {
                self.module.error(
                    span,
                    "rydshift: a trait object crossing generic code that leaves a member of its trait open",
                );
                return None;
            };
            members.push((associated.name.clone(), member.clone()));
        }
        // A method whose bounds the body cannot prove is vacant, but for one met by the `Owning`
        // the caller holds (`remade.rs`).
        let mut vacant = Vec::new();
        let mut remade = Vec::new();
        for method in proved.iter().flat_map(|entry| &entry.methods) {
            if method.proofs.is_some() {
                continue;
            }
            if self.remade_method(method.method, &members, instantiation, span)? {
                remade.push(method.method);
            } else {
                vacant.push(method.method);
            }
        }
        let mut reached = Vec::new();
        let mut originals = Vec::new();
        for (_, member) in &members {
            let (from, to) = self.sides(member, instantiation, toward, span)?;
            reached.push(to);
            originals.push(from);
        }
        // Where both sides write each member alike the object crosses as itself, and its
        // methods are handed the witnesses their callers hand, which no slot of the crossing's
        // body holds where it cannot prove them.
        if reached == originals {
            return Some(value);
        }
        let crossing = self
            .module
            .crossed_object(symbol, Bounded::Slotted(vacant), span)?;
        let object = self.fresh("object");
        let mut handed = vec![Argument {
            label: Some(ORIGINAL.to_owned()),
            value: SwiftExpression::name(&object),
        }];
        for each in &crossing.crossings {
            // What the conformer's closure crosses, a type of the callee's.
            let crossed = each.declared.with_parameters(&|parameter| {
                members
                    .iter()
                    .find(|(name, _)| *name == parameter.name)
                    .map(|(_, member)| member.clone())
            });
            let made = match each.way {
                CrossingWay::Taken => {
                    self.crossing(&crossed, instantiation, toward.back(), span)?
                }
                CrossingWay::Given => self.crossing(&crossed, instantiation, toward, span)?,
                CrossingWay::PlacedIn => {
                    self.placed_crossing(&crossed, instantiation, toward.back(), span)?
                }
                CrossingWay::PlacedBack => {
                    self.placed_crossing(&crossed, instantiation, toward, span)?
                }
            };
            handed.push(Argument {
                label: Some(each.label.clone()),
                value: made,
            });
        }
        let (from, to) = self.sides(declared, instantiation, toward, span)?;
        reached.extend(originals);
        for slot in &crossing.slots {
            reached.push(if remade.contains(&slot.method) {
                self.remade_slot(slot, &members, instantiation, toward, span)?
            } else {
                self.slot_type(slot, proved, &members, instantiation, toward, span)?
            });
        }
        let made = SwiftExpression::TypeName(SwiftType::Named {
            path: crossing.path.clone(),
            arguments: reached,
        })
        .call_with(handed);
        // A conformer crossed back to its original's side is the object it holds.
        Some(Runtime::CrossedObject.value().member("made").call(vec![
            value,
            SwiftExpression::Closure {
                params: vec![(object, from)],
                throws: None,
                output: to.clone(),
                body: vec![Statement::Return(Some(SwiftExpression::Cast {
                    value: Box::new(made),
                    ty: to,
                    cast: Cast::Up,
                }))],
            },
        ]))
    }

    /// What the crossing site writes for `slot` of a crossed conformer, from `proved`, the proofs
    /// at the object of its methods' own bounds: toward the callee, the original is the caller's,
    /// and the slot is what a call of the method there hands; toward the caller, it is the
    /// callee's, whose members the bound names as `members` are, and the slot is what a call of
    /// generic code hands for a bound of the same type.
    /// The type of `slot`, of a method met by the `Owning` the caller holds (`remade.rs`).
    fn remade_slot(
        &mut self,
        slot: &Slot,
        members: &[(String, Type)],
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftType> {
        match &slot.kind {
            SlotKind::Witness { bound, .. } => {
                self.remade_witness(&named_bound(bound, members), instantiation, toward, span)
            }
            SlotKind::Glue { .. } => {
                self.module.error(span, UNPROVED);
                None
            }
        }
    }

    fn slot_type(
        &mut self,
        slot: &Slot,
        proved: Option<&ObjectProofs>,
        members: &[(String, Type)],
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftType> {
        let proofs = proved
            .and_then(|entry| {
                entry
                    .methods
                    .iter()
                    .find(|method| method.method == slot.method)
            })
            .and_then(|method| method.proofs.as_ref());
        let (Some(proofs), Some(method)) =
            (proofs, self.module.context.index.trait_method(slot.method))
        else {
            self.module.error(span, UNPROVED);
            return None;
        };
        let named = |ty: &Type| {
            ty.with_parameters(&|parameter| {
                members
                    .iter()
                    .find(|(name, _)| *name == parameter.name)
                    .map(|(_, member)| member.clone())
            })
        };
        let own = &method.generics.bounds;
        match &slot.kind {
            SlotKind::Witness { position, bound } => {
                let index = own
                    .iter()
                    .take(*position)
                    .filter(|held| self.module.proof_bearing(held))
                    .count();
                let (Some(proof), Some(declared_bound)) = (proofs.get(index), own.get(*position))
                else {
                    self.module.error(span, UNPROVED);
                    return None;
                };
                match toward {
                    Toward::Callee => {
                        let located = matches!(&declared_bound.self_ty, Type::Parameter(_)
                        if own.iter().any(|candidate| {
                            candidate.self_ty == declared_bound.self_ty
                                && callable(candidate.trait_id)
                        }));
                        let taken = Taken {
                            located,
                            callables: own.iter().any(|candidate| callable(candidate.trait_id)),
                            owning: &[],
                            programs: &[],
                            instantiation: None,
                        };
                        self.module
                            .proof_witness(declared_bound, proof, &taken, span)
                    }
                    Toward::Caller => {
                        let fixed = TraitRef {
                            trait_id: bound.trait_id,
                            self_ty: named(&bound.self_ty),
                            arguments: bound
                                .arguments
                                .iter()
                                .map(|argument| argument.map_type(named))
                                .collect(),
                        };
                        let located = matches!(&fixed.self_ty, Type::Parameter(param)
                            if instantiation.erased.iter().any(|erased| erased.param == *param));
                        let taken = Taken {
                            located,
                            callables: !instantiation.erased.is_empty(),
                            owning: &instantiation.owning,
                            programs: &instantiation.programs,
                            instantiation: Some(instantiation),
                        };
                        let witness = self.module.proof_witness(&fixed, proof, &taken, span)?;
                        // A bound on an iterator the callee holds otherwise than the caller is
                        // met at the callee's form, which the original's slot is of, by the
                        // caller's witness converted.
                        let form = self
                            .module
                            .callee_type(&fixed.self_ty, instantiation, span)?;
                        let caller = self.ty(&instantiation.instantiated(&fixed.self_ty), span)?;
                        if form == caller {
                            return Some(witness);
                        }
                        let item = match yielded(&fixed.self_ty) {
                            Some(item) => Some(item),
                            None => match instantiation
                                .stand_in(&fixed.self_ty)
                                .map(|stand_in| &stand_in.held)
                            {
                                Some(Held::Iterator { item, .. }) => Some(item.clone()),
                                Some(Held::Impl { .. }) | None => None,
                            },
                        };
                        let item = match item {
                            Some(item) => {
                                Some(self.module.callee_type(&item, instantiation, span)?)
                            }
                            None => None,
                        };
                        self.module.form_witness(
                            &ImplForm { form, item, caller },
                            (&fixed, &witness),
                            None,
                            &[],
                            span,
                        )
                    }
                }
            }
            SlotKind::Glue { index, projection } => {
                // The glue of what the bound gives at the caller's types, which is the callee's
                // where the two hold it alike.
                if toward == Toward::Caller {
                    let (from, to) = self.sides(&named(projection), instantiation, toward, span)?;
                    if from != to {
                        return self.module.unsupported(Some(span), CROSSING);
                    }
                }
                let glues = self.module.projected_glue_types(
                    own.iter(),
                    &method.generics.projections,
                    proofs,
                    span,
                )?;
                let Some(glue) = glues.get(*index) else {
                    self.module.error(span, UNPROVED);
                    return None;
                };
                Some(glue.clone())
            }
        }
    }
}
