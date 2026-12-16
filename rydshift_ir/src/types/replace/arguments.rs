//! `with_arguments` substitution for `Type`, `TraitRef`, `ConstArgument`, and `ArrayLength`.

use crate::call::ConstArgument;
use crate::expression::Literal;
use crate::generics::{GenericArgument, GenericParamId, TraitRef};

use super::super::{ArrayLength, Captures, ComputedLength, TraitObject, Ty, Type};
use super::{try_map_associated, try_map_generic_args, try_map_tys};

impl Type {
    /// The type with each parameter that `replace` gives an argument for replaced by it: a type
    /// parameter by a type, and a const parameter by a constant wherever a type names one, as an
    /// argument of a projection, of a type of the crate's or of a trait object, or as an array's
    /// length.
    pub fn with_arguments(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
    ) -> Type {
        self.try_with_arguments(replace)
            .unwrap_or_else(|| self.clone())
    }

    fn try_with_arguments(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
    ) -> Option<Type> {
        if !self.flags().has_any_param() {
            return None;
        }
        let step = |part: &Type| part.try_with_arguments(replace);
        let step_const = |constant: &ConstArgument| constant.try_with_arguments(replace);
        match self {
            Type::Parameter(parameter) => match replace(parameter)? {
                GenericArgument::Type(ty) => Some(ty),
                GenericArgument::Const(_) => None,
            },
            Type::Reference { mutable, pointee } => {
                if !pointee.flags().has_any_param() {
                    return None;
                }
                pointee
                    .try_with_arguments(replace)
                    .map(|new_pointee| Type::Reference {
                        mutable: *mutable,
                        pointee: Ty::new(new_pointee),
                    })
            }
            Type::RawPointer { mutable, pointee } => {
                if !pointee.flags().has_any_param() {
                    return None;
                }
                pointee
                    .try_with_arguments(replace)
                    .map(|new_pointee| Type::RawPointer {
                        mutable: *mutable,
                        pointee: Ty::new(new_pointee),
                    })
            }
            Type::Tuple(parts) => {
                if !parts.flags().has_any_param() {
                    return None;
                }
                try_map_tys(parts, &step).map(Type::Tuple)
            }
            Type::Array { element, length } => {
                let new_el = element
                    .flags()
                    .has_any_param()
                    .then(|| element.try_with_arguments(replace))
                    .flatten();
                let new_len = length.try_with_arguments(replace);
                if new_el.is_none() && new_len.is_none() {
                    return None;
                }
                Some(Type::Array {
                    element: new_el.map_or_else(|| element.clone(), Ty::new),
                    length: new_len.unwrap_or_else(|| length.clone()),
                })
            }
            Type::Slice(element) => {
                if !element.flags().has_any_param() {
                    return None;
                }
                element
                    .try_with_arguments(replace)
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
                    .has_any_param()
                    .then(|| try_map_tys(params, &step))
                    .flatten();
                let new_output = output
                    .flags()
                    .has_any_param()
                    .then(|| output.try_with_arguments(replace))
                    .flatten();
                let new_captures = match captures {
                    Captures::Owned(owned) if owned.flags().has_any_param() => {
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
                let new_args = try_map_generic_args(&object.arguments, &step, &step_const);
                let new_assoc = try_map_associated(&object.associated, &step, &step_const);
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
                let new_parts = parts
                    .flags()
                    .has_any_param()
                    .then(|| try_map_tys(parts, &step))
                    .flatten();
                let mut new_consts: Option<Vec<ConstArgument>> = None;
                for (index, constant) in consts.iter().enumerate() {
                    if let Some(first_changed) = step_const(constant) {
                        let mut out = Vec::with_capacity(consts.len());
                        out.extend(consts.iter().take(index).cloned());
                        out.push(first_changed);
                        for rest in consts.iter().skip(index.saturating_add(1)) {
                            out.push(step_const(rest).unwrap_or_else(|| rest.clone()));
                        }
                        new_consts = Some(out);
                        break;
                    }
                }
                if new_parts.is_none() && new_consts.is_none() {
                    return None;
                }
                Some(Type::Adt(
                    *symbol,
                    new_parts.unwrap_or_else(|| parts.clone()),
                    new_consts.map_or_else(|| consts.clone(), Box::new),
                ))
            }
            Type::Std(std_type, parts) => {
                if !parts.flags().has_any_param() {
                    return None;
                }
                try_map_tys(parts, &step).map(|new_parts| Type::Std(*std_type, new_parts))
            }
            Type::Projection {
                trait_ref,
                associated,
            } => trait_ref
                .try_with_arguments(replace)
                .map(|new_ref| Type::Projection {
                    trait_ref: Box::new(new_ref),
                    associated: associated.clone(),
                }),
            Type::Host(host) => Some(Type::Host(Box::new(
                host.map_arguments(|argument| argument.with_arguments(replace)),
            ))),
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

impl TraitRef {
    fn try_with_arguments(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
    ) -> Option<Self> {
        let step = |part: &Type| part.try_with_arguments(replace);
        let step_const = |constant: &ConstArgument| constant.try_with_arguments(replace);
        let new_self = self.self_ty.try_with_arguments(replace);
        let new_args = try_map_generic_args(&self.arguments, &step, &step_const);
        if new_self.is_none() && new_args.is_none() {
            return None;
        }
        Some(Self {
            trait_id: self.trait_id,
            self_ty: new_self.unwrap_or_else(|| self.self_ty.clone()),
            arguments: new_args.unwrap_or_else(|| self.arguments.clone()),
        })
    }

    /// The trait reference with each parameter `replace` gives an argument for replaced by it, in
    /// its type and its arguments (`Type::with_arguments`).
    pub fn with_arguments(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
    ) -> Self {
        self.try_with_arguments(replace)
            .unwrap_or_else(|| self.clone())
    }
}

impl ConstArgument {
    fn try_with_arguments(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
    ) -> Option<Self> {
        match self {
            Self::Parameter(parameter) => match replace(parameter)? {
                GenericArgument::Const(constant) => Some(constant),
                GenericArgument::Type(_) => None,
            },
            Self::Value { .. } | Self::Built { .. } => None,
        }
    }

    /// The constant, where it is a const parameter `replace` gives a constant for, that constant.
    /// One computed of parameters keeps them, as rustc's spelling of it identifies it.
    pub fn with_arguments(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
    ) -> Self {
        self.try_with_arguments(replace)
            .unwrap_or_else(|| self.clone())
    }
}

impl ArrayLength {
    fn try_with_arguments(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
    ) -> Option<Self> {
        let Self::Parameter(parameter) = self else {
            return None;
        };
        match replace(parameter)? {
            GenericArgument::Const(ConstArgument::Parameter(other)) => Some(Self::Parameter(other)),
            GenericArgument::Const(ConstArgument::Value {
                value:
                    Literal::Int {
                        magnitude,
                        negative: false,
                    },
                ..
            }) => u64::try_from(magnitude).ok().map(Self::Constant),
            GenericArgument::Const(ConstArgument::Built { expression, key }) => {
                Some(Self::Computed(ComputedLength { expression, key }))
            }
            GenericArgument::Const(ConstArgument::Value { .. }) | GenericArgument::Type(_) => None,
        }
    }

    /// The length, where it is a const parameter `replace` gives a constant for, that constant.
    pub fn with_arguments(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
    ) -> Self {
        self.try_with_arguments(replace)
            .unwrap_or_else(|| self.clone())
    }
}
