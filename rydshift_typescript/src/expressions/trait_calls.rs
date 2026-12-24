//! A call of a trait's method through a record or a trait object: what it hands for the
//! generics the method declares itself, and the caller's location its calls hand.

use crate::runtime::javascript::RcField;
use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Call, ConstArgument, Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::item::{Item, RequirementCaller};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::{DynField, DynMade};
use crate::calls::records::members::runtime_dictionary;

/// What a call of a trait's method hands for the generics the method declares itself: its const
/// arguments, the proofs of its bounds, the layouts its type parameters build, and the type
/// arguments whose glue it is handed.
pub(crate) struct OwnArguments<'c> {
    pub const_arguments: &'c [ConstArgument],
    pub proofs: &'c [Proof],
    pub layouts: Option<LayoutSite>,
    /// The caller's location the call hands, where the method's calls hand one.
    pub caller: Option<CallerLocation>,
    pub type_arguments: &'c [Type],
    /// The call, whose proofs say which value of the program's generic code takes as a function,
    /// where the call is one.
    pub call: Option<&'c Call>,
}

impl<'a> TsCodegen<'_, 'a> {
    /// What a trait method is handed after its operands for the generics it declares itself:
    /// its const arguments, the record of each of its bounds, and the glue of its type
    /// arguments, which follow the trait's in `type_arguments`.
    pub(crate) fn method_generic_arguments(
        &self,
        trait_id: TraitId,
        method: SymbolId,
        own: OwnArguments<'_>,
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let mut values: Vec<JsExpression<'a>> = own
            .const_arguments
            .iter()
            .map(|argument| self.const_argument(argument, span))
            .collect();
        // A record of a value of the program's an object made by generic code may hold as the
        // function made of it reads what that function holds.
        values.extend(
            own.proofs
                .iter()
                .filter(|proof| runtime_dictionary(proof.trait_ref.trait_id))
                .filter_map(|proof| {
                    let record = self.trait_record(proof, span)?;
                    let record = self.kept_cow_record(record, proof, own.proofs);
                    Some(match own.call {
                        Some(call) => self.held_callable_record(record, proof, call, span),
                        None => record,
                    })
                }),
        );
        // What the method's own type parameters build that what meets it sorts by.
        values.extend(self.site_layouts(own.layouts, span));
        let declared = self.index.user_trait(trait_id).and_then(|declaration| {
            declaration
                .methods
                .iter()
                .find(|declared| declared.symbol == method)
                .map(|declared| (declaration, declared))
        });
        if declared.is_some_and(|(_, declared)| declared.caller.handed()) {
            // A reified method value hands no call site. Its record entry is the reification
            // shim and substitutes the implementation's definition where the impl tracks.
            values.push(
                self.handed_caller(own.caller, span)
                    .unwrap_or_else(|| self.js.undefined()),
            );
        }
        // The codecs the method's own type parameters choose, which what meets it is handed.
        values.extend(self.site_codecs(own.layouts, span));
        if let Some((declaration, declared)) = declared {
            values.extend(self.own_glue_arguments(
                &declaration.generics,
                &declared.generics,
                own.type_arguments,
            ));
        }
        values
    }

    pub(super) fn call_vtable_method(
        &self,
        method: SymbolId,
        proof: &Proof,
        steps: &[SupertraitStep],
        arguments: &[&Expression],
        own: OwnArguments<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut values = self.method_arguments(method, arguments, span).into_iter();
        let Some(receiver) = values.next() else {
            return self.rejected(span, "rydshift: virtual call without a receiver");
        };
        let Some(receiver_ir) = arguments.first() else {
            return self.rejected(span, "rydshift: virtual call without a receiver");
        };
        // A `&mut` of the pair, or one a transparent wrapper's method gave of a borrow of the
        // place that holds it, may be a reference object to that place.
        let held_ty = if let Type::Reference {
            mutable: true,
            pointee,
        } = &receiver_ir.ty
        {
            pointee.as_ref()
        } else {
            &receiver_ir.ty
        };
        let receiver = self.js.call(self.runtime(RuntimeValue::Deref), [receiver]);
        // One generic code made takes a `&mut` its type names as either of what one is.
        let pointer = if self.names_known_reference(held_ty) {
            self.spill_inferred("dyn", receiver)
        } else {
            self.spill("dyn", receiver, held_ty)
        };
        // A method that takes `Rc<Self>` is handed the pointer its object's was made of.
        let counted = counts_object(held_ty);
        let object = if counted {
            let value = self
                .js
                .member(self.js.ident(&pointer), RcField::Value.as_str());
            self.spill_inferred("object", value)
        } else {
            pointer.clone()
        };
        let mut call_arguments = Vec::new();
        let Some(holder) = self.vtable_holder(
            self.js.ident(&object),
            &proof.trait_ref.self_ty,
            steps,
            span,
        ) else {
            return self.js.undefined();
        };
        let Some(symbol) = self.krate.symbols.get(method) else {
            return self.rejected(span, "rydshift: trait method without its name");
        };
        // What the method is handed for the generics it declares itself, as through a bound:
        // the record of each bound of its own, which the impl's record entry takes. A method
        // its trait declares `#[track_caller]` is handed the caller through a trait object too;
        // one only an impl tracks is handed none, and reports the impl's definition.
        let declaring = match self.index.item_of(method) {
            Some(Item::Trait(declaration)) => Some(declaration),
            Some(
                Item::Adt(_)
                | Item::TypeAlias(_)
                | Item::Constant(_)
                | Item::Function(_)
                | Item::Impl(_),
            )
            | None => None,
        };
        let Some(declaring) = declaring else {
            return self.rejected(span, "rydshift: a trait object's method of no trait");
        };
        // A method that takes the value by `&mut` is handed a place of it where the vtable says
        // a `&mut` of it is one.
        let by_mutable_reference = declaring.methods.iter().any(|declared| {
            declared.symbol == method
                && matches!(
                    declared.params.first(),
                    Some(Type::Reference { mutable: true, .. })
                )
        });
        // One that keeps the place of its receiver is handed the place the object was made of.
        let kept = declaring
            .methods
            .iter()
            .any(|declared| declared.symbol == method && self.kept_receiver(declared));
        call_arguments.push(if counted {
            self.counted_value(self.js.ident(&pointer), self.js.ty_unknown())
        } else if by_mutable_reference {
            self.object_place(self.js.ident(&object))
        } else if kept {
            self.js.call(
                self.runtime_member(RuntimeValue::Dyn, DynMade::Kept.as_str()),
                [self.js.ident(&object)],
            )
        } else {
            self.js
                .member(self.js.ident(&object), DynField::Data.as_str())
        });
        call_arguments.extend(values);
        let tracked = declaring.methods.iter().any(|declared| {
            declared.symbol == method && declared.caller == RequirementCaller::Tracked
        });
        if tracked && self.handed_caller(own.caller, span).is_none() {
            return self.rejected(
                span,
                "rydshift: a call of a trait's method whose calls hand their caller's location, without it",
            );
        }
        call_arguments.extend(self.method_generic_arguments(
            TraitId::User(declaring.symbol),
            method,
            own,
            span,
        ));
        self.js.call(
            self.js.member(holder, &value_case(&symbol.name)),
            call_arguments,
        )
    }
}

/// Whether `ty`, a receiver, is a shared pointer to a trait object, pinned or not.
pub(crate) fn counts_object(ty: &Type) -> bool {
    match ty {
        Type::Std(StdType::Pin, held) => held.first().is_some_and(counts_object),
        Type::Std(StdType::Rc, held) => matches!(held.first(), Some(Type::TraitObject(_))),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::Adt(..)
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Std(..) => false,
    }
}
