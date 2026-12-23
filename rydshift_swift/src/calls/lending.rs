//! An object of the runtime's a call of the crate's function lends where the callee takes a `&mut`
//! of a type parameter.

use rydshift_ir::expression::Expression;
use rydshift_ir::item::Function;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::crossed::lent_places::lent_pointee;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

impl<'ir> Lowering<'ir, '_> {
    /// `values`, the arguments of a call of `function`, each a `MutRef` where the parameter is a
    /// `&mut` of a type parameter and the argument one of an object of the runtime's, which is the
    /// object: generic code writes through the reference, and the object takes what it writes in
    /// place, as an assignment through a `&mut` of it does.
    pub(super) fn lent_objects(
        &mut self,
        values: &mut [SwiftExpression],
        arguments: &'ir [Expression],
        function: &'ir Function,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let params = function.parameter_types();
        let functions = erased(&function.generics, ErasedOf::Function);
        for (position, ((value, argument), param)) in
            values.iter_mut().zip(arguments).zip(&params).enumerate()
        {
            if crate::items::inout::passed_place(self.module.context, function, position).is_some()
            {
                continue;
            }
            // An argument of a trait object's type is a borrow of one, which the resolver makes
            // the object itself.
            let borrowed = match &argument.ty {
                Type::TraitObject(_) => Some(&argument.ty),
                other => lent_pointee(other),
            };
            let (Some(generic), Some(pointee)) = (lent_pointee(param), borrowed) else {
                continue;
            };
            if !matches!(generic, Type::Parameter(_) | Type::Projection { .. }) {
                continue;
            }
            // One the callee takes as a function crosses as its `Owning` (`handed_callables`).
            if let Type::Parameter(lent_param) = generic
                && functions.iter().any(|erased| erased.param == *lent_param)
            {
                continue;
            }
            // An object the resolver hands as itself is lent as the place of it too.
            if matches!(argument.ty, Type::TraitObject(_)) {
                *value = self.spilled_object_place(value.clone(), pointee, span, out)?;
            } else {
                if matches!(pointee, Type::Slice(_)) {
                    *value = self.laid_operand(value.clone(), span, position);
                }
                self.lend_generic_place(value, (&argument.ty, param), span, out)?;
            }
        }
        Some(())
    }

    /// `value`, of `argument`, made the `MutRef` generic code takes it as where `declared` is a
    /// `&mut` of a type parameter or a projection and `argument` one of an object of the
    /// runtime's or of a slice, which is the object or a `MutSlice`; left as it is otherwise.
    pub(crate) fn lend_generic_place(
        &mut self,
        value: &mut SwiftExpression,
        (argument, declared): (&Type, &Type),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        if let Some(Type::Parameter(_) | Type::Projection { .. }) = lent_pointee(declared)
            && let Some(pointee) = lent_pointee(argument)
        {
            if matches!(pointee, Type::Slice(_)) {
                *value = value.clone().member("genericPlace");
            } else if mutable_reference_is_object(pointee) {
                *value = self.spilled_object_place(value.clone(), pointee, span, out)?;
            }
        }
        Some(())
    }

    /// `value`, an object of the runtime's of `pointee`, made once, as the `MutRef` of it.
    fn spilled_object_place(
        &mut self,
        value: SwiftExpression,
        pointee: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let object = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        self.lent_object_reference(object, pointee, span)
    }

    /// A directly represented runtime `object` as the `MutRef` generic code uses for `&mut T`.
    pub(crate) fn lent_object_reference(
        &mut self,
        object: SwiftExpression,
        pointee: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        // Rust writes no value into an unsized place: a `&mut` of one is only read.
        let sized = !matches!(pointee, Type::TraitObject(_));
        let ty = self.ty(pointee, span)?;
        let written = self.fresh("written");
        // The object takes what replaces it in place, and gives back its old contents.
        let exchanged = sized.then(|| {
            let replacing = self.fresh("replacing");
            Argument {
                label: Some("exchange".to_owned()),
                value: SwiftExpression::Closure {
                    params: vec![(replacing.clone(), ty.clone())],
                    throws: None,
                    output: ty.clone(),
                    body: vec![Statement::Return(Some(
                        object
                            .clone()
                            .member("replace")
                            .call_labelled("with", SwiftExpression::Name(replacing)),
                    ))],
                },
            }
        });
        let mut arguments = vec![
            Argument {
                label: Some("get".to_owned()),
                value: SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: ty.clone(),
                    body: vec![Statement::Return(Some(object.clone()))],
                },
            },
            Argument {
                label: Some("set".to_owned()),
                value: SwiftExpression::Closure {
                    params: vec![(written.clone(), ty)],
                    throws: None,
                    output: SwiftType::unit(),
                    body: if sized {
                        vec![Statement::Let {
                            name: "_".to_owned(),
                            ty: None,
                            value: Some(
                                object
                                    .member("replace")
                                    .call_labelled("with", SwiftExpression::Name(written)),
                            ),
                        }]
                    } else {
                        Vec::new()
                    },
                },
            },
        ];
        arguments.extend(exchanged);
        Some(Runtime::MutRef.value().call_with(arguments))
    }
}
