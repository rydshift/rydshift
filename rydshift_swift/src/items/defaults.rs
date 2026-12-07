//! The defaults of a trait handed more than their arguments, the constants the trait is generic
//! over or layouts, and those whose requirement gives a type generic code holds as `Any`. Its
//! protocol declares such a default beside the requirement it meets, and the witness of each impl
//! that takes it meets the requirement with a member that calls it, handing it the constants the
//! impl gives the trait and the layouts the impl's record hands it.

use rydshift_ir::call::ConstArgument;
use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::item::{Code, Impl, RequirementCaller, Trait, TraitMethod};
use rydshift_ir::layout::ArgumentLayout;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::names::{laid_default, shim_name};
use crate::SwiftCodegen;
use crate::generics::own_bound;
use crate::swift::{Declaration, Expression, Statement, Type as SwiftType};

/// Whether `method`'s requirement gives a type of the trait's generic over types of its own,
/// which generic code holds as `Any` where its default gives the type it is: the default is then
/// reached through the member each impl that takes it writes.
pub(crate) fn erases_output(trait_item: &Trait, method: &TraitMethod) -> bool {
    let erased = std::cell::Cell::new(false);
    method.output.replaced(&|part| {
        if let Type::Projection { associated, .. } = part
            && trait_item
                .associated_types
                .iter()
                .any(|declaration| declaration.id == *associated && declaration.has_own_generics)
        {
            erased.set(true);
        }
        None
    });
    erased.get()
}

impl<'ir> SwiftCodegen<'ir> {
    /// The member of the witness of `implementation` that meets each requirement of
    /// `trait_item` whose default the impl takes where the default is handed more than its
    /// arguments: it calls the default with the constants the impl gives the trait and the
    /// layouts the impl's record hands it.
    pub(super) fn laid_defaults(
        &self,
        implementation: &'ir Impl,
        trait_item: &'ir Trait,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let constant = trait_item
            .generics
            .params
            .iter()
            .any(|param| matches!(param.kind, GenericParamKind::Const(_)));
        let mut members = Vec::new();
        for method in &trait_item.methods {
            let Some(default) = &method.default else {
                continue;
            };
            if !matches!(default.code, Code::Body { .. }) {
                continue;
            }
            let needs = self.needed_layouts(default.symbol);
            let Some(name) = self.symbol_name(method.symbol) else {
                self.error(place, "rydshift: a method the symbol table does not name");
                return None;
            };
            let written = implementation.functions.iter().any(|function| {
                self.symbol_name(function.symbol).as_deref() == Some(name.as_str())
            });
            if (needs.is_empty() && !constant && !erases_output(trait_item, method)) || written {
                continue;
            }
            let handed: &[ArgumentLayout] = if needs.is_empty() {
                &[]
            } else {
                let Some(handed) = self.member_layouts(implementation.symbol, default.symbol)
                else {
                    self.error(
                        place,
                        "rydshift: an impl that takes a default handed layouts without what its record hands it",
                    );
                    return None;
                };
                handed
            };
            // What the call hands the member for the method's own type parameters, it hands on.
            let outer_required = self.required.replace(self.required_layouts(method.symbol));
            let layouts = self.handed_from(handed, &needs, place);
            self.required.replace(outer_required);
            let layouts = layouts?;
            let trait_consts: Vec<ConstArgument> = implementation
                .trait_ref
                .iter()
                .flat_map(TraitRef::constants)
                .cloned()
                .collect();
            let consts = self.const_argument_values(&trait_consts, place)?;
            let Some(own) = own_bound(trait_item) else {
                self.error(place, "rydshift: a trait without its bound of `Self`");
                return None;
            };
            let requirement =
                self.trait_scoped(trait_item, own, || self.requirement(method, trait_item))?;
            let Declaration::Function(mut requirement) = requirement else {
                self.error(
                    place,
                    "rydshift: a requirement of a trait that is no function",
                );
                return None;
            };
            // The requirement takes the drops of the method's own type parameters last, but for
            // the caller's location where it takes one, and the default takes them after its
            // constants and its layouts, the location last.
            let located = matches!(
                method.caller,
                RequirementCaller::Tracked | RequirementCaller::ImplTracked
            );
            let mut forwarded: Vec<Expression> = requirement
                .params
                .iter()
                .map(|param| {
                    let value = Expression::Name(param.name.clone());
                    if param.inout {
                        Expression::InOut(Box::new(value))
                    } else {
                        value
                    }
                })
                .collect();
            let caller = if located { forwarded.pop() } else { None };
            // What the call hands for the method's own type parameters, which come before its
            // own constants and the drops, the member hands on to the default as its layouts
            // rather than forwards; the method's own constants follow the trait's.
            let dropped = self.method_dropped(trait_item, &method.generics).len();
            let required = self.required_layouts(method.symbol).len();
            let own_consts = method
                .generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
                .count();
            let Some((taken, own, drops)) = forwarded
                .len()
                .checked_sub(dropped)
                .and_then(|split| forwarded.split_at_checked(split))
                .and_then(|(before, drops)| {
                    let (rest, own) =
                        before.split_at_checked(before.len().checked_sub(own_consts)?)?;
                    let kept = rest.len().checked_sub(required)?;
                    Some((rest.get(..kept)?, own, drops))
                })
            else {
                self.error(
                    place,
                    "rydshift: a requirement of a trait without the drops of its method's type parameters",
                );
                return None;
            };
            let unlocated: Vec<Expression> = taken
                .iter()
                .cloned()
                .chain(consts)
                .chain(own.iter().cloned())
                .chain(layouts)
                .chain(drops.iter().cloned())
                .collect();
            let calling = |arguments: Vec<Expression>| {
                vec![Statement::Return(Some(
                    Expression::TypeName(SwiftType::Conforming)
                        .member(&laid_default(&name))
                        .call(arguments)
                        .tried(),
                ))]
            };
            // Where only some impl tracks the method, a trait object's entry calls the shim,
            // which hands the default no location; and a direct call of the default, which does
            // not track its caller, hands none either.
            if method.caller == RequirementCaller::ImplTracked {
                let mut shim = requirement.clone();
                shim.name = shim_name(&shim.name);
                shim.params.pop();
                shim.body = Some(calling(unlocated.clone()));
                members.push(Declaration::Function(shim));
            }
            if located && !default.caller.tracks() {
                let mut direct = requirement.clone();
                direct.params.pop();
                direct.body = Some(calling(unlocated.clone()));
                members.push(Declaration::Function(direct));
            }
            requirement.body = Some(calling(unlocated.into_iter().chain(caller).collect()));
            // A call of the method on the impl's type is given the type the default gives, as
            // an impl's own method is beside the member that meets its requirement.
            if erases_output(trait_item, method) {
                let written = own_bound(trait_item).and_then(|bound| {
                    self.trait_scoped(trait_item, bound, || {
                        self.function(default, super::Member::TraitDefault(trait_item))
                    })
                });
                let Some(Declaration::Function(written)) = written else {
                    self.error(place, "rydshift: a default of a trait that is no function");
                    return None;
                };
                let mut given = requirement.clone();
                given.output = written.output;
                members.push(Declaration::Function(given));
            }
            members.push(Declaration::Function(requirement));
        }
        Some(members)
    }
}
