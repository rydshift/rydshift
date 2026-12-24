//! An object of a trait of the crate's that holds pinned `Cow`s in what its methods give or are
//! lent by `&mut`: a vtable of its own, each such method of the principal trait's, spread and by
//! name, and of each supertrait's record by name, wrapped to make what it gives as the walk makes
//! it and what its `&mut` arguments hold as the call ends (`borrow/kept-objects.ts`).

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::{GenericArgument, GenericParamKind, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::types::{TraitObject, Type};

use super::given_places::function_outputs;
use super::given_walk::{Leaf, Reach, Walk};
use crate::TsCodegen;
use crate::index_number;
use crate::js::Param as JsParam;
use crate::names::value_case;

/// A method of an object's vtable whose results or `&mut` arguments are made, generic code's
/// declared type and the one at the object of each.
pub(super) struct ObjectMethod {
    /// The record the vtable holds it in by name, or none for the principal's, which it spreads.
    record: Option<String>,
    name: String,
    output: (Type, Type),
    /// Each argument the method is lent by `&mut`, by its place among the vtable method's.
    lent: Vec<(usize, (Type, Type))>,
}

impl ObjectMethod {
    /// Each type the method makes, declared and at the object: what it gives and what it is lent.
    pub(super) fn made(&self) -> impl Iterator<Item = (&Type, &Type)> {
        std::iter::once((&self.output.0, &self.output.1)).chain(
            self.lent
                .iter()
                .map(|(_, (declared, actual))| (declared, actual)),
        )
    }
}

/// `ty`, of a method of `declaration` an object of it at `arguments` calls through its vtable,
/// each of the trait's parameters at its argument and each associated type of `Self` at what the
/// object fixes it at.
fn at_object(
    ty: &Type,
    declaration: &Trait,
    arguments: &[GenericArgument],
    object: &TraitObject,
) -> Type {
    ty.replaced(&|part| {
        if let Type::Parameter(id) = part
            && !id.is_self
        {
            let position = declaration
                .generics
                .params
                .iter()
                .filter(|param| !param.id.is_self)
                .position(|param| param.id == *id)?;
            return arguments.get(position)?.as_type().cloned();
        }
        if let Type::Projection {
            trait_ref,
            associated,
        } = part
            && matches!(&trait_ref.self_ty, Type::Parameter(id) if id.is_self)
        {
            return object.fixed_by(trait_ref.trait_id, associated).cloned();
        }
        None
    })
}

impl<'a> TsCodegen<'_, 'a> {
    /// The methods an object of a trait of the crate's, `declared` at `actual`, calls through its
    /// vtable that give or are lent by `&mut` what names one of its type arguments: none where it
    /// is no object of a trait of the crate's.
    pub(super) fn object_methods(
        &self,
        declared: &Type,
        actual: &Type,
    ) -> Option<Vec<ObjectMethod>> {
        let (Type::TraitObject(declared), Type::TraitObject(actual)) = (declared, actual) else {
            return None;
        };
        let TraitId::User(symbol) = declared.trait_id else {
            return None;
        };
        let principal = self.index.user_trait(declared.trait_id)?;
        let span = self.symbol_span(symbol)?;
        let mut methods = Vec::new();
        for (held, name) in self.vtable_members(principal, span)? {
            let TraitId::User(_) = held.trait_id else {
                continue;
            };
            let declaration = self.index.user_trait(held.trait_id)?;
            let at = |object: &TraitObject| at_supertrait(&held, principal, object);
            let (declared_arguments, actual_arguments) = (at(declared), at(actual));
            let principal_own = held.trait_id == declared.trait_id;
            for method in &declaration.methods {
                // A method generic of its own is bound `Self: Sized`, no method of an object.
                if method
                    .generics
                    .params
                    .iter()
                    .any(|param| matches!(param.kind, GenericParamKind::Type))
                {
                    continue;
                }
                let Some(symbol) = self.krate.symbols.get(method.symbol) else {
                    continue;
                };
                let declared_at =
                    |ty: &Type| at_object(ty, declaration, &declared_arguments, declared);
                let actual_at = |ty: &Type| at_object(ty, declaration, &actual_arguments, actual);
                let lent: Vec<(usize, (Type, Type))> = method
                    .params
                    .iter()
                    .enumerate()
                    .filter(|(_, param)| matches!(param, Type::Reference { mutable: true, .. }))
                    .map(|(position, param)| (position, (declared_at(param), actual_at(param))))
                    .collect();
                let output = (declared_at(&method.output), actual_at(&method.output));
                let records = if principal_own {
                    vec![None, Some(name.clone())]
                } else {
                    vec![Some(name.clone())]
                };
                for record in records {
                    methods.push(ObjectMethod {
                        record,
                        name: value_case(&symbol.name),
                        output: output.clone(),
                        lent: Vec::clone(&lent),
                    });
                }
            }
        }
        Some(methods)
    }

    /// `value`, an object `declared` at `actual`, with a vtable of its own whose every method that
    /// gives or is lent what holds a pinned `Cow` makes it as `walk` does.
    pub(super) fn remade_object(
        &self,
        value: JsExpression<'a>,
        (declared, actual): (&Type, &Type),
        proofs: &[Proof],
        walk: Walk<'_>,
    ) -> JsExpression<'a> {
        let Some(methods) = self.object_methods(declared, actual) else {
            return value;
        };
        let js = &self.js;
        let gives = walk.reaching(Reach::Exclusive);
        let vtable = || js.ident("vtable");
        let record_of = |record: &Option<String>| match record {
            Some(name) => js.member(vtable(), name),
            None => vtable(),
        };
        let mut spread = Vec::new();
        let mut records: Vec<(String, Vec<(String, JsExpression<'a>)>)> = Vec::new();
        for method in &methods {
            if !method.made().any(|part| self.remakes(part, proofs, walk)) {
                continue;
            }
            let held = || js.member(record_of(&method.record), &method.name);
            let bound = js.call(js.member(held(), "bind"), [record_of(&method.record)]);
            // What a call gives is its caller's alone.
            let made = self.made_part(Some(&method.output), proofs, gives);
            let lend = self.lent_made(method, proofs, walk);
            let wrapped = self.given_by("givenMethod", vec![bound, made, lend]);
            match &method.record {
                None => spread.push((method.name.clone(), wrapped)),
                Some(name) => match records.iter_mut().find(|(known, _)| known == name) {
                    Some((_, members)) => members.push((method.name.clone(), wrapped)),
                    None => records.push((name.clone(), vec![(method.name.clone(), wrapped)])),
                },
            }
        }
        let mut members = spread;
        for (name, wrapped) in records {
            let record =
                js.object_with_computed(Some(js.member(vtable(), &name)), wrapped, Vec::new());
            members.push((name, record));
        }
        let rewrapped = js.object_with_computed(Some(vtable()), members, Vec::new());
        let param = JsParam {
            name: "vtable".to_owned(),
            ty: None,
            optional: false,
        };
        let wrap = js.arrow_expr(vec![param], rewrapped);
        // The function an object of a trait whose supertrait is a function's holds is called
        // through the object, and gives what its calls give as the walk makes it.
        let function = self
            .callable_object_function(declared)
            .zip(self.callable_object_function(actual))
            .filter(|function| self.remakes((&function.0, &function.1), proofs, gives));
        match function {
            Some((declared, actual)) => {
                let made = self.made_of(|held| {
                    match self.remade_given(held, (&declared, &actual), (proofs, gives)) {
                        Ok(made) | Err(made) => made,
                    }
                });
                self.given_by("givenCallable", vec![value, wrap, made])
            }
            None => self.given_by("givenDyn", vec![value, wrap]),
        }
    }

    /// What an object `declared` at `actual` of a trait whose supertrait is a function's gives
    /// through the function it holds, declared and at the object.
    pub(super) fn callable_output(&self, declared: &Type, actual: &Type) -> Option<(Type, Type)> {
        let declared = self.callable_object_function(declared)?;
        let actual = self.callable_object_function(actual)?;
        function_outputs(&declared, &actual)
            .map(|(declared, actual, _)| (declared.clone(), actual.clone()))
    }

    /// `(handed, lending) => { .. }`, which hands `method` each argument it is lent by `&mut` as
    /// the side it is the caller's of holds it, and makes it back as the method returns: placed
    /// for a method generic code gave, which the caller calls, and the caller's for a method of
    /// the caller's, which generic code calls.
    fn lent_made(
        &self,
        method: &ObjectMethod,
        proofs: &[Proof],
        walk: Walk<'_>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let lent = match walk.leaf {
            Leaf::Given if walk.site.is_some() => Some(Leaf::Handed(Reach::Exclusive)),
            Leaf::Handed(_) => Some(Leaf::Plain),
            Leaf::Given | Leaf::Plain | Leaf::Placed => None,
        };
        let lent = lent.map(|leaf| Walk {
            lending: "lending",
            ..walk.with(leaf)
        });
        let lends: Vec<Statement<'a>> = lent
            .iter()
            .flat_map(|lent| method.lent.iter().map(move |part| (*lent, part)))
            .filter(|(lent, (_, part))| self.remakes((&part.0, &part.1), proofs, *lent))
            .map(|(lent, (position, (declared, actual)))| {
                let at = || js.number(index_number(*position));
                let read = js.index(js.ident("handed"), at());
                let made = self.remade_within(read, (declared, actual), proofs, lent);
                js.expr_stmt(js.assign(js.target_index(js.ident("handed"), at()), made))
            })
            .collect();
        let param = |name: &str| JsParam {
            name: name.to_owned(),
            ty: None,
            optional: false,
        };
        js.arrow(vec![param("handed"), param("lending")], None, lends)
    }
}

/// The arguments of `held`, a supertrait of `principal` its vtable holds the record of, of an
/// object of `principal` at `object`'s arguments.
fn at_supertrait(held: &TraitRef, principal: &Trait, object: &TraitObject) -> Vec<GenericArgument> {
    held.with_arguments(&|param| {
        let position = principal
            .generics
            .params
            .iter()
            .filter(|own| !own.id.is_self)
            .position(|own| own.id == *param)?;
        object.arguments.get(position).cloned()
    })
    .arguments
}
