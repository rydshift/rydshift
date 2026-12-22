//! Whether a value holds what a conversion turns.

use rydshift_ir::adt::{Adt, Field, Representation};
use rydshift_ir::call::{ConstArgument, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::{Called, Origin, Turning};

/// rustc's default `recursion_limit`, past which it instantiates no type.
const RECURSION_LIMIT: usize = 128;

impl TsCodegen<'_, '_> {
    /// Whether the caller's `actual`, which the callee declares as `declared`, holds what
    /// `turning` turns.
    pub(in crate::expressions) fn holds_turned(
        &self,
        declared: &Type,
        actual: &Type,
        turning: Turning<'_>,
    ) -> bool {
        let Turning::References(origin) = turning else {
            return self.holds_turned_within(declared, actual, turning, &mut Vec::new());
        };
        if matches!(
            actual,
            Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Parameter(_)
                | Type::Projection { .. }
        ) {
            return false;
        }
        let asked = (declared.clone(), actual.clone(), origin);
        if let Some(known) = self.reference_holders.borrow().get(&asked) {
            return *known;
        }
        let holds = self.holds_turned_within(declared, actual, turning, &mut Vec::new());
        // What a parameter is differs between the functions that bound it.
        if !actual.flags().has_any_param() {
            self.reference_holders.borrow_mut().insert(asked, holds);
        }
        holds
    }

    /// The same, inside the structs and enums `within`, which a recursive one reaches again.
    pub(super) fn holds_turned_within(
        &self,
        declared: &Type,
        actual: &Type,
        turning: Turning<'_>,
        within: &mut Vec<Type>,
    ) -> bool {
        match turning {
            Turning::Callables(Called {
                call,
                generics: (parent, own),
            }) => {
                if self
                    .callable_parameter_type(declared, parent, own)
                    .is_some()
                {
                    let held = actual.peel_references();
                    return self.callable_borrow(actual)
                        || matches!(
                            held,
                            Type::Adt(..) | Type::Std(StdType::AssertUnwindSafe, _)
                        ) && call.callable_proofs().any(|proof| {
                            matches!(
                                proof.trait_ref.trait_id,
                                TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
                            ) && proof.trait_ref.self_ty.peel_references() == held
                        });
                }
            }
            Turning::References(origin) => {
                return self.holds_references(declared, actual, origin, within);
            }
        }
        // A marker of a type, a hasher's builder and an enum's discriminant hold no value of it.
        if let Type::Std(
            StdType::PhantomData | StdType::BuildHasherDefault | StdType::Discriminant,
            _,
        ) = declared
        {
            return false;
        }
        if let (Type::Std(_, held), Type::Std(_, made)) | (Type::Tuple(held), Type::Tuple(made)) =
            (declared, actual)
        {
            return held
                .iter()
                .zip(made)
                .any(|(held, made)| self.holds_turned_within(held, made, turning, within));
        }
        if let (Type::Array { element: held, .. }, Type::Array { element: made, .. })
        | (Type::Slice(held), Type::Slice(made))
        | (Type::Reference { pointee: held, .. }, Type::Reference { pointee: made, .. }) =
            (declared, actual)
        {
            return self.holds_turned_within(held, made, turning, within);
        }
        self.adt_holds_turned(declared, actual, turning, within)
    }

    /// Whether the struct or enum `actual`, which the callee declares as `declared`, holds what
    /// `turning` turns in a field.
    pub(super) fn adt_holds_turned(
        &self,
        declared: &Type,
        actual: &Type,
        turning: Turning<'_>,
        within: &mut Vec<Type>,
    ) -> bool {
        let (Type::Adt(symbol, held, held_constants), Type::Adt(made_symbol, made, made_constants)) =
            (declared, actual)
        else {
            return false;
        };
        // A type that holds itself is met again; one whose arguments grow as it nests holds no
        // value deeper than rustc instantiates a type.
        let nested = within
            .iter()
            .filter(|outer| matches!(outer, Type::Adt(outer_symbol, ..) if outer_symbol == symbol))
            .count();
        if symbol != made_symbol || within.contains(actual) || nested >= RECURSION_LIMIT {
            return false;
        }
        let Some(adt) = self.index.adt(*symbol) else {
            return false;
        };
        let Representation::Fields(fields) = &adt.representation else {
            return false;
        };
        within.push(actual.clone());
        let holds = fields.variants.iter().any(|variant| {
            variant.fields.iter().any(|field| {
                let declared = declared_field(adt, field, (held, held_constants), turning);
                let actual = adt.field_type(&field.ty, made, made_constants);
                self.holds_turned_within(&declared, &actual, turning.inside(), within)
                    && !self.turned_as_read(&declared, &actual, turning)
            })
        });
        let _left = within.pop();
        holds
    }

    /// Whether the field `declared` of a struct or an enum, which `actual` is, is turned each
    /// time it is read, and so never where it is held: a reference, alone or in an option, a
    /// result or a tuple.
    pub(super) fn turned_as_read(
        &self,
        declared: &Type,
        actual: &Type,
        turning: Turning<'_>,
    ) -> bool {
        matches!(turning, Turning::References(_))
            && self.turned_by_value(declared, actual, Origin::Declared)
    }
}

/// The type `field` is declared to hold where the callee holds its struct or enum at `held`: of
/// what generic code put there, the field as the struct declares it, as any code may have
/// written it.
pub(super) fn declared_field(
    adt: &Adt,
    field: &Field,
    (held, constants): (&[Type], &[ConstArgument]),
    turning: Turning<'_>,
) -> Type {
    match turning {
        Turning::Callables(_) => adt.field_type(&field.ty, held, constants),
        Turning::References(_) => field.ty.clone(),
    }
}
