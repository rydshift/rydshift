//! A function handed generic code that takes or gives a value of one of the code's type parameters,
//! at a `Cow` an impl of the crate's for every `Cow` pins (`kept_cows.rs`): one that takes and gives
//! that `Cow` as the impl holds it. And a value lent `inout` that holds such a `Cow`, lent as a
//! variable of the callee's type.

use rydshift_ir::call::{Call, Proof};
use rydshift_ir::generics::Generics;
use rydshift_ir::item::Function;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use super::handed_within::CrossedTypes;
use super::kept_cows::cow_parts;
use crate::body::Lowering;
use crate::calls::passed::Deferred;
use crate::generics::callables::{Erased, ErasedOf, erased};
use crate::generics::crossed::inout::constant;
use crate::generics::type_params;
use crate::items::recast::Crossing;
use crate::items::traits::erased_associated::forwarded::adts::local::recast_handed;
use crate::swift::{
    Expression as SwiftExpression, Function as SwiftFunction, Statement, Type as SwiftType,
};
use crate::types::parameter;

/// Each type parameter a call instantiates, with what it is there.
type Instances<'ty> = Vec<(Type, &'ty Type)>;

impl Lowering<'_, '_> {
    /// Each of `values`, of types `arguments`, of `call`, which hands them to `function`, declared within
    /// `parent`, that an impl for every `Cow` pins, as that impl holds it: made once what the call
    /// instantiates is the callee's in the caller's terms.
    pub(crate) fn witnessed_values(
        &mut self,
        values: &mut [SwiftExpression],
        (arguments, (function, parent, call)): (&[&Type], (&Function, Option<&Generics>, &Call)),
        span: SpanId,
        (out, deferred): (&mut [Statement], &mut Vec<Deferred>),
    ) -> Option<()> {
        self.witnessed_cows(values, (arguments, function, &call.proofs), span);
        self.witnessed_callables(values, (function, parent, call), span);
        let params = function.parameter_types();
        let declared: Vec<&Type> = params.iter().map(AsRef::as_ref).collect();
        self.lent_within_cows(
            values,
            (arguments, &declared, &call.proofs),
            span,
            (out, deferred),
        )
    }

    /// Each of `values`, what `call` hands `function`, declared within `parent`, that is a function
    /// one of their type parameters is taken as, made to take and give what impls for every `Cow`
    /// pin as they hold it.
    fn witnessed_callables(
        &self,
        values: &mut [SwiftExpression],
        (function, parent, call): (&Function, Option<&Generics>, &Call),
        span: SpanId,
    ) {
        let instances: Instances<'_> = parent
            .into_iter()
            .chain(std::iter::once(&function.generics))
            .flat_map(type_params)
            .map(|param| Type::Parameter(param.id.clone()))
            .zip(&call.type_arguments)
            .collect();
        let pinned = self.pinned_cows(&instances, &call.proofs, span);
        if pinned.is_empty() {
            return;
        }
        let mut callables: Vec<Erased> = parent
            .map(|generics| erased(generics, ErasedOf::Parent))
            .unwrap_or_default();
        callables.extend(erased(&function.generics, ErasedOf::Function));
        for (value, declared) in values.iter_mut().zip(function.parameter_types()) {
            let Type::Parameter(param) = declared.peel_references() else {
                continue;
            };
            let Some(callable) = callables.iter().find(|callable| callable.param == *param) else {
                continue;
            };
            if let Some(made) =
                self.witnessed_callable(value.clone(), callable, (&instances, &pinned), span)
            {
                *value = made;
            }
        }
    }

    /// The type each parameter of `instances` that one of `proofs` pins at a `Cow` is held as.
    fn pinned_cows(
        &self,
        instances: &Instances<'_>,
        proofs: &[Proof],
        span: SpanId,
    ) -> Vec<(String, SwiftType)> {
        instances
            .iter()
            .filter_map(|(generic, instantiated)| {
                let Type::Parameter(id) = generic else {
                    return None;
                };
                let param = self.witnessed_cow_param(proofs, (generic, instantiated))?;
                let form = self.witnessed_cow_form(&param, cow_parts(instantiated)?, span)?;
                Some((parameter(id), form))
            })
            .collect()
    }

    /// `value`, the function handed for `callable`, as the callee takes it: none where that is how
    /// the caller holds it.
    fn witnessed_callable(
        &self,
        value: SwiftExpression,
        callable: &Erased,
        (instances, pinned): (&Instances<'_>, &[(String, SwiftType)]),
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let at = |ty: &Type, whole: bool| {
            ty.with_parameters(&|id| {
                let name = parameter(id);
                if !whole && pinned.iter().any(|(known, _)| *known == name) {
                    return None;
                }
                instances.iter().find_map(|(generic, instantiated)| {
                    matches!(generic, Type::Parameter(other) if other == id)
                        .then(|| (*instantiated).clone())
                })
            })
        };
        let written = |whole: bool| {
            let params = callable.params.iter().map(|param| at(param, whole));
            let written = Erased {
                params: Tys::new(params.collect()),
                output: at(&callable.output, whole),
                ..callable.clone()
            };
            self.module.erased_type(&written, Some(span))
        };
        let (own, held) = (written(true)?, written(false)?.substituted(pinned));
        if own == held {
            return None;
        }
        let made = recast_handed(
            self.module,
            span,
            value,
            (&own, &held),
            (Crossing::Moved, Vec::new()),
        );
        self.crossed_or_refused(made, span)
    }

    /// Each of `values`, of types `arguments` at `span` to what declares them `declared`, that is lent
    /// `inout` and holds values of its type parameters one of `proofs` pins, lent as a variable of
    /// the callee's type: a mutable slice's a view of the caller's elements, and any other's a value
    /// made of the place, which is made the caller's again as the call ends, however it does.
    pub(crate) fn lent_within_cows(
        &mut self,
        values: &mut [SwiftExpression],
        (arguments, declared, proofs): (&[&Type], &[&Type], &[Proof]),
        span: SpanId,
        (out, deferred): (&mut [Statement], &mut Vec<Deferred>),
    ) -> Option<()> {
        for (position, ((value, argument), declared)) in
            values.iter_mut().zip(arguments).zip(declared).enumerate()
        {
            let (
                SwiftExpression::InOut(place),
                Type::Reference {
                    pointee: declared_place,
                    ..
                },
                Type::Reference {
                    pointee: actual_place,
                    ..
                },
            ) = (&*value, declared, *argument)
            else {
                continue;
            };
            let place = (**place).clone();
            let viewed = matches!(actual_place.as_ref(), Type::Slice(_));
            let types = if viewed {
                (*declared, *argument)
            } else {
                (declared_place.as_ref(), actual_place.as_ref())
            };
            let Some(CrossedTypes { own, held, laid }) =
                self.crossed_types(types, proofs, (span, position))
            else {
                continue;
            };
            if own == held {
                continue;
            }
            let crossing = if viewed {
                Crossing::Placed
            } else {
                Crossing::Moved
            };
            // The variable the slice was to be lent in is only read where the view is lent instead.
            if viewed && let SwiftExpression::Name(name) = &place {
                constant(name, out);
            }
            let made = recast_handed(
                self.module,
                span,
                place.clone(),
                (&own, &held),
                (crossing, laid),
            );
            let lent = self.fresh("lent");
            let mut before = vec![Statement::Var {
                name: lent.clone(),
                ty: Some(held.clone()),
                value: Some(self.crossed_or_refused(made, span)?),
            }];
            let mut written = Vec::new();
            if !viewed {
                let back = recast_handed(
                    self.module,
                    span,
                    SwiftExpression::name(&lent),
                    (&held, &own),
                    (Crossing::Moved, Vec::new()),
                );
                // Swift's compiler crashes on a closure made in a `defer`, so a local function made
                // before it writes the place back.
                let function = self.fresh("written_back");
                before.push(Statement::Local(SwiftFunction {
                    name: function.clone(),
                    is_static: false,
                    generics: Vec::new(),
                    params: Vec::new(),
                    throws: None,
                    output: SwiftType::unit(),
                    requirements: Vec::new(),
                    body: Some(vec![Statement::Assign {
                        target: place,
                        value: self.crossed_or_refused(back, span)?,
                    }]),
                }));
                written.push(Statement::Expression(
                    SwiftExpression::name(&function).call(Vec::new()),
                ));
            }
            deferred.push(Deferred {
                made: before,
                written,
            });
            *value = SwiftExpression::InOut(Box::new(SwiftExpression::Name(lent)));
        }
        Some(())
    }

    /// `made`, refused at `span` where no conversion makes it.
    fn crossed_or_refused(
        &self,
        made: Option<SwiftExpression>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if made.is_none() {
            self.module.error(
                span,
                "rydshift: a `Cow` of a type parameter whose place generic code keeps, of a borrow no conversion is written of",
            );
        }
        made
    }
}
