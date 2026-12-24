//! The mutable references generic code makes, where code that names their type takes them.
//! Generic code borrows a value of a type parameter through a reference object, whatever the
//! value is; code that knows the type holds a `&mut` of an object as the object. So each value
//! that crosses from the one to the other has the references it holds turned: what a generic
//! function, an impl's method called through its record, or a callable gives back, what a
//! closure is handed, a field a struct declares of its own type parameters, and what a call of
//! generic code was lent.

use std::collections::HashMap;

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::adt::Representation;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{ObjectBinding, Ty, Type};

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::javascript::ReferenceField;
use super::super::addressed::generic_pointee;
use super::super::properties::is_inert;
use super::fields::Direction;
use super::{Origin, Turning};

/// Whether each type, as another declares it and by who may have made it, holds a mutable
/// reference to turn.
pub(crate) type Holders = HashMap<(Type, Type, Origin), bool>;

/// A field of a struct or an enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FieldPlace {
    pub(crate) symbol: SymbolId,
    pub(crate) variant: usize,
    pub(crate) field: usize,
}

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, given as `declared` by generic code, or by code that does not say, as code that
    /// names its type `actual` holds it.
    pub(crate) fn given_by_generic(
        &self,
        value: JsExpression<'a>,
        declared: Option<&Type>,
        actual: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let (declared, origin) = match declared {
            Some(declared) => (declared, Origin::Declared),
            None => (actual, Origin::Unknown),
        };
        // Generic code's own references are the ones it makes.
        if self.generic_reference(actual) {
            return value;
        }
        if let (true, Type::Reference { pointee, .. }) = (self.generic_reference(declared), actual)
            && self.reference_is_boxed(pointee)
        {
            let placed = self.js.call(self.runtime(RuntimeValue::AsRef), [value]);
            return self.turned_references(placed, declared, actual, origin, span);
        }
        // A reference to a type parameter it keeps the place of is the `Ref`, or the object where
        // what it is instantiated at is one, which its caller knows.
        let mut lent = Vec::new();
        if !matches!(declared, Type::Reference { .. }) {
            declared.shared_pointees(&mut lent);
        }
        let kept = lent
            .iter()
            .any(|lent| matches!(lent, Type::Parameter(_)) && self.addressed.own().holds(lent));
        let value = if origin == Origin::Declared && kept {
            self.js.as_type(value, self.compile_type(actual))
        } else {
            value
        };
        let retyped = match origin {
            Origin::Declared => {
                self.names_generic_reference(declared) && self.names_known_reference(actual)
            }
            Origin::Unknown => self.names_known_reference(actual),
        };
        let value = if retyped {
            self.retyped(value, actual)
        } else {
            value
        };
        self.turned_references(value, declared, actual, origin, span)
    }

    /// `value`, which its JavaScript type says is of type `actual` and any code may have handed,
    /// as code that names its type holds it.
    pub(crate) fn taken_from_any(
        &self,
        value: JsExpression<'a>,
        actual: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        self.turned_references(value, actual, actual, Origin::Unknown, span)
    }

    /// Whether a value of type `actual` any code may have handed may hold a reference to turn.
    pub(crate) fn may_hold_made_reference(&self, actual: &Type) -> bool {
        self.holds_turned(actual, actual, Turning::References(Origin::Unknown))
    }

    /// The function that makes a value of type `actual`, which generic code gives as `declared` or
    /// code that does not say gives, what code that names its type holds, where the two differ.
    pub(crate) fn given_mapping(
        &self,
        declared: Option<&Type>,
        actual: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let (declared, origin) = match declared {
            Some(declared) => (declared, Origin::Declared),
            None => (actual, Origin::Unknown),
        };
        let turning = Turning::References(origin);
        self.holds_turned(declared, actual, turning)
            .then(|| self.direction_mapping(declared, actual, turning, Direction::GivenBack, span))
    }

    /// Whether what generic code declares `declared` is turned or retyped at `actual`.
    pub(crate) fn gives_made_reference(&self, declared: &Type, actual: &Type) -> bool {
        !self.generic_reference(actual)
            && (self.names_generic_reference(declared) && self.names_known_reference(actual)
                || self.holds_turned(declared, actual, Turning::References(Origin::Declared)))
    }

    pub(super) fn turned_references(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        actual: &Type,
        origin: Origin,
        span: SpanId,
    ) -> JsExpression<'a> {
        self.program_values_in(value, declared, actual, Turning::References(origin), span)
    }

    /// `value`, an argument of type `actual` lent to what declares it `declared`, or to what does
    /// not say: what generic code put in what it borrows is turned as the call ends.
    pub(crate) fn lent_references(
        &self,
        value: JsExpression<'a>,
        declared: Option<&Type>,
        actual: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let (declared, origin) = match declared {
            Some(declared) => Self::opened(declared, actual, Origin::Declared),
            None => (actual, Origin::Unknown),
        };
        let (
            Type::Reference { pointee: held, .. },
            Type::Reference {
                mutable,
                pointee: made,
            },
        ) = (declared, actual)
        else {
            return value;
        };
        let (held, origin) = Self::opened(held, made, origin);
        if !self.holds_turned(held, made, Turning::References(origin)) {
            return value;
        }
        let js = &self.js;
        let replaced = *mutable && self.reference_is_boxed(made);
        // Through a shared borrow only what is an object of its own changes.
        if !replaced && self.turned_by_value(held, made, origin) {
            return value;
        }
        let lent = self.spill("lent", value, actual);
        let restores = self.collect(|| {
            if replaced {
                let place = js.member(js.ident(&lent), ReferenceField::Value.as_str());
                let turned = self.turned_references(place, held, made, origin, span);
                self.push(js.expr_stmt(js.assign(
                    js.target_member(js.ident(&lent), ReferenceField::Value.as_str()),
                    turned,
                )));
            } else {
                // Turning it where it is held is all of it: the value is the caller's already.
                let held =
                    self.turned_where_held(js.ident(&lent), (held, made), actual, origin, span);
                if !is_inert(&held) {
                    self.push(js.expr_stmt(held));
                }
            }
        });
        // One statement, so what one step of it names the next has in scope.
        self.lent_restores.borrow_mut().push(js.block(restores));
        js.ident(&lent)
    }

    /// `value`, what `place` of a value of type `base` reads, whose type there is `actual`: a
    /// field the struct declares of its type parameters holds what any code put there.
    pub(crate) fn field_given(
        &self,
        value: JsExpression<'a>,
        place: FieldPlace,
        actual: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(declared) = self.declared_field_type(place) else {
            return value;
        };
        if self.generic_reference(actual) {
            return value;
        }
        if self.lends_generic_object(declared, actual) {
            return self.js.call(self.runtime(RuntimeValue::Deref), [value]);
        }
        if points_at_named(declared, actual) {
            return self.js.as_type(value, self.compile_type(actual));
        }
        if self.turned_by_value(declared, actual, Origin::Declared) {
            return self.given_by_generic(value, Some(declared), actual, span);
        }
        // What a field's container holds was turned where generic code gave it.
        if self.names_known_reference(actual) {
            self.retyped(value, actual)
        } else {
            value
        }
    }

    /// Whether `place`, of type `actual` where it is read, is read other than it is held.
    pub(crate) fn field_is_turned(&self, place: FieldPlace, actual: &Type) -> bool {
        self.declared_field_type(place)
            .is_some_and(|declared| self.gives_made_reference(declared, actual))
    }

    /// Whether the field `place`, of type `actual` where it is read, is read other than it is held
    /// though no reference in it is turned.
    pub(crate) fn field_is_named(&self, place: FieldPlace, actual: &Type) -> bool {
        self.declared_field_type(place).is_some_and(|declared| {
            self.lends_generic_object(declared, actual) || points_at_named(declared, actual)
        })
    }

    /// A mutable borrow `borrow` of the field `place`, of type `actual` where it is borrowed.
    pub(crate) fn field_borrow_given(
        &self,
        borrow: JsExpression<'a>,
        place: FieldPlace,
        actual: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        if !self.field_is_turned(place, actual) {
            return borrow;
        }
        let mapping = self.crossing_function(|value| self.field_given(value, place, actual, span));
        self.js
            .call(self.runtime(RuntimeValue::MappedRef), [borrow, mapping])
    }

    /// The type the field `place` has in a value of type `ty`, the struct's or the enum's.
    pub(crate) fn matched_field_type(&self, ty: &Type, place: FieldPlace) -> Option<Type> {
        let Type::Adt(_, arguments, constants) = ty else {
            return None;
        };
        let declared = self.declared_field_type(place)?;
        let adt = self.index.adt(place.symbol)?;
        Some(adt.field_type(declared, arguments, constants))
    }

    fn declared_field_type(&self, place: FieldPlace) -> Option<&Type> {
        let Representation::Fields(fields) = &self.index.adt(place.symbol)?.representation else {
            return None;
        };
        let field = fields
            .variants
            .get(place.variant)?
            .fields
            .get(place.field)?;
        Some(&field.ty)
    }

    /// `value` as TypeScript takes one of type `ty`, which it is.
    pub(in crate::expressions) fn retyped(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
    ) -> JsExpression<'a> {
        let js = &self.js;
        JsExpression::new_ts_as_expression(
            SPAN,
            JsExpression::new_ts_as_expression(SPAN, value, js.ty_unknown(), js),
            self.compile_type(ty),
            js,
        )
    }

    /// Whether `ty` names a mutable reference to a type this code names.
    pub(in crate::expressions) fn names_known_reference(&self, ty: &Type) -> bool {
        names_reference(ty, &|reference| {
            matches!(reference, Type::Reference { mutable: true, .. })
                && !self.generic_reference(reference)
        })
    }

    /// Whether `ty` names a mutable reference to a type parameter, which TypeScript takes as
    /// either of what one is.
    pub(crate) fn names_generic_reference(&self, ty: &Type) -> bool {
        let flags = ty.flags();
        (flags.has_type_param() || flags.has_projection())
            && names_reference(ty, &|reference| self.generic_reference(reference))
    }
}

/// Whether a value of type `ty` holds, gives or takes a reference `wanted` says is one.
fn names_reference(ty: &Type, wanted: &dyn Fn(&Type) -> bool) -> bool {
    if wanted(ty) {
        return true;
    }
    let named = |part: &Type| names_reference(part, wanted);
    match ty {
        Type::Std(StdType::SliceIterMut, parts) => parts.iter().any(|element| {
            named(&Type::Reference {
                mutable: true,
                pointee: Ty::new(element.clone()),
            })
        }),
        Type::Reference { pointee, .. } | Type::Slice(pointee) => named(pointee),
        Type::Array { element, .. } => named(element),
        Type::Tuple(parts) | Type::Std(_, parts) => parts.iter().any(named),
        Type::Function { params, output, .. } => params.iter().any(named) || named(output),
        Type::TraitObject(object) => {
            object
                .associated
                .iter()
                .flat_map(ObjectBinding::types)
                .any(named)
                || object.types().any(named)
        }
        // A struct's own parameters are what its fields are declared of.
        Type::Adt(_, arguments, _) => arguments.iter().any(named),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::RawPointer { .. }
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => false,
    }
}

/// Whether `declared` is a raw pointer to a type parameter's value, one of either form such a value
/// has, and `actual` one to a type this code names, of the form of that.
fn points_at_named(declared: &Type, actual: &Type) -> bool {
    matches!((declared, actual), (
        Type::RawPointer { pointee: parameter, .. },
        Type::RawPointer { pointee: named, .. },
    ) if generic_pointee(parameter) && !generic_pointee(named))
}
