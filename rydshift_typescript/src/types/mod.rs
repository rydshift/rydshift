//! IR types as TypeScript types.

pub mod boxed;
mod calls;
pub mod dynamic;
mod fixed;
mod iterated;
mod iterators;
pub(crate) mod known;
mod projections;
mod standard;

use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::TSType;
use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::{AssociatedTypeId, Cloning, IntType, StdAssociatedType, Type, Tys};

use super::TsCodegen;
use super::runtime::types::RuntimeType;
use crate::decisions::IntegerHolding;
use boxed::{boxed_mutable_reference, written_by_runtime};
use known::Computed;

/// `(usize, Option<usize>)`, what `Iterator::size_hint` gives.
pub(crate) fn size_hint_type() -> Type {
    let usize = Type::Int(IntType::Usize);
    Type::Tuple(Tys::new(vec![
        usize.clone(),
        Type::Std(StdType::Option, Tys::new(vec![usize])),
    ]))
}

/// Whether `ty` is the hasher a `BuildHasher` makes, which generic code holds as the runtime's
/// `Hasher` whatever it is, as it holds a type parameter bound by `Hasher`.
pub(crate) fn held_as_runtime_hasher(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Projection {
            trait_ref,
            associated: AssociatedTypeId::Std(StdAssociatedType::Hasher),
        } if trait_ref.trait_id == TraitId::Std(StdTrait::BuildHasher)
    )
}

/// Whether an integer type is held as a `bigint`: the widths a JavaScript number cannot hold,
/// unless every integer is a number, and `isize` and `usize` where the program holds them so.
pub const fn is_bigint(int: IntType, holding: IntegerHolding) -> bool {
    match int {
        IntType::I64 | IntType::I128 | IntType::U64 | IntType::U128 => {
            !matches!(holding, IntegerHolding::Number)
        }
        IntType::Isize | IntType::Usize => matches!(holding, IntegerHolding::Bigint),
        IntType::I8 | IntType::I16 | IntType::I32 | IntType::U8 | IntType::U16 | IntType::U32 => {
            false
        }
    }
}

/// Whether a pointer-sized integer has the default number-or-bigint representation.
pub const fn is_hybrid(int: IntType, holding: IntegerHolding) -> bool {
    matches!(int, IntType::Isize | IntType::Usize) && matches!(holding, IntegerHolding::Exact)
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn resolved_slice_element(&self, ty: &Type) -> Option<Type> {
        match ty {
            Type::Slice(element) => Some(element.as_ref().clone()),
            Type::Projection { .. } => {
                let resolved = self.fixed_projection(ty);
                resolved.and_then(|resolved| self.resolved_slice_element(&resolved))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Parameter(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => None,
        }
    }

    pub(super) fn parameter_maybe_unsized(&self, ty: &Type) -> bool {
        matches!(ty, Type::Parameter(_))
            && !self.bounds.borrow().iter().any(|bound| {
                bound.trait_id == TraitId::Std(StdTrait::Sized) && bound.self_ty == *ty
            })
    }

    /// The representation of a type used to instantiate a generic parameter. An unsized slice
    /// is always reached through a reference and may therefore be a mutable slice view.
    pub(crate) fn generic_argument_type(&self, ty: &Type) -> TSType<'a> {
        if matches!(ty, Type::Slice(_)) {
            self.mutable_target(ty)
        } else {
            self.compile_type(ty)
        }
    }

    /// The type arguments of a `Type::Adt` of the crate's type `symbol`, without those of its
    /// projections, which a TypeScript class is not generic at.
    pub(crate) fn adt_type_arguments<'arguments>(
        &self,
        symbol: SymbolId,
        arguments: &'arguments [Type],
    ) -> &'arguments [Type] {
        match self.index.adt(symbol) {
            Some(adt) => arguments
                .get(..adt.type_argument_count())
                .unwrap_or(arguments),
            None => arguments,
        }
    }

    /// Whether `ty` is a mutable reference to a type parameter or an associated type. Generic
    /// code cannot know whether its caller holds such a value behind a reference object or as
    /// an object in place, so the reference is either, and is read and written through the
    /// runtime.
    pub(crate) fn generic_reference(&self, ty: &Type) -> bool {
        matches!(
            ty,
            Type::Reference { mutable: true, pointee }
                if matches!(pointee.as_ref(), Type::Parameter(_) | Type::Projection { .. })
                    && self.reference_is_boxed(pointee)
        )
    }

    /// Whether `ty` is a mutable reference held as the object it refers to, which generic code,
    /// not knowing what it borrows, makes a reference object of.
    pub(crate) fn object_reference(&self, ty: &Type) -> bool {
        matches!(
            ty,
            Type::Reference { mutable: true, pointee }
                if !self.generic_reference(ty)
                    && !written_by_runtime(pointee)
                    && !self.reference_is_boxed(pointee)
        )
    }

    /// Whether a mutable borrow of `pointee` is a reference object. A callable type parameter
    /// needs one because generic code may replace the function. A type parameter or an associated
    /// type that stands for an iterator is an object, which a borrow reaches directly.
    pub(crate) fn reference_is_boxed(&self, pointee: &Type) -> bool {
        if matches!(pointee, Type::Projection { .. }) {
            let resolved = self.fixed_projection(pointee);
            if let Some(resolved) = resolved {
                return self.reference_is_boxed(&resolved);
            }
        }
        let peeled = pointee.peel_references();
        // The hasher a `BuildHasher` makes is the runtime's `Hasher`, an object a borrow
        // reaches directly, as the record of `Hash` takes it.
        if held_as_runtime_hasher(peeled) {
            return false;
        }
        let callable = matches!(peeled, Type::Parameter(parameter)
            if self.callable_parameters.borrow().contains_key(parameter));
        let iterator = match peeled {
            Type::Projection {
                trait_ref,
                associated: AssociatedTypeId::Std(StdAssociatedType::IntoIter),
            } if trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator) => true,
            // An iterator by a bound of the function's, or by what its trait declares of the
            // associated type (`type Bytes: Iterator`).
            Type::Parameter(_) | Type::Projection { .. } => {
                self.bounds.borrow().iter().any(|bound| {
                    bound.trait_id == TraitId::Std(StdTrait::Iterator) && bound.self_ty == *peeled
                }) || self.declared_iterator(peeled)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => false,
            Type::Function { .. } => return true,
        };
        if iterator {
            return false;
        }
        if callable {
            return true;
        }
        boxed_mutable_reference(pointee, self.index)
    }

    /// Whether `ty` is an associated type of a trait of the crate's that its declaration bounds
    /// by `Iterator`.
    fn declared_iterator(&self, ty: &Type) -> bool {
        let Type::Projection {
            trait_ref,
            associated,
        } = ty
        else {
            return false;
        };
        self.index
            .user_trait(trait_ref.trait_id)
            .and_then(|declaration| {
                declaration
                    .associated_types
                    .iter()
                    .find(|declared| declared.id == *associated)
            })
            .is_some_and(|declared| {
                declared
                    .bounds
                    .iter()
                    .any(|bound| bound.trait_id == TraitId::Std(StdTrait::Iterator))
            })
    }

    /// The type of a method's receiver parameter whose declared type is `declared` and which
    /// is `ty` here. A default method takes `&mut Self` as a reference object when the
    /// implementing type is value-like and as the object itself otherwise.
    pub(crate) fn receiver_type(&self, declared: &Type, ty: &Type) -> TSType<'a> {
        let by_mutable_self = matches!(
            declared,
            Type::Reference { mutable: true, pointee }
                if matches!(pointee.as_ref(), Type::Parameter(parameter) if parameter.is_self)
        );
        match ty {
            Type::Reference { pointee, .. } if by_mutable_self => self.js.ty_union(vec![
                self.compile_type(pointee),
                self.runtime_type_with_arguments(
                    RuntimeType::Ref,
                    vec![self.compile_type(pointee)],
                ),
            ]),
            _ => self.compile_type(ty),
        }
    }

    /// Whether types are written where a trait object is whatever value it was made of: inside a
    /// fat pointer, or in the type of an object's vtable.
    pub(crate) fn erasing_objects(&self) -> bool {
        self.erase_dyn.get() || !self.erased_objects.borrow().is_empty()
    }

    /// `ty`, of a parameter any code may hand a mutable reference to an object in, as that
    /// parameter takes it: each such reference the object or a reference object.
    pub(crate) fn taken_type(&self, ty: &Type) -> TSType<'a> {
        self.of_either(|| self.compile_type(ty))
    }

    /// `ty`, what a trait's method that declares `declared` gives or takes in a record. The impl
    /// may be generic code, which makes the references it gives.
    pub(crate) fn method_output(&self, declared: &Type, ty: &Type) -> TSType<'a> {
        if self.names_generic_reference(declared) {
            self.taken_type(ty)
        } else {
            self.compile_type(ty)
        }
    }

    /// What `written` writes, each mutable reference to an object in it the object or a
    /// reference object, as what a method of a record gives is: its impl may be generic code.
    pub(crate) fn of_either(&self, written: impl FnOnce() -> TSType<'a>) -> TSType<'a> {
        let outer = self.either_references.replace(true);
        let taken = written();
        self.either_references.set(outer);
        taken
    }

    pub fn ts_type(&self, ty: &Type) -> TSType<'a> {
        let js = &self.js;
        if self.either_references.get() && self.object_reference(ty) {
            self.either_references.set(false);
            let object = self.compile_type(ty);
            let placed = self.compile_type(ty);
            self.either_references.set(true);
            return js.ty_union(vec![
                object,
                self.runtime_type_with_arguments(RuntimeType::Ref, vec![placed]),
            ]);
        }
        // A trait object behind a runtime wrapper: the vtable travels with the outermost
        // pointer, beside the wrapper that holds the value.
        if !self.erase_dyn.get()
            && let Some(object) = self.fat_tail(ty)
        {
            if self.erased_objects.borrow().contains(&object) {
                return js.ty_unknown();
            }
            let vtable = if let Type::TraitObject(object) = &object {
                self.dyn_vtable_type(object)
            } else {
                None
            }
            .unwrap_or_else(|| js.ty_unknown());
            let outer = self.erase_dyn.replace(true);
            let thin = self.ts_type(ty);
            self.erase_dyn.set(outer);
            return self.runtime_type_with_arguments(RuntimeType::Dyn, vec![vtable, thin]);
        }
        match ty {
            Type::Unit => js.ty_undefined(),
            Type::Never => js.ty_never(),
            Type::Host(host) => self.host_type(host),
            Type::Bool => js.ty_boolean(),
            Type::Char | Type::Str => js.ty_string(),
            Type::Int(int) if is_bigint(*int, self.held_integers()) => js.ty_bigint(),
            // The runtime holds a pointer-sized integer as a number.
            Type::Int(int) if !self.runtime_held.get() && is_hybrid(*int, self.held_integers()) => {
                js.ty_union(vec![js.ty_number(), js.ty_bigint()])
            }
            Type::Int(_) | Type::Float(_) => js.ty_number(),
            Type::Parameter(param) if let Some(argument) = self.lambda_argument(param) => argument,
            Type::Parameter(param) => {
                let try_fold = self.try_fold.borrow().clone();
                match try_fold {
                    Some((result, accumulated)) if result == *param => self
                        .runtime_type_with_arguments(
                            RuntimeType::ControlFlow,
                            vec![
                                js.ty_ref(&self.generic_parameter(param), Vec::new()),
                                self.compile_type(&accumulated),
                            ],
                        ),
                    Some(_) | None => js.ty_ref(&self.generic_parameter(param), Vec::new()),
                }
            }
            // What stops a short-circuiting fold being written, and the flow its default makes.
            Type::Projection { .. } if let Some(folded) = self.folded_type(ty) => folded,
            // An associated type of a trait object is what the object fixes it at.
            Type::Projection {
                trait_ref,
                associated,
            } if let Type::TraitObject(object) = &trait_ref.self_ty
                && let Some((_, fixed)) =
                    object.associated.iter().find(|(id, _)| id == associated) =>
            {
                self.compile_type(fixed)
            }
            Type::Projection { .. } => self.projection_type(ty),
            // A slice of values that stay in an island, as an island function lends or gives
            // it, stays there with them.
            Type::Reference { pointee, .. }
                if self.island_signature.get()
                    && matches!(**pointee, Type::Slice(_))
                    && self.stays_in_island(pointee) =>
            {
                self.runtime_type(RuntimeType::HandleElements)
            }
            Type::Slice(element)
                if self.island_signature.get() && self.stays_in_island(element) =>
            {
                self.runtime_type(RuntimeType::HandleElements)
            }
            Type::Reference { pointee, .. } if self.resolved_slice_element(pointee).is_some() => {
                let Some(element) = self.resolved_slice_element(pointee) else {
                    return js.ty_never();
                };
                js.ty_union(vec![
                    js.ty_array(self.compile_type(&element)),
                    self.runtime_type_with_arguments(
                        RuntimeType::SliceMut,
                        vec![self.compile_type(&element)],
                    ),
                ])
            }
            Type::Reference { pointee, .. } if self.generic_reference(ty) => js.ty_union(vec![
                self.compile_type(pointee),
                self.runtime_type_with_arguments(
                    RuntimeType::Ref,
                    vec![self.compile_type(pointee)],
                ),
            ]),
            Type::Reference {
                mutable: true,
                pointee,
            } if self.reference_is_boxed(pointee) => {
                self.runtime_type_with_arguments(RuntimeType::Ref, vec![self.compile_type(pointee)])
            }
            // A shared reference, or a mutable reference to an object, is represented by its value.
            Type::Reference { pointee, .. } => self.compile_type(pointee),
            // A raw pointer is the reference it was made of, or null.
            // Erased to `*const ()`, a pointer holds whatever object it was made of.
            Type::RawPointer { pointee, .. } if matches!(pointee.as_ref(), Type::Unit) => {
                js.ty_unknown()
            }
            // Either pointer is what a `&mut` is: a value held by value is the place it is in,
            // which later writes reach.
            Type::RawPointer { pointee, .. } => js.ty_union(vec![
                self.compile_type(&Type::Reference {
                    mutable: true,
                    pointee: pointee.clone(),
                }),
                js.ty_null(),
            ]),
            Type::Tuple(fields) => js.ty_tuple(
                fields
                    .iter()
                    .map(|field| self.compile_type(field))
                    .collect(),
            ),
            Type::Array { element, .. } => js.ty_array(self.compile_type(element)),
            Type::Slice(element) => js.ty_array(self.compile_type(element)),
            Type::Function {
                params,
                output,
                cloning,
                caller: _,
                captures: _,
            } => {
                let function = self.call_type(
                    params.iter().map(|param| self.taken_type(param)).collect(),
                    self.compile_type(output),
                );
                match cloning {
                    Cloning::Shares => function,
                    Cloning::Remakes => {
                        self.runtime_type_with_arguments(RuntimeType::Remade, vec![function])
                    }
                }
            }
            // Inside the wrappers of a fat pointer the value is the concrete one.
            Type::TraitObject(_)
                if self.erase_dyn.get() || self.erased_objects.borrow().contains(ty) =>
            {
                js.ty_unknown()
            }
            Type::TraitObject(object) => match self.dyn_vtable_type(object) {
                // An object whose trait has a function supertrait holds the function it is.
                Some(vtable) => match self.callable_object_function(ty) {
                    // One made of a mutable borrow holds the place it was borrowed from.
                    Some(function) => {
                        let function = self.compile_type(&function);
                        let held = js.ty_union(vec![
                            function.clone_in(js.allocator()),
                            self.runtime_type_with_arguments(RuntimeType::Ref, vec![function]),
                        ]);
                        self.runtime_type_with_arguments(RuntimeType::Dyn, vec![vtable, held])
                    }
                    None => self.runtime_type_with_arguments(RuntimeType::Dyn, vec![vtable]),
                },
                None => js.ty_unknown(),
            },
            Type::Adt(symbol, arguments, _) => {
                let Some(span) = self.symbol_span(*symbol) else {
                    return js.ty_never();
                };
                // Its type arguments, then the types of the associated types its fields name.
                js.ty_ref(
                    &self.type_name(*symbol, span),
                    arguments
                        .iter()
                        .map(|argument| self.generic_argument_type(argument))
                        .collect(),
                )
            }
            Type::Std(_, _) => self.ts_std_type(ty),
        }
    }
}

impl TsCodegen<'_, '_> {
    /// `ty` with each projection in it the scope knows the value of written as that value.
    pub(crate) fn known_projections(&self, ty: &Type) -> Type {
        if let Some(known) = self.projections.computed(Computed::Known, ty) {
            return known;
        }
        let known = ty.replaced(&|part| {
            let value = self.fixed_projection(part)?;
            Some(self.known_projections(&value))
        });
        self.projections.remember(Computed::Known, ty, &known);
        known
    }
}
