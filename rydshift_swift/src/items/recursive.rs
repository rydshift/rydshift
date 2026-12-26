//! The fields of a type that hold a value of the type itself. Rust holds one behind a reference; Swift
//! holds what a shared reference to a value refers to as that value, which a struct or an enum
//! cannot hold of its own type: an enum's case is `indirect`, and a struct stores the field in the
//! runtime's `Apart`, an object, beside a property that reads and writes it.

use rydshift_ir::adt::Representation;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::{Declaration, Expression, Statement, Type as SwiftType};
use crate::types::{changed_in_place, mutable_reference_is_object};

impl SwiftCodegen<'_> {
    /// Whether a value of `field`, the type of a field of the type `symbol`, holds a value of that
    /// type where Swift lays it out: through no object, no closure and no place.
    pub(super) fn holds_itself(&self, symbol: SymbolId, field: &Type) -> bool {
        self.lays_out(field, symbol, &mut Vec::new())
    }

    /// Whether Swift lays a value of `sought` out within one of `ty`, `seen` the types whose fields
    /// were looked through.
    fn lays_out(&self, ty: &Type, sought: SymbolId, seen: &mut Vec<SymbolId>) -> bool {
        match ty {
            Type::Adt(symbol, arguments, _) => {
                if *symbol == sought {
                    return true;
                }
                if arguments
                    .iter()
                    .any(|argument| self.lays_out(argument, sought, seen))
                {
                    return true;
                }
                if seen.contains(symbol) {
                    return false;
                }
                seen.push(*symbol);
                let Some(adt) = self.context.index.adt(*symbol) else {
                    return false;
                };
                let Representation::Fields(fields) = &adt.representation else {
                    return false;
                };
                fields
                    .variants
                    .iter()
                    .flat_map(|variant| &variant.fields)
                    .any(|field| self.lays_out(&field.ty, sought, seen))
            }
            Type::Reference {
                mutable: false,
                pointee,
            } => {
                !self.held_reference(ty)
                    && !mutable_reference_is_object(pointee)
                    && self.lays_out(pointee, sought, seen)
            }
            Type::Tuple(parts) => parts.iter().any(|part| self.lays_out(part, sought, seen)),
            Type::Std(_, parts) => {
                !changed_in_place(ty) && parts.iter().any(|part| self.lays_out(part, sought, seen))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { mutable: true, .. }
            | Type::RawPointer { .. }
            | Type::Slice(_)
            | Type::Array { .. }
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Function { .. }
            | Type::Host(_) => false,
        }
    }
}

/// The name of what stores the field `name` in an object.
pub(super) fn apart_name(name: &str) -> String {
    format!("_apart_{name}")
}

/// `value` in an object of its own.
pub(super) fn apart(value: Expression) -> Expression {
    Runtime::Apart.value().call(vec![value])
}

/// The field `name` of `ty` stored in an object, and the property that reads and writes it.
pub(super) fn stored_apart(name: &str, ty: &SwiftType) -> [Declaration; 2] {
    let stored = apart_name(name);
    let place = || Expression::SelfValue.member(&stored);
    [
        Declaration::Stored {
            name: stored.clone(),
            ty: Runtime::Apart.ty(Vec::new()),
        },
        Declaration::Computed {
            name: name.to_owned(),
            ty: ty.clone(),
            get: vec![Statement::Return(Some(
                place()
                    .member("held")
                    .call(vec![Expression::Metatype(ty.clone())]),
            ))],
            set: Some(vec![Statement::Assign {
                target: place(),
                value: apart(Expression::name("newValue")),
            }]),
        },
    ]
}
