//! How a call of the crate's function hands its arguments: an object of the runtime's lent where
//! the callee takes a `&mut` of a type parameter, and content a protocol's builder makes.

use rydshift_ir::expression::Expression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::host::swift::conformance::BuilderTypes;
use rydshift_ir::item::{Code, Function};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::generics::callables::{ErasedOf, erased};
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
        let Code::Body { params, .. } = &function.code else {
            return Some(());
        };
        let functions = erased(&function.generics, ErasedOf::Function);
        for (position, ((value, argument), param)) in
            values.iter_mut().zip(arguments).zip(params).enumerate()
        {
            if crate::items::inout::passed_place(function, position).is_some() {
                continue;
            }
            // An argument of a trait object's type is a borrow of one, which the resolver makes
            // the object itself.
            let borrowed = match &argument.ty {
                Type::TraitObject(_) => Some(&argument.ty),
                other => lent(other),
            };
            let (Some(generic), Some(pointee)) = (lent(&param.ty), borrowed) else {
                continue;
            };
            let Type::Parameter(lent_param) = generic else {
                continue;
            };
            // One the callee takes as a function crosses as its `Owning` (`handed_callables`).
            if functions.iter().any(|erased| erased.param == *lent_param) {
                continue;
            }
            // A mutable slice is lent to generic code as the place of its elements.
            if matches!(pointee, Type::Slice(_)) {
                *value = value.clone().member("genericPlace");
                continue;
            }
            // An object the resolver hands as itself is lent as the place of it too.
            if !mutable_reference_is_object(pointee) && !matches!(argument.ty, Type::TraitObject(_))
            {
                continue;
            }
            let object = if self.settled(value) {
                value.clone()
            } else {
                self.spill(value.clone(), out)
            };
            *value = self.lent_object_reference(object, pointee, span)?;
        }
        Some(())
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

    /// A directly represented runtime `object` handed to a generic Swift `inout`. The temporary
    /// receives a replacement, then transfers its complete state back to the object Rust lent.
    pub(crate) fn lent_object_inout(
        &mut self,
        object: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> SwiftExpression {
        let temporary = self.fresh("lent");
        out.push(Statement::Var {
            name: temporary.clone(),
            ty: None,
            value: Some(object.clone()),
        });
        out.push(Statement::Defer(vec![Statement::Let {
            name: "_".to_owned(),
            ty: None,
            value: Some(
                object
                    .member("replace")
                    .call_labelled("with", SwiftExpression::Name(temporary.clone())),
            ),
        }]));
        SwiftExpression::InOut(Box::new(SwiftExpression::Name(temporary)))
    }

    /// `values`, the arguments of a call of `function`, each made as a protocol's builder makes
    /// content where the parameter it is handed as is of a type parameter that protocol holds:
    /// Swift sees no tuple of views as a view, and its builder's tuple view is one. Every argument
    /// is held first, so each is evaluated in Rust's order.
    pub(super) fn built_arguments(
        &mut self,
        values: &mut [SwiftExpression],
        arguments: &'ir [Expression],
        function: &'ir Function,
        bounds: &[&TraitRef],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let Code::Body { params, .. } = &function.code else {
            return Some(());
        };
        let builders: Vec<Option<&BuilderTypes>> = params
            .iter()
            .map(|param| self.module.builder_holding(bounds, &param.ty))
            .collect();
        if builders.iter().all(Option::is_none) {
            return Some(());
        }
        for value in values.iter_mut() {
            if !self.settled(value) {
                *value = self.spill(value.clone(), out);
            }
        }
        for ((value, argument), builder) in values.iter_mut().zip(arguments).zip(builders) {
            if let Some(builder) = builder {
                *value = self.built_value(value.clone(), &argument.ty, builder, span, out)?;
            }
        }
        Some(())
    }
}

/// What `ty` lends mutably: what a `&mut`, or a pin of one, refers to.
fn lent(ty: &Type) -> Option<&Type> {
    let reference = if let Type::Std(StdType::Pin, pinned) = ty {
        pinned.first()?
    } else {
        ty
    };
    if let Type::Reference {
        mutable: true,
        pointee,
    } = reference
    {
        Some(pointee)
    } else {
        None
    }
}
