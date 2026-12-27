//! Type parameters bound by a trait a closure meets, which generic code takes as functions. A
//! parameter whose values may have glue is the runtime's `Owning`, which drops what the closure
//! it was made of owns; one whose values need no glue is a Swift function.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId, Generics, TraitRef};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type, Tys};

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// Whether `trait_id` is one of the traits a closure meets: generic code takes a type parameter
/// bound by one as the function type the bound spells out, and is handed no witness of it.
pub(crate) fn callable(trait_id: TraitId) -> bool {
    matches!(
        trait_id,
        TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
    )
}

/// Whose type parameters are taken as functions.
#[derive(Clone, Copy)]
pub(crate) enum ErasedOf {
    /// An impl's or a trait's.
    Parent,
    /// A function's own, which a call hands as the function's signature takes it.
    Function,
}

/// Which function trait a call of a function value is by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Called {
    Fn,
    FnMut,
    FnOnce,
}

impl Called {
    pub(crate) const fn trait_of(self) -> StdTrait {
        match self {
            Called::Fn => StdTrait::Fn,
            Called::FnMut => StdTrait::FnMut,
            Called::FnOnce => StdTrait::FnOnce,
        }
    }
}

/// What a value of a type parameter generic code takes as a function is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ErasedAs {
    /// A Swift function: of a parameter its item may neither drop nor observe as itself.
    Function,
    /// The runtime's `Owning`, which drops what the closure it was made of owns.
    Owning,
}

/// A type parameter generic code takes as a function: the parameters and the output its bound by
/// a trait a closure meets spells out, and what its values are.
#[derive(Clone)]
pub(crate) struct Erased {
    pub(crate) param: GenericParamId,
    /// The function trait whose bound erases it, which a value of the program's that implements
    /// it is called by.
    pub(crate) called: Called,
    pub(crate) params: Tys,
    pub(crate) output: Type,
    pub(crate) held: ErasedAs,
    /// Whether calls carry the caller and function-trait locations.
    pub(crate) located: bool,
}

/// Whether `param` is taken as a function by the item `bounds` are of: a bound of it by a trait a
/// closure meets erases it, as `erased` reads them.
pub(crate) fn erased_by<'bound>(
    param: &GenericParam,
    mut bounds: impl Iterator<Item = &'bound TraitRef>,
) -> bool {
    bounds
        .any(|bound| bound.self_ty == Type::Parameter(param.id.clone()) && callable(bound.trait_id))
}

/// The type parameters of `generics`, of `of`, bound by a trait a closure meets.
pub(crate) fn erased(generics: &Generics, of: ErasedOf) -> Vec<Erased> {
    let mut erased: Vec<Erased> = Vec::new();
    for bound in &generics.bounds {
        let Type::Parameter(param) = &bound.self_ty else {
            continue;
        };
        // A trait's `Self` is its protocol's `Value`, which each impl's witness names, even where
        // a function supertrait bounds it.
        if param.is_self {
            continue;
        }
        let called = match bound.trait_id {
            TraitId::Std(StdTrait::Fn) => Called::Fn,
            TraitId::Std(StdTrait::FnMut) => Called::FnMut,
            TraitId::Std(StdTrait::FnOnce) => Called::FnOnce,
            TraitId::Std(_) | TraitId::User(_) => continue,
        };
        if erased.iter().any(|known| known.param == *param) {
            continue;
        }
        let params = match bound.types().next() {
            Some(Type::Tuple(parts)) => parts.clone(),
            Some(_) | None => Tys::empty(),
        };
        let output = generics
            .projections
            .iter()
            .find(|equality| {
                matches!(
                    &equality.projection,
                    Type::Projection { trait_ref, associated: AssociatedTypeId::Std(StdAssociatedType::Output) }
                        if trait_ref.self_ty == bound.self_ty
                )
            })
            .map_or(Type::Unit, |equality| equality.value.clone());
        // A function the item may drop, or whose value it may observe as itself, as a value of
        // the program's that implements the function trait would be given back, is an `Owning`.
        let owned = generics.params.iter().any(|declared| {
            declared.id == *param && (declared.may_need_drop || declared.value_observed)
        });
        let held = match (of, owned) {
            (ErasedOf::Function | ErasedOf::Parent, true) => ErasedAs::Owning,
            (ErasedOf::Function | ErasedOf::Parent, false) => ErasedAs::Function,
        };
        erased.push(Erased {
            param: param.clone(),
            called,
            params,
            output,
            held,
            // Every erased callable accepts the two locations a function-trait call reports.
            // This includes a callable stored in a generic type: methods of that type call the
            // same stored value at their own sites.
            located: matches!(of, ErasedOf::Function | ErasedOf::Parent),
        });
    }
    erased
}

/// The type parameters of `generics`, a function's, an impl's or a trait's, it takes as the
/// runtime's `Owning`.
pub(crate) fn owning_params(generics: &Generics) -> Vec<GenericParamId> {
    erased(generics, ErasedOf::Function)
        .into_iter()
        .filter(|erased| erased.held == ErasedAs::Owning)
        .map(|erased| erased.param)
        .collect()
}

/// What a callable takes and gives, and whether a call of it hands it the two locations a
/// function-trait call reports, after what it takes.
pub(crate) struct Signature {
    pub(crate) params: Tys,
    pub(crate) output: Type,
    pub(crate) located: bool,
}

impl Signature {
    /// The signature as generic code calls it through a function-trait bound, which hands the
    /// locations whether or not the callable itself tracks its caller.
    pub(crate) fn located(self) -> Self {
        Signature {
            located: true,
            ..self
        }
    }
}

/// The function or closure an `AssertUnwindSafe` of `ty` holds, where it holds one, by its
/// signature.
pub(crate) fn asserted_function(ty: &Type) -> Option<Signature> {
    let Type::Std(StdType::AssertUnwindSafe, held) = ty else {
        return None;
    };
    let Some(Type::Function {
        params,
        output,
        caller,
        ..
    }) = held.first()
    else {
        return None;
    };
    Some(Signature {
        params: params.clone(),
        output: (**output).clone(),
        located: caller.tracks(),
    })
}

impl SwiftCodegen<'_> {
    /// The signature of `ty`, where it is a callable.
    pub(crate) fn signature(&self, ty: &Type) -> Option<Signature> {
        let (params, output) = self.callable_signature(ty)?;
        Some(Signature {
            params,
            output,
            located: self.takes_locations(ty),
        })
    }

    /// The runtime `wrapper` of a callable of `signature`, generic at its arguments and result.
    pub(crate) fn callable_wrapper_type(
        &self,
        wrapper: Runtime,
        signature: &Signature,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let mut parts = Vec::new();
        for param in &signature.params {
            parts.push(self.swift_type(param, span)?);
        }
        if signature.located {
            parts.push(Runtime::Location.ty(Vec::new()));
            parts.push(Runtime::Location.ty(Vec::new()));
        }
        parts.push(self.swift_type(&signature.output, span)?);
        Some(wrapper.ty(parts))
    }

    /// The type parameter a `<P as Deref>::Target` is the target of, where the item being
    /// generated takes `P` as a function: a pointer to a callable points to the same function,
    /// which the witness of its `Deref` is required to give.
    fn pointed_callable(&self, ty: &Type) -> Option<Type> {
        let Type::Projection {
            trait_ref,
            associated: AssociatedTypeId::Std(StdAssociatedType::Target),
        } = ty
        else {
            return None;
        };
        let Type::Parameter(param) = &trait_ref.self_ty else {
            return None;
        };
        (matches!(
            trait_ref.trait_id,
            TraitId::Std(StdTrait::Deref | StdTrait::DerefMut)
        ) && self.is_erased(param))
        .then(|| trait_ref.self_ty.clone())
    }

    /// The Swift type of a callable of `signature` that generic code takes as a function, with
    /// the two locations it is handed: its `Owning` where `owning`, else the function.
    pub(crate) fn located_callable_type(
        &self,
        signature: Signature,
        owning: bool,
        span: SpanId,
    ) -> Option<SwiftType> {
        if owning {
            return self.callable_wrapper_type(Runtime::Owning, &signature.located(), Some(span));
        }
        let mut function = self.function_type(&signature.params, &signature.output, Some(span))?;
        if let SwiftType::Function { params, .. } = &mut function {
            params.push(Runtime::Location.ty(Vec::new()));
            params.push(Runtime::Location.ty(Vec::new()));
        }
        Some(function)
    }

    /// What the item being generated takes `param` as, where it takes it as a function.
    fn erased_as(&self, param: &GenericParamId) -> Option<ErasedAs> {
        self.erased
            .borrow()
            .iter()
            .find(|erased| erased.param == *param)
            .map(|erased| erased.held)
    }

    /// Whether the item being generated takes `param` as a function.
    pub(crate) fn is_erased(&self, param: &GenericParamId) -> bool {
        self.erased_as(param).is_some()
    }

    /// Whether the item being generated takes `param` as the runtime's `Owning`.
    pub(crate) fn owning_erased(&self, param: &GenericParamId) -> bool {
        self.erased_as(param) == Some(ErasedAs::Owning)
    }

    /// Whether calls of `param` carry the caller and function-trait locations.
    pub(crate) fn located_erased(&self, param: &GenericParamId) -> bool {
        self.erased
            .borrow()
            .iter()
            .find(|erased| erased.param == *param)
            .is_some_and(|erased| erased.located)
    }

    /// The Swift type of a value of the type parameter `erased`.
    pub(crate) fn erased_type(&self, erased: &Erased, span: Option<SpanId>) -> Option<SwiftType> {
        let values = self
            .library_called
            .borrow()
            .as_ref()
            .and_then(|valued| self.called_with_values_of(erased, valued));
        let erased = values.as_ref().unwrap_or(erased);
        self.called_by_program(|| match erased.held {
            ErasedAs::Function => {
                let mut function = self.function_type(&erased.params, &erased.output, span)?;
                if erased.located
                    && let SwiftType::Function { params, .. } = &mut function
                {
                    params.push(Runtime::Location.ty(Vec::new()));
                    params.push(Runtime::Location.ty(Vec::new()));
                }
                Some(function)
            }
            ErasedAs::Owning => {
                let mut parts = Vec::new();
                for param in &erased.params {
                    parts.push(self.swift_type(param, span)?);
                }
                if erased.located {
                    parts.push(Runtime::Location.ty(Vec::new()));
                    parts.push(Runtime::Location.ty(Vec::new()));
                }
                parts.push(self.swift_type(&erased.output, span)?);
                Some(Runtime::Owning.ty(parts))
            }
        })
    }

    /// What a value of `ty` takes and gives where it is a function value: a closure, a function,
    /// a `dyn Fn…`, or a type parameter the item being generated takes as a function.
    pub(crate) fn callable_signature(&self, ty: &Type) -> Option<(Tys, Type)> {
        if let Some(pointer) = self.pointed_callable(ty) {
            return self.callable_signature(&pointer);
        }
        match ty {
            Type::Function { params, output, .. } => Some((params.clone(), (**output).clone())),
            Type::Parameter(param) => self
                .erased
                .borrow()
                .iter()
                .find(|erased| erased.param == *param)
                .map(|erased| (erased.params.clone(), erased.output.clone())),
            Type::Std(StdType::AssertUnwindSafe, arguments) => arguments
                .first()
                .and_then(|held| self.callable_signature(held)),
            // Rust represents a borrow of a callable as another callable. Swift likewise passes
            // the closure value, so library adapters need the pointee's signature.
            Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
                self.callable_signature(pointee)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Projection { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::TraitObject(_)
            | Type::Host(_) => None,
        }
    }

    /// Whether a call of a function value of `ty` hands it the locations it reports, after what it
    /// takes: a `#[track_caller]` closure or function, or a type parameter the item being
    /// generated takes as a located function, in a box or behind a borrow.
    pub(crate) fn takes_locations(&self, ty: &Type) -> bool {
        if let Some(pointer) = self.pointed_callable(ty) {
            return self.takes_locations(&pointer);
        }
        match ty {
            Type::Function { caller, .. } => caller.tracks(),
            Type::Parameter(param) => self.located_erased(param),
            Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
                self.takes_locations(pointee)
            }
            Type::Std(StdType::Box, held) => {
                held.first().is_some_and(|held| self.takes_locations(held))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Projection { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::TraitObject(_)
            | Type::Host(_) => false,
        }
    }

    /// Whether a value of `ty` is the runtime's `Owning`: a closure that owns a value with glue,
    /// a box of a function, or a type parameter the item being generated takes as one.
    pub(crate) fn is_owning(&self, ty: &Type) -> bool {
        if let Some(pointer) = self.pointed_callable(ty) {
            return self.is_owning(&pointer);
        }
        match ty {
            Type::Function {
                captures, cloning, ..
            } => self.owning_closure(captures, *cloning),
            Type::Parameter(param) => self.owning_erased(param),
            Type::Std(StdType::Box, held) => held
                .first()
                .is_some_and(|held| self.callable_signature(held).is_some()),
            Type::Std(StdType::AssertUnwindSafe, held) => held.first().is_some_and(|held| {
                self.callable_signature(held).is_some() || self.is_owning(held)
            }),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::TraitObject(_)
            | Type::Host(_) => false,
        }
    }
}
