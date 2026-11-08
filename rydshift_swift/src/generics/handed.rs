//! What a call hands a type parameter of a function's own that it takes as the runtime's
//! `Owning`: a closure that owns a value with glue as itself, which the callee then owns; a
//! function or a closure that owns nothing as an `Owning` of it with nothing to drop; and a borrow
//! of one as an `Owning` with nothing to drop that calls through the borrow. Generic code that
//! holds such a value inside another, or gives one back, where its caller holds it otherwise is
//! refused.

use std::borrow::Cow;

use rydshift_ir::generics::{GenericParam, GenericParamId, Generics};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use super::callables::{ErasedOf, erased, owning_params};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::{Runtime, owning_of, panics};
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::{changed_in_place, substituted};

/// A function of the crate's a call hands values to.
pub(crate) struct Callee<'callee> {
    /// The generics of the impl or the trait it is a member of.
    pub(crate) parent: Option<&'callee Generics>,
    pub(crate) own: &'callee Generics,
    /// The declared type of each parameter, the receiver's first.
    pub(crate) params: Vec<Cow<'callee, Type>>,
    pub(crate) output: &'callee Type,
}

/// The type parameters a callee takes as `Owning`, and what a call instantiates its generics at.
struct Instantiation<'call> {
    owning: &'call [GenericParamId],
    params: &'call [GenericParam],
    arguments: &'call [Type],
}

/// Whether `ty` names one of `owning`.
fn mentions(ty: &Type, owning: &[GenericParamId]) -> bool {
    let mut found = Vec::new();
    ty.collect_parameters(&mut found);
    found.iter().any(|param| owning.contains(param))
}

/// The parameter of `owning` that `ty` is, where it is one.
fn owning_param<'ty>(ty: &'ty Type, owning: &[GenericParamId]) -> Option<&'ty GenericParamId> {
    if let Type::Parameter(param) = ty
        && owning.contains(param)
    {
        return Some(param);
    }
    None
}

impl SwiftCodegen<'_> {
    /// Whether the callee holds a value of `declared`, a type of its own, otherwise than its caller
    /// holds the type `instantiation` makes of it: a parameter it takes as `Owning` the caller
    /// holds as a Swift function, or a closure that owns one where the caller's owns nothing.
    fn held_otherwise(&self, declared: &Type, instantiation: &Instantiation<'_>) -> bool {
        let otherwise = |part: &Type| self.held_otherwise(part, instantiation);
        let instantiated =
            |part: &Type| substituted(part, instantiation.params, instantiation.arguments);
        match declared {
            Type::Parameter(param) => {
                instantiation.owning.contains(param) && !self.is_owning(&instantiated(declared))
            }
            // A box of a function is its `Owning` on both sides.
            Type::Std(StdType::Box, parts)
                if parts
                    .first()
                    .and_then(|held| owning_param(held, instantiation.owning))
                    .is_some() =>
            {
                false
            }
            Type::Function {
                params,
                output,
                captures,
                cloning,
                ..
            } => {
                let changed = match captures {
                    Captures::Owned(held) => {
                        held.iter().any(|part| mentions(part, instantiation.owning))
                            && !self.owning_closure(
                                &Captures::Owned(held.iter().map(instantiated).collect()),
                                *cloning,
                            )
                    }
                    Captures::None | Captures::Unknown => false,
                };
                changed || params.iter().any(otherwise) || otherwise(output)
            }
            Type::Reference { pointee, .. } | Type::Slice(pointee) => otherwise(pointee),
            Type::Array { element, .. } => otherwise(element),
            Type::Tuple(parts) | Type::Adt(_, parts) | Type::Std(_, parts) => {
                parts.iter().any(otherwise)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => false,
        }
    }

    /// What a value of `ty` takes and gives, where it is a function value or a box of one.
    fn called_signature(&self, ty: &Type) -> Option<(Vec<Type>, Type)> {
        if let Type::Std(StdType::Box, held) = ty {
            return held
                .first()
                .and_then(|inner| self.callable_signature(inner));
        }
        self.callable_signature(ty)
    }

    /// The runtime's `Owning` of a function that takes `params` and gives `output`.
    fn owning_type(&self, params: &[Type], output: &Type, span: SpanId) -> Option<SwiftType> {
        let mut parts = Vec::new();
        for param in params {
            parts.push(self.swift_type(param, Some(span))?);
        }
        parts.push(self.swift_type(output, Some(span))?);
        Some(Runtime::Owning.ty(parts))
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `values`, the arguments of a call of `callee` at `type_arguments`, of the types
    /// `argument_types`, each handed as the runtime's `Owning` where the callee takes its
    /// parameter, or what it borrows, as one.
    pub(crate) fn handed_callables(
        &mut self,
        values: &mut [SwiftExpression],
        argument_types: &[&Type],
        callee: &Callee<'_>,
        type_arguments: &[Type],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let erased = erased(callee.own, ErasedOf::Function);
        let owning = owning_params(callee.own);
        if erased.is_empty() {
            return Some(());
        }
        let params: Vec<GenericParam> = callee
            .parent
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&callee.own.params)
            .cloned()
            .collect();
        let instantiation = Instantiation {
            owning: &owning,
            params: &params,
            arguments: type_arguments,
        };
        for ((value, argument), declared) in
            values.iter_mut().zip(argument_types).zip(&callee.params)
        {
            if let Type::Parameter(param) = &**declared
                && erased.iter().any(|callable| callable.param == *param)
                && !matches!(argument.peel_references(), Type::Function { caller, .. } if caller.tracks())
            {
                *value = self.located_callable(value.clone(), argument, span, out)?;
            }
            *value = match &**declared {
                Type::Parameter(param) if owning.contains(param) => {
                    self.owning_moved_in(value.clone(), argument, span, out)?
                }
                Type::Reference { mutable, pointee }
                    if owning_param(pointee, &owning).is_some() =>
                {
                    let Type::Reference {
                        mutable: borrowed,
                        pointee: held,
                    } = argument
                    else {
                        self.module.error(
                            span,
                            "rydshift: a borrow of a closure handed as other than a borrow",
                        );
                        return None;
                    };
                    if borrowed != mutable {
                        self.module.error(
                            span,
                            "rydshift: a borrow of a closure handed as other than a borrow",
                        );
                        return None;
                    }
                    if *mutable {
                        self.owning_place(value.clone(), held, span, out)?
                    } else {
                        self.owning_viewed(value.clone(), held, span, out)?
                    }
                }
                other => {
                    if self.module.held_otherwise(other, &instantiation) {
                        return self.refuse_held_otherwise(span);
                    }
                    continue;
                }
            };
        }
        if self.module.held_otherwise(callee.output, &instantiation) {
            return self.refuse_held_otherwise(span);
        }
        Some(())
    }

    /// An ordinary callable as the caller-taking value generic code uses. The extra location is
    /// ignored, so the ordinary closure itself keeps its native calling convention.
    fn located_callable(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some((params, output)) = self.module.called_signature(ty) else {
            return self
                .module
                .unsupported(Some(span), "this value handed to generic code as a closure");
        };
        let target = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        let mut taken = Vec::new();
        for param in &params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        taken.push((self.fresh("caller"), Runtime::Location.ty(Vec::new())));
        taken.push((self.fresh("trait_caller"), Runtime::Location.ty(Vec::new())));
        let arguments = taken
            .iter()
            .take(params.len())
            .map(|(name, _)| SwiftExpression::Name(name.clone()))
            .collect();
        let called = if self.module.is_owning(ty) {
            target.clone().member("call").call(arguments).tried()
        } else {
            target.clone().call(arguments).tried()
        };
        let function = SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: self.ty(&output, span)?,
            body: vec![Statement::Return(Some(called))],
        };
        if !self.module.is_owning(ty) {
            return Some(function);
        }
        Some(Runtime::Owning.value().call_with(vec![
            Argument {
                label: None,
                value: function,
            },
            Argument {
                label: Some("drop".to_owned()),
                value: SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    body: vec![Statement::Expression(
                        target.member("drop").call(Vec::new()).tried(),
                    )],
                },
            },
        ]))
    }

    fn refuse_held_otherwise<T>(&self, span: SpanId) -> Option<T> {
        self.module.unsupported(
            Some(span),
            "generic code that holds a closure it is handed inside another value or gives it back, handed one that owns nothing with a destructor",
        )
    }

    /// `value`, of `ty`, as the `Owning` a parameter taken as one is handed, which the callee
    /// owns: a closure that owns a value with glue moves in as itself.
    fn owning_moved_in(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Type::Std(StdType::AssertUnwindSafe, arguments) = ty
            && let Some(held) = arguments.first()
        {
            return self.owning_moved_in(crate::types::asserted(value, ty), held, span, out);
        }
        if self.module.is_owning(ty) {
            return Some(value);
        }
        if matches!(ty, Type::Reference { .. }) {
            return self.owning_through_borrow(value, ty, span, out);
        }
        if self.module.callable_signature(ty).is_none() {
            return self
                .module
                .unsupported(Some(span), "this value handed to generic code as a closure");
        }
        Some(owning_of(value))
    }

    /// `value`, a shared borrow of `held`, which is the value it borrows, as the `Owning` a borrow
    /// of a parameter taken as one is handed, which the callee only calls.
    fn owning_viewed(
        &mut self,
        value: SwiftExpression,
        held: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if self.module.is_owning(held) {
            return Some(value);
        }
        self.owning_moved_in(value, held, span, out)
    }

    /// `value`, a `&mut` of `held`, as one of the `Owning` a `&mut` of a parameter taken as one
    /// is handed: a `MutRef` of an `Owning` already, or one that reads the function in the place
    /// as an `Owning` with nothing to drop and writes the function an `Owning` is made of.
    fn owning_place(
        &mut self,
        value: SwiftExpression,
        held: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if changed_in_place(held) {
            return self.module.unsupported(
                Some(span),
                "a `&mut` of this closure handed to generic code",
            );
        }
        if self.module.is_owning(held) {
            return Some(value);
        }
        let Some((params, output)) = self.module.callable_signature(held) else {
            return self.module.unsupported(
                Some(span),
                "a `&mut` of this closure handed to generic code",
            );
        };
        let place = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        let owning = self.module.owning_type(&params, &output, span)?;
        let written = self.fresh("written");
        Some(Runtime::MutRef.value().call_with(vec![
            Argument {
                label: Some("get".to_owned()),
                value: SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: owning.clone(),
                    body: vec![Statement::Return(Some(owning_of(
                        place.clone().member("value"),
                    )))],
                },
            },
            Argument {
                label: Some("set".to_owned()),
                value: SwiftExpression::Closure {
                    params: vec![(written.clone(), owning)],
                    throws: None,
                    output: SwiftType::unit(),
                    body: vec![Statement::Assign {
                        target: place.member("value"),
                        value: SwiftExpression::Name(written).member("function"),
                    }],
                },
            },
        ]))
    }

    /// `value`, a borrow `borrow` of a function value, as an `Owning` with nothing to drop that
    /// calls the function through the borrow, as Rust's impls of the traits a closure meets for a
    /// reference to one do.
    fn owning_through_borrow(
        &mut self,
        value: SwiftExpression,
        borrow: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // A shared borrow is the value it borrows, and a `&mut` of an object of the runtime's is
        // the object; any other `&mut` is a `MutRef` of its place.
        let Type::Reference { mutable, pointee } = borrow else {
            return self
                .module
                .unsupported(Some(span), "this value handed to generic code as a closure");
        };
        let held = &**pointee;
        let place = if *mutable && !changed_in_place(held) {
            value.member("value")
        } else {
            value
        };
        let Some((params, output)) = self.module.called_signature(held) else {
            return self
                .module
                .unsupported(Some(span), "this value handed to generic code as a closure");
        };
        let target = if self.settled(&place) {
            place
        } else {
            self.spill(place, out)
        };
        if !self.module.is_owning(held) {
            return Some(owning_of(target));
        }
        let mut taken = Vec::new();
        for param in &params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        let handed = taken
            .iter()
            .map(|(name, _)| SwiftExpression::Name(name.clone()))
            .collect();
        Some(owning_of(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: self.ty(&output, span)?,
            body: vec![Statement::Return(Some(
                target.member("call").call(handed).tried(),
            ))],
        }))
    }
}
