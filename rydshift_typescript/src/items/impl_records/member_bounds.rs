//! Which record an impl's member hands each bound of its function, and the bounds the runtime
//! hands a member of a standard trait's impl in an order of its own.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{RangeBoundsMethod, TraitId};
use rydshift_ir::generics::{GenericParamKind, Generics, TraitRef};
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::TsCodegen;

/// The generics the runtime calls `function`, an impl's own member of the standard trait
/// `trait_ref` named `name`, with, where they are not the function's own: an impl's own of a
/// provided iterator method, and `RangeBounds::contains`, are handed the record of each bound the
/// trait declares, in the trait's order, whatever order the impl writes them in.
pub(super) fn std_member_contract(
    trait_ref: &TraitRef,
    name: &str,
    function: &Function,
) -> Option<Generics> {
    if let Some(declared) = &function.declared {
        return Some((**declared).clone());
    }
    if trait_ref.trait_id != TraitId::Std(StdTrait::RangeBounds)
        || RangeBoundsMethod::parse(name) != Some(RangeBoundsMethod::Contains)
    {
        return None;
    }
    let item = function
        .generics
        .params
        .iter()
        .find(|param| matches!(param.kind, GenericParamKind::Type))?;
    let item = Type::Parameter(item.id.clone());
    let end = trait_ref.types().next()?;
    let compared = |trait_id: StdTrait, self_ty: &Type, argument: &Type| {
        TraitRef::of_types(
            TraitId::Std(trait_id),
            self_ty.clone(),
            vec![argument.clone()],
        )
    };
    Some(Generics {
        params: function.generics.params.clone(),
        bounds: vec![
            compared(StdTrait::PartialOrd, end, &item),
            compared(StdTrait::PartialOrd, &item, end),
            compared(StdTrait::PartialEq, end, &item),
            compared(StdTrait::PartialEq, &item, end),
        ],
        projections: function.generics.projections.clone(),
    })
}

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn method_bound_record(
        &self,
        declared: &Generics,
        bound: &TraitRef,
        first_dictionary: usize,
        at_impl: &dyn Fn(&TraitRef) -> TraitRef,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        for (index, candidate) in declared.bounds.iter().enumerate() {
            let Some(parameter) =
                self.bound_dictionary(first_dictionary.saturating_add(index), candidate)
            else {
                continue;
            };
            let record = self.js.ident(&parameter.name);
            // The trait declares its bounds of `Self` and its own parameters, which the impl
            // writes as its type and the arguments it implements the trait at.
            let candidate = at_impl(candidate);
            if candidate == *bound {
                return Some(record);
            }
            if let Some(path) = self.supertrait_path(&candidate, bound) {
                let mut record = record;
                for step in path {
                    record = self
                        .js
                        .member(record, &self.trait_record_member(step, span)?);
                }
                return Some(record);
            }
        }
        None
    }
}
