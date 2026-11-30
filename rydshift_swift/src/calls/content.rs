//! Content a call of the crate's function hands its generic code, where a protocol with a builder
//! holds the type parameter: made as the builder makes it, since Swift's generic code is bounded by
//! the protocol, which Rust's tuples and a value Swift holds in a box do not conform to.

use std::cell::Cell;

use rydshift_ir::expression::Expression;
use rydshift_ir::generics::{GenericParamId, Generics, TraitRef};
use rydshift_ir::host::swift::conformance::BuilderTypes;
use rydshift_ir::item::{Code, Function};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::generics::type_params;
use crate::swift::{Expression as SwiftExpression, Statement};

/// The function a call is of, and the types its own and its parent's parameters are there.
pub(super) struct Called<'ir, 'call> {
    pub(super) function: &'ir Function,
    pub(super) parent: Option<&'ir Generics>,
    pub(super) type_arguments: &'call [Type],
}

/// Content that is other than itself to its builder, of a type parameter of the callee's.
struct Content<'ir> {
    parameter: &'ir GenericParamId,
    builder: &'ir BuilderTypes,
}

impl<'ir> Called<'ir, '_> {
    fn generics(&self) -> impl Iterator<Item = &'ir Generics> + Clone + use<'ir> {
        self.parent.into_iter().chain([&self.function.generics])
    }

    fn bounds(&self) -> impl Iterator<Item = &'ir TraitRef> + Clone + use<'ir> {
        self.generics().flat_map(|generics| &generics.bounds)
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `values`, the arguments of a call of `called`, each made as a protocol's builder makes
    /// content where the parameter it is handed as is of a type parameter that protocol holds.
    /// Every argument is held first, so each is evaluated in Rust's order.
    pub(super) fn built_arguments(
        &mut self,
        values: &mut [SwiftExpression],
        arguments: &'ir [Expression],
        called: &Called<'ir, '_>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let contents = self.contents(called, span)?;
        if contents.is_empty() {
            return Some(());
        }
        for content in &contents {
            if holds_otherwise(called, content.parameter) {
                self.module.error(
                    span,
                    "rydshift: generic code holds its content other than as itself, and what a builder makes of content is handed to it made",
                );
                return None;
            }
        }
        let Code::Body { params, .. } = &called.function.code else {
            return Some(());
        };
        for value in values.iter_mut() {
            if !self.settled(value) {
                *value = self.spill(value.clone(), out);
            }
        }
        for ((value, argument), param) in values.iter_mut().zip(arguments).zip(params) {
            let content = contents.iter().find(|content| {
                matches!(&param.ty, Type::Parameter(parameter) if parameter == content.parameter)
            });
            if let Some(content) = content {
                *value =
                    self.built_value(value.clone(), &argument.ty, content.builder, span, out)?;
            }
        }
        Some(())
    }

    /// The content a call of `called` hands that is other than itself to its builder.
    fn contents(&self, called: &Called<'ir, '_>, span: SpanId) -> Option<Vec<Content<'ir>>> {
        let bounds: Vec<&TraitRef> = called.bounds().collect();
        let mut contents = Vec::new();
        for (param, ty) in called
            .generics()
            .flat_map(type_params)
            .zip(called.type_arguments)
        {
            let parameter = Type::Parameter(param.id.clone());
            if let Some(builder) = self.module.builder_holding(&bounds, &parameter)
                && self.module.reshaped(ty, builder, Some(span))?
            {
                contents.push(Content {
                    parameter: &param.id,
                    builder,
                });
            }
        }
        Some(contents)
    }
}

/// Whether `called` takes, gives or bounds by `content`, a type parameter of its own or its
/// parent's, other than as a parameter of exactly it, or within a type of the platform's.
fn holds_otherwise(called: &Called<'_, '_>, content: &GenericParamId) -> bool {
    let taken = called.function.parameter_types().into_iter().any(|ty| {
        !matches!(&*ty, Type::Parameter(parameter) if parameter == content) && names(&ty, content)
    });
    let bounded = called
        .generics()
        .flat_map(|generics| &generics.projections)
        .any(|equality| names(&equality.value, content) || names(&equality.projection, content))
        || called
            .bounds()
            .flat_map(TraitRef::types)
            .any(|argument| names(argument, content));
    taken || bounded || names(&called.function.output, content)
}

/// Whether `ty` names `parameter` outside the types of the platform's, which hold what a builder
/// makes of it.
fn names(ty: &Type, parameter: &GenericParamId) -> bool {
    let found = Cell::new(false);
    ty.replaced(&|part| match part {
        Type::Parameter(named) => {
            found.set(found.get() || named == parameter);
            None
        }
        Type::Host(_) => Some(Type::Unit),
        Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Projection { .. }
        | Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_) => None,
    });
    found.get()
}
