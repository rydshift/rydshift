//! What a call gives that holds values of the callee's type parameters inside another type, an
//! option, a result, a vector or an array, a tuple, a struct or an enum of the crate's, a holder
//! of the standard library's (`given_held.rs`), a reference, a pointer, a slice, an iterator or a
//! function (`given_places.rs`), or an object of a trait of the crate's (`given_objects.rs`),
//! where an impl of the crate's for every `Cow` that keeps where what its `Cow` borrows lies pins
//! one of them: each such `Cow` generic code gives is made the caller's in itself, so it stays the
//! object generic code made (`borrow/kept-given.ts`). What a call hands is walked the same way,
//! the other way at each `Cow` (`handed_within.rs`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::adt::Adt;
use rydshift_ir::body::OperandRow;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Ty, Type};

use super::given_adts::variant_fields;
use super::given_held::remade_holder;
use super::given_places::{function_outputs, iterated};
use super::given_walk::{Leaf, Walk};
use super::handed_reach::reached;
use super::kept_cows::cow_parts;
use crate::TsCodegen;
use crate::index_number;
use crate::js::Param as JsParam;
use crate::runtime::RuntimeValue;

/// What no conversion is written of: a pinned `Cow` inside a type other than those above.
pub(super) const UNWRITTEN: &str = "rydshift: a `Cow` of a type parameter whose place generic code keeps, of a borrow no conversion is written of";

/// The element of an array or a slice, or what a reference or a pointer points to, of `declared`
/// and of `actual`, the same type at a call.
fn pointees<'ty>(declared: &'ty Type, actual: &'ty Type) -> Option<(&'ty Type, &'ty Type)> {
    if let (
        Type::Array {
            element: declared, ..
        },
        Type::Array {
            element: actual, ..
        },
    )
    | (Type::Slice(declared), Type::Slice(actual))
    | (
        Type::Reference {
            pointee: declared, ..
        },
        Type::Reference {
            pointee: actual, ..
        },
    )
    | (
        Type::RawPointer {
            pointee: declared, ..
        },
        Type::RawPointer {
            pointee: actual, ..
        },
    ) = (declared, actual)
    {
        return Some((&**declared, &**actual));
    }
    None
}

/// What a value generic code gives holds of the `Cow`s an impl for every `Cow` pins.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Within {
    Nothing,
    /// Only in the types `remade_within` makes again.
    Remade,
    /// Some in another type.
    Unwritten,
}

impl Within {
    /// What a value whose parts hold `parts` holds, where it is made again part by part.
    fn of_parts(parts: impl IntoIterator<Item = Within>) -> Within {
        parts
            .into_iter()
            .fold(Within::Nothing, |held, part| match (held, part) {
                (Within::Unwritten, _) | (_, Within::Unwritten) => Within::Unwritten,
                (Within::Remade, _) | (_, Within::Remade) => Within::Remade,
                (Within::Nothing, Within::Nothing) => Within::Nothing,
            })
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The parts of `declared` and of `actual`, the same type at a call: a struct's or an enum's
    /// fields, the type arguments of any other, what a reference or a pointer points to, what a
    /// function gives and what an object of `Iterator` yields.
    pub(super) fn held_parts(&self, declared: &Type, actual: &Type) -> Vec<(Type, Type)> {
        if let (
            Type::Function {
                output: declared, ..
            },
            Type::Function { output: actual, .. },
        ) = (declared, actual)
        {
            return vec![(declared.as_ref().clone(), actual.as_ref().clone())];
        }
        if let (Type::TraitObject(declared_object), Type::TraitObject(actual_object)) =
            (declared, actual)
        {
            if let Some(item) = iterated(declared, actual) {
                return vec![item];
            }
            let named = |object: &TraitObject| {
                let bound = object.associated.iter().map(|binding| &binding.ty);
                object.types().chain(bound).cloned().collect::<Vec<_>>()
            };
            return named(declared_object)
                .into_iter()
                .zip(named(actual_object))
                .collect();
        }
        if let (Type::Adt(symbol, declared_arguments, _), Type::Adt(_, actual_arguments, _)) =
            (declared, actual)
            && let Some(adt) = self.index.adt(*symbol)
            && let (Some(declared_fields), Some(actual_fields)) = (
                variant_fields(adt, declared_arguments),
                variant_fields(adt, actual_arguments),
            )
        {
            return declared_fields
                .into_iter()
                .flatten()
                .zip(actual_fields.into_iter().flatten())
                .collect();
        }
        if let (Type::Tuple(declared_parts), Type::Tuple(actual_parts))
        | (Type::Std(_, declared_parts), Type::Std(_, actual_parts))
        | (Type::Adt(_, declared_parts, _), Type::Adt(_, actual_parts, _)) = (declared, actual)
        {
            return declared_parts
                .iter()
                .cloned()
                .zip(actual_parts.iter().cloned())
                .collect();
        }
        if let Some((declared, actual)) = pointees(declared, actual) {
            return vec![(declared.clone(), actual.clone())];
        }
        Vec::new()
    }

    /// `called`, what a call gives as `output` of what declares it `declared`, which holds values
    /// of the callee's type parameters inside another type, each `Cow` an impl for every `Cow` of
    /// `proofs` pins made the caller's.
    pub(in crate::expressions) fn given_within_cows(
        &self,
        called: JsExpression<'a>,
        (declared, proofs): (&Type, &[Proof]),
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        // A value of the parameter itself, or a shared reference to one, is
        // `given_witnessed_cow`'s and `given_by_generic`'s.
        let own = if let Type::Reference {
            mutable: false,
            pointee,
        } = declared
        {
            pointee.as_ref()
        } else {
            declared
        };
        if matches!(own, Type::Parameter(_)) {
            return called;
        }
        // Generic code gives a box of its parameter as one of a sized value or an unsized one,
        // which the type the caller has says.
        let called = if matches!(declared, Type::Std(StdType::Box, held)
            if matches!(held.first(), Some(Type::Parameter(_))))
            && self.celled_box_type(declared)
        {
            self.js.as_type(called, self.compile_type(output))
        } else {
            called
        };
        // The methods of an object it gives are lent what is placed by the rows of what it gives.
        let walk = Walk {
            site: Some((span, OperandRow::OUTPUT)),
            ..Walk::at(Leaf::Given)
        };
        match self.within((declared, output), proofs, walk) {
            Within::Nothing => called,
            Within::Remade => self.remade_within(called, (declared, output), proofs, walk),
            Within::Unwritten => {
                self.error(span, UNWRITTEN);
                called
            }
        }
    }

    /// What `Cow.plainGivenIn` is named at for a value of `generic` at `instantiated`, where the
    /// impl for every `Cow` that one of `proofs` selects keeps where what it borrows lies and the
    /// caller's `Cow` holds its borrow by value.
    pub(super) fn pinned_within<'ty>(
        &self,
        (generic, instantiated): (&Type, &'ty Type),
        proofs: &[Proof],
    ) -> Option<(&'ty Type, &'ty Type)> {
        let param = self.witnessed_cow_param(proofs, (Some(generic), instantiated))?;
        let (borrowed, owned) = cow_parts(instantiated)?;
        (self.addressed_pointee(&param) && !self.addressed_pointee(borrowed))
            .then_some((borrowed, owned))
    }

    /// What a value generic code gives as `declared`, at `actual`, holds of pinned `Cow`s.
    pub(super) fn within(
        &self,
        (declared, actual): (&Type, &Type),
        proofs: &[Proof],
        walk: Walk<'_>,
    ) -> Within {
        self.within_visiting((declared, actual), proofs, walk, &[])
    }

    /// Whether `declared`, at `actual`, names a pinned parameter in what it is generic at, or one
    /// of the parameters of the function `walk` is in.
    pub(super) fn names_pinned(
        &self,
        (declared, actual): (&Type, &Type),
        proofs: &[Proof],
        walk: Walk<'_>,
    ) -> bool {
        if let Type::Parameter(id) = declared {
            return self.held_apart(declared)
                || walk
                    .params
                    .iter()
                    .any(|own| own.id == *id && own.made.is_some())
                || self.pinned_within((declared, actual), proofs).is_some();
        }
        // A marker holds no value of what it names.
        if let Type::Std(StdType::PhantomData, _) = declared {
            return false;
        }
        // A function and an object hold what they give.
        if let Type::Function { .. } | Type::TraitObject(_) = declared {
            return self
                .held_parts(declared, actual)
                .iter()
                .any(|(declared, actual)| self.names_pinned((declared, actual), proofs, walk));
        }
        if let (Type::Tuple(declared_parts), Type::Tuple(actual_parts))
        | (Type::Std(_, declared_parts), Type::Std(_, actual_parts))
        | (Type::Adt(_, declared_parts, _), Type::Adt(_, actual_parts, _)) = (declared, actual)
        {
            return declared_parts
                .iter()
                .zip(actual_parts.iter())
                .any(|part| self.names_pinned(part, proofs, walk));
        }
        pointees(declared, actual)
            .is_some_and(|(declared, actual)| self.names_pinned((declared, actual), proofs, walk))
    }

    /// `within`, inside the structs and enums `visiting`: one met again inside itself, at any
    /// arguments, is made by its own function, generic at what makes each of its parameters, so
    /// it holds what its arguments there hold.
    fn within_visiting(
        &self,
        (declared, actual): (&Type, &Type),
        proofs: &[Proof],
        walk: Walk<'_>,
        visiting: &[SymbolId],
    ) -> Within {
        if !self.names_pinned((declared, actual), proofs, walk) {
            return Within::Nothing;
        }
        if let Type::Parameter(_) = declared {
            return Within::Remade;
        }
        let mut visiting = visiting.to_vec();
        if let (Type::Adt(symbol, declared_arguments, _), Type::Adt(_, actual_arguments, _)) =
            (declared, actual)
        {
            if visiting.contains(symbol) || walk.function(*symbol).is_some() {
                return Within::of_parts(
                    declared_arguments.iter().zip(actual_arguments.iter()).map(
                        |(declared, actual)| {
                            self.within_visiting((declared, actual), proofs, walk, &visiting)
                        },
                    ),
                );
            }
            visiting.push(*symbol);
        }
        // An iterator is made of what it yields, as it yields it.
        if let Some((declared, actual)) = iterated(declared, actual) {
            return self.within_visiting((&declared, &actual), proofs, walk, &visiting);
        }
        if let Type::TraitObject(object) = declared {
            // What its methods give and are lent, and what the function it holds gives: one that
            // gives back nothing of the `Cow` is handed only the caller's.
            let called = self.callable_output(declared, actual);
            if called.is_none() && self.object_takes_only(object) {
                return Within::Nothing;
            }
            let Some(methods) = self.object_methods(declared, actual) else {
                return Within::Unwritten;
            };
            let parts = methods
                .iter()
                .flat_map(|method| method.made())
                .chain(called.iter().map(|(declared, actual)| (declared, actual)));
            return Within::of_parts(parts.map(|(declared, actual)| {
                self.within_visiting((declared, actual), proofs, walk, &visiting)
            }));
        }
        let remade = match declared {
            Type::Std(StdType::Option | StdType::Result | StdType::Vec, _)
            | Type::Array { .. }
            | Type::Tuple(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Slice(_) => true,
            Type::Std(standard, _) => remade_holder(*standard),
            Type::Adt(symbol, _, _) => self.index.adt(*symbol).and_then(Adt::fields).is_some(),
            Type::Function { .. } => function_outputs(declared, actual).is_some(),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => false,
        };
        let parts = Within::of_parts(self.held_parts(declared, actual).iter().map(
            |(declared, actual)| self.within_visiting((declared, actual), proofs, walk, &visiting),
        ));
        match (remade, parts) {
            (true, held) | (false, held @ Within::Nothing) => held,
            (false, Within::Remade | Within::Unwritten) => Within::Unwritten,
        }
    }

    /// Whether a part, a declared type and the one at a call, is one `remade_within` makes again.
    pub(super) fn remakes(
        &self,
        (declared, actual): (&Type, &Type),
        proofs: &[Proof],
        walk: Walk<'_>,
    ) -> bool {
        self.within((declared, actual), proofs, walk) == Within::Remade
    }

    /// `value`, of `declared` at `actual`, which holds pinned `Cow`s only where it is remade, each
    /// made as `walk` makes them.
    pub(super) fn remade_within(
        &self,
        value: JsExpression<'a>,
        (declared, actual): (&Type, &Type),
        proofs: &[Proof],
        walk: Walk<'_>,
    ) -> JsExpression<'a> {
        if let Type::Parameter(id) = declared {
            // Handed what the walk lends by, for a `&mut` it meets.
            if let Some(made) = walk.made(id) {
                let lending = self.lending_of(walk);
                return self.js.call(self.js.ident(&made), [value, lending]);
            }
            let value = match self.apart_leaf(value, (id, actual), (proofs, walk)) {
                Ok(made) => return made,
                Err(value) => value,
            };
            let Some((borrowed, owned)) = self.pinned_within((declared, actual), proofs) else {
                return value;
            };
            // In itself, so every other reach of the object reads it as the caller's.
            let member = match walk.leaf {
                Leaf::Given => "plainGivenIn",
                Leaf::Plain => "plainIn",
                Leaf::Handed(_) | Leaf::Placed => {
                    return self.handed_leaf(value, (borrowed, owned), walk);
                }
            };
            return self.js.call_typed(
                self.runtime_member(RuntimeValue::Cow, member),
                vec![
                    self.compile_type(&Type::Reference {
                        mutable: false,
                        pointee: Ty::new(borrowed.clone()),
                    }),
                    self.compile_type(owned),
                ],
                vec![value],
            );
        }
        let value = match self.remade_given(value, (declared, actual), (proofs, walk)) {
            Ok(made) => return made,
            Err(value) => value,
        };
        let parts = self.held_parts(declared, actual);
        match declared {
            Type::Std(StdType::Option, _) => self.sided_by(
                "givenSome",
                &parts,
                (proofs, walk),
                vec![value, self.made_part(parts.first(), proofs, walk)],
            ),
            Type::Std(StdType::Result, _) => self.sided_by(
                "givenResult",
                &parts,
                (proofs, walk),
                vec![
                    value,
                    self.made_part(parts.first(), proofs, walk),
                    self.made_part(parts.get(1), proofs, walk),
                ],
            ),
            // A slice met by value is the array a box of one holds.
            Type::Std(StdType::Vec, _) | Type::Array { .. } | Type::Slice(_) => self.sided_by(
                reached("givenElements", walk),
                &parts,
                (proofs, walk),
                vec![value, self.made_part(parts.first(), proofs, walk)],
            ),
            Type::Tuple(_) => {
                let written = parts
                    .iter()
                    .enumerate()
                    .filter(|(_, part)| self.remakes((&part.0, &part.1), proofs, walk))
                    .map(|(index, (declared, actual))| {
                        let read = self
                            .js
                            .index(self.js.ident("held"), self.js.number(index_number(index)));
                        let made = self.remade_within(read, (declared, actual), proofs, walk);
                        (index.to_string(), made)
                    })
                    .collect::<Vec<_>>();
                let part = (declared.clone(), actual.clone());
                let rewritten = self.rewritten(&part, (proofs, walk), written);
                self.on_held(value, &part, (proofs, walk), rewritten)
            }
            Type::Adt(..) => self.remade_adt(value, (declared, actual), proofs, walk),
            Type::Std(..) => self.remade_held(value, declared, (actual, &parts), (proofs, walk)),
            Type::Reference { .. } => match parts.first() {
                Some(part) => self.remade_reference(value, declared, part, (proofs, walk)),
                None => value,
            },
            Type::RawPointer { .. } => match parts.first() {
                Some(part) => self.remade_pointer(value, part, (proofs, walk)),
                None => value,
            },
            Type::TraitObject(_) => self.remade_object(value, (declared, actual), proofs, walk),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Function { .. }
            | Type::Host(_) => value,
        }
    }

    /// `(part) => made`, which makes a part of `part`, a declared type and the one at a call, as
    /// `walk` makes it, the part itself where nothing in it is pinned.
    pub(super) fn made_part(
        &self,
        part: Option<&(Type, Type)>,
        proofs: &[Proof],
        walk: Walk<'_>,
    ) -> JsExpression<'a> {
        let read = self.js.ident("part");
        let made = match part {
            Some((declared, actual)) if self.remakes((declared, actual), proofs, walk) => {
                self.remade_within(read, (declared, actual), proofs, walk)
            }
            Some(_) | None => read,
        };
        if let Some(part) = part {
            return self.sided_arrow(("part", None), part, (proofs, walk), made);
        }
        let param = JsParam {
            name: "part".to_owned(),
            ty: None,
            optional: false,
        };
        self.js.arrow_expr(vec![param], made)
    }
}
