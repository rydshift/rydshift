//! A type with parts of it replaced: the one walk every substitution of a back end goes through,
//! so that a projection, a function's or a trait object's types are substituted as the rest are.

mod arguments;

use crate::call::ConstArgument;
use crate::generics::{GenericArgument, GenericParamId, TraitRef};

use super::{Captures, ObjectBinding, TraitObject, Ty, Type, TypeFlags, Tys};

/// Maps `parts` with `map_ty`, returning `None` when every element is unchanged (structural sharing).
fn try_map_tys(parts: &Tys, map_ty: &impl Fn(&Type) -> Option<Type>) -> Option<Tys> {
    let slice = parts.as_slice();
    for (index, part) in slice.iter().enumerate() {
        if let Some(first_changed) = map_ty(part) {
            let mut out = Vec::with_capacity(slice.len());
            out.extend(slice.iter().take(index).cloned());
            out.push(first_changed);
            for rest in slice.iter().skip(index.saturating_add(1)) {
                out.push(map_ty(rest).unwrap_or_else(|| rest.clone()));
            }
            return Some(Tys::new(out));
        }
    }
    None
}

fn try_map_generic_args(
    arguments: &[GenericArgument],
    map_ty: &impl Fn(&Type) -> Option<Type>,
    map_const: &impl Fn(&ConstArgument) -> Option<ConstArgument>,
) -> Option<Vec<GenericArgument>> {
    for (index, argument) in arguments.iter().enumerate() {
        let changed = match argument {
            GenericArgument::Type(ty) => map_ty(ty).map(GenericArgument::Type),
            GenericArgument::Const(constant) => map_const(constant).map(GenericArgument::Const),
        };
        if let Some(first_changed) = changed {
            let mut out = Vec::with_capacity(arguments.len());
            out.extend(arguments.iter().take(index).cloned());
            out.push(first_changed);
            for rest in arguments.iter().skip(index.saturating_add(1)) {
                out.push(match rest {
                    GenericArgument::Type(ty) => {
                        GenericArgument::Type(map_ty(ty).unwrap_or_else(|| ty.clone()))
                    }
                    GenericArgument::Const(constant) => GenericArgument::Const(
                        map_const(constant).unwrap_or_else(|| constant.clone()),
                    ),
                });
            }
            return Some(out);
        }
    }
    None
}

/// Maps the types `associated` fixes and the arguments of the traits that declare them,
/// returning `None` when every binding is unchanged.
fn try_map_associated(
    associated: &[ObjectBinding],
    map_ty: &impl Fn(&Type) -> Option<Type>,
    map_const: &impl Fn(&ConstArgument) -> Option<ConstArgument>,
) -> Option<Vec<ObjectBinding>> {
    let mapped = |binding: &ObjectBinding| {
        let arguments = try_map_generic_args(&binding.arguments, map_ty, map_const);
        let ty = map_ty(&binding.ty);
        (arguments.is_some() || ty.is_some()).then(|| ObjectBinding {
            trait_id: binding.trait_id,
            arguments: arguments.unwrap_or_else(|| binding.arguments.clone()),
            associated: binding.associated.clone(),
            ty: ty.unwrap_or_else(|| binding.ty.clone()),
        })
    };
    for (index, binding) in associated.iter().enumerate() {
        if let Some(first_changed) = mapped(binding) {
            let mut out = Vec::with_capacity(associated.len());
            out.extend(associated.iter().take(index).cloned());
            out.push(first_changed);
            for rest in associated.iter().skip(index.saturating_add(1)) {
                out.push(mapped(rest).unwrap_or_else(|| rest.clone()));
            }
            return Some(out);
        }
    }
    None
}

impl Type {
    /// Summary flags of this type (O(1) for interned children).
    pub fn flags(&self) -> TypeFlags {
        TypeFlags::of_type(self)
    }

    /// Structural-sharing helper for `replaced`: returns `None` when nothing changed.
    fn try_replaced(&self, replace: &impl Fn(&Type) -> Option<Type>) -> Option<Type> {
        if let Some(replaced) = replace(self) {
            return Some(replaced);
        }
        let step = |part: &Type| part.try_replaced(replace);
        match self {
            Type::Reference { mutable, pointee } => {
                pointee
                    .try_replaced(replace)
                    .map(|new_pointee| Type::Reference {
                        mutable: *mutable,
                        pointee: Ty::new(new_pointee),
                    })
            }
            Type::RawPointer { mutable, pointee } => {
                pointee
                    .try_replaced(replace)
                    .map(|new_pointee| Type::RawPointer {
                        mutable: *mutable,
                        pointee: Ty::new(new_pointee),
                    })
            }
            Type::Tuple(parts) => try_map_tys(parts, &step).map(Type::Tuple),
            Type::Array { element, length } => {
                element.try_replaced(replace).map(|new_el| Type::Array {
                    element: Ty::new(new_el),
                    length: length.clone(),
                })
            }
            Type::Slice(element) => element
                .try_replaced(replace)
                .map(|new_el| Type::Slice(Ty::new(new_el))),
            Type::Function {
                params,
                output,
                captures,
                cloning,
                caller,
            } => {
                let new_params = try_map_tys(params, &step);
                let new_output = output.try_replaced(replace);
                let new_captures = match captures {
                    Captures::Owned(owned) => try_map_tys(owned, &step).map(Captures::Owned),
                    Captures::None | Captures::Pointer | Captures::Unknown => None,
                };
                if new_params.is_none() && new_output.is_none() && new_captures.is_none() {
                    return None;
                }
                Some(Type::Function {
                    params: new_params.unwrap_or_else(|| params.clone()),
                    output: new_output.map_or_else(|| output.clone(), Ty::new),
                    captures: new_captures.unwrap_or_else(|| captures.clone()),
                    cloning: *cloning,
                    caller: *caller,
                })
            }
            Type::TraitObject(object) => {
                let new_args = try_map_generic_args(&object.arguments, &step, &|_| None);
                let new_assoc = try_map_associated(&object.associated, &step, &|_| None);
                if new_args.is_none() && new_assoc.is_none() {
                    return None;
                }
                Some(Type::TraitObject(Box::new(TraitObject {
                    trait_id: object.trait_id,
                    arguments: new_args.unwrap_or_else(|| object.arguments.clone()),
                    associated: new_assoc.unwrap_or_else(|| object.associated.clone()),
                })))
            }
            Type::Adt(symbol, parts, consts) => try_map_tys(parts, &step)
                .map(|new_parts| Type::Adt(*symbol, new_parts, consts.clone())),
            Type::Std(std_type, parts) => {
                try_map_tys(parts, &step).map(|new_parts| Type::Std(*std_type, new_parts))
            }
            Type::Projection {
                trait_ref,
                associated,
            } => {
                let new_self = trait_ref.self_ty.try_replaced(replace);
                let new_args = try_map_generic_args(&trait_ref.arguments, &step, &|_| None);
                if new_self.is_none() && new_args.is_none() {
                    return None;
                }
                Some(Type::Projection {
                    trait_ref: Box::new(TraitRef {
                        trait_id: trait_ref.trait_id,
                        self_ty: new_self.unwrap_or_else(|| trait_ref.self_ty.clone()),
                        arguments: new_args.unwrap_or_else(|| trait_ref.arguments.clone()),
                    }),
                    associated: associated.clone(),
                })
            }
            Type::Host(host) => {
                if host.arguments().is_empty() {
                    return None;
                }
                Some(Type::Host(Box::new(
                    host.map_arguments(|argument| argument.replaced(replace)),
                )))
            }
            Type::Parameter(_)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_) => None,
        }
    }

    /// The type with each part of it that `replace` gives a replacement for replaced, outermost
    /// first: a part replaced is not walked again.
    pub fn replaced(&self, replace: &impl Fn(&Type) -> Option<Type>) -> Type {
        self.try_replaced(replace).unwrap_or_else(|| self.clone())
    }

    /// The type with each type parameter that `replace` gives a type for replaced by it.
    pub fn with_parameters(&self, replace: &impl Fn(&GenericParamId) -> Option<Type>) -> Type {
        self.try_with_parameters(replace)
            .unwrap_or_else(|| self.clone())
    }

    fn try_with_parameters(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<Type>,
    ) -> Option<Type> {
        if !self.flags().has_type_param() {
            return None;
        }
        let step = |part: &Type| part.try_with_parameters(replace);
        match self {
            Type::Parameter(parameter) => replace(parameter),
            Type::Reference { mutable, pointee } => {
                if !pointee.flags().has_type_param() {
                    return None;
                }
                pointee
                    .try_with_parameters(replace)
                    .map(|new_pointee| Type::Reference {
                        mutable: *mutable,
                        pointee: Ty::new(new_pointee),
                    })
            }
            Type::RawPointer { mutable, pointee } => {
                if !pointee.flags().has_type_param() {
                    return None;
                }
                pointee
                    .try_with_parameters(replace)
                    .map(|new_pointee| Type::RawPointer {
                        mutable: *mutable,
                        pointee: Ty::new(new_pointee),
                    })
            }
            Type::Tuple(parts) => {
                if !parts.flags().has_type_param() {
                    return None;
                }
                try_map_tys(parts, &step).map(Type::Tuple)
            }
            Type::Array { element, length } => {
                if !element.flags().has_type_param() {
                    return None;
                }
                element
                    .try_with_parameters(replace)
                    .map(|new_el| Type::Array {
                        element: Ty::new(new_el),
                        length: length.clone(),
                    })
            }
            Type::Slice(element) => {
                if !element.flags().has_type_param() {
                    return None;
                }
                element
                    .try_with_parameters(replace)
                    .map(|new_el| Type::Slice(Ty::new(new_el)))
            }
            Type::Function {
                params,
                output,
                captures,
                cloning,
                caller,
            } => {
                let new_params = params
                    .flags()
                    .has_type_param()
                    .then(|| try_map_tys(params, &step))
                    .flatten();
                let new_output = output
                    .flags()
                    .has_type_param()
                    .then(|| output.try_with_parameters(replace))
                    .flatten();
                let new_captures = match captures {
                    Captures::Owned(owned) if owned.flags().has_type_param() => {
                        try_map_tys(owned, &step).map(Captures::Owned)
                    }
                    Captures::Owned(_) | Captures::None | Captures::Pointer | Captures::Unknown => {
                        None
                    }
                };
                if new_params.is_none() && new_output.is_none() && new_captures.is_none() {
                    return None;
                }
                Some(Type::Function {
                    params: new_params.unwrap_or_else(|| params.clone()),
                    output: new_output.map_or_else(|| output.clone(), Ty::new),
                    captures: new_captures.unwrap_or_else(|| captures.clone()),
                    cloning: *cloning,
                    caller: *caller,
                })
            }
            Type::TraitObject(object) => {
                let new_args = try_map_generic_args(&object.arguments, &step, &|_| None);
                let new_assoc = try_map_associated(&object.associated, &step, &|_| None);
                if new_args.is_none() && new_assoc.is_none() {
                    return None;
                }
                Some(Type::TraitObject(Box::new(TraitObject {
                    trait_id: object.trait_id,
                    arguments: new_args.unwrap_or_else(|| object.arguments.clone()),
                    associated: new_assoc.unwrap_or_else(|| object.associated.clone()),
                })))
            }
            Type::Adt(symbol, parts, consts) => {
                if !parts.flags().has_type_param() {
                    return None;
                }
                try_map_tys(parts, &step)
                    .map(|new_parts| Type::Adt(*symbol, new_parts, consts.clone()))
            }
            Type::Std(std_type, parts) => {
                if !parts.flags().has_type_param() {
                    return None;
                }
                try_map_tys(parts, &step).map(|new_parts| Type::Std(*std_type, new_parts))
            }
            Type::Projection {
                trait_ref,
                associated,
            } => {
                let new_self = trait_ref.self_ty.try_with_parameters(replace);
                let new_args = try_map_generic_args(&trait_ref.arguments, &step, &|_| None);
                if new_self.is_none() && new_args.is_none() {
                    return None;
                }
                Some(Type::Projection {
                    trait_ref: Box::new(TraitRef {
                        trait_id: trait_ref.trait_id,
                        self_ty: new_self.unwrap_or_else(|| trait_ref.self_ty.clone()),
                        arguments: new_args.unwrap_or_else(|| trait_ref.arguments.clone()),
                    }),
                    associated: associated.clone(),
                })
            }
            Type::Host(host) => {
                Some(Type::Host(Box::new(host.map_arguments(|argument| {
                    argument.with_parameters(replace)
                }))))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_) => None,
        }
    }
}

#[cfg(test)]
mod tests;
