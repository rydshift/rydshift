//! A generic function as one instance of it holds its values: what an island function reached
//! through an export for each instance hands that export and takes of it
//! (`island/binding/instances.rs`).

use rydshift_ir::generics::Generics;
use rydshift_ir::island::home::{Instance, Island};
use rydshift_ir::item::Function;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::callables::{ErasedOf, erased, owning_params};
use super::{Instantiation, Toward};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression, Statement, Type as SwiftType};

/// `Memory.recast(value, to: ty.self)`: `value` as a type the instance picked makes its own.
fn recast(value: Expression, ty: SwiftType) -> Expression {
    Runtime::Memory.value().member("recast").call_with(vec![
        Argument::unlabelled(value),
        Argument {
            label: Some("to".to_owned()),
            value: Expression::Metatype(ty),
        },
    ])
}

impl SwiftCodegen<'_> {
    /// What a call of `function`, an item of `parent`, instantiates it at: `arguments`, with the
    /// parameters it takes as functions and as `Owning`s.
    pub(crate) fn call_instantiation(
        &self,
        function: &Function,
        parent: Option<&Generics>,
        arguments: &[Type],
    ) -> Instantiation {
        let generics = || {
            parent
                .into_iter()
                .chain(std::iter::once(&function.generics))
        };
        let params = generics()
            .flat_map(|generics| &generics.params)
            .cloned()
            .collect();
        let mut instantiation = Instantiation::plain(params, arguments.to_vec(), Vec::new());
        instantiation.owning = generics().flat_map(owning_params).collect();
        instantiation.erased = parent
            .into_iter()
            .flat_map(|generics| erased(generics, ErasedOf::Parent))
            .chain(erased(&function.generics, ErasedOf::Function))
            .collect();
        self.know_called(&mut instantiation);
        instantiation
    }

    /// What `function`, an item of `parent`, reached as `island` says, is instantiated at by
    /// `instance`.
    pub(crate) fn instance_of(
        &self,
        function: &Function,
        parent: Option<&Generics>,
        island: &Island,
        instance: &Instance,
    ) -> Instantiation {
        let generics = || {
            parent
                .into_iter()
                .chain(std::iter::once(&function.generics))
        };
        let params = generics()
            .flat_map(|generics| &generics.params)
            .cloned()
            .collect();
        let mut instantiation =
            Instantiation::plain(params, instance.arguments.clone(), Vec::new());
        instantiation.owning = generics().flat_map(owning_params).collect();
        instantiation.erased = parent
            .into_iter()
            .flat_map(|generics| erased(generics, ErasedOf::Parent))
            .chain(erased(&function.generics, ErasedOf::Function))
            .collect();
        for (param, known) in island.params.iter().zip(&instance.params) {
            instantiation.know(&param.ty, known);
        }
        instantiation.know(&function.output, &instance.output);
        self.know_called(&mut instantiation);
        instantiation
    }
}

impl Lowering<'_, '_> {
    /// `value`, of `declared`, a type of the generic function being written, as the instance
    /// `instantiation` is of holds it.
    pub(crate) fn as_instance(
        &mut self,
        value: Expression,
        declared: &Type,
        instantiation: &Instantiation,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Expression> {
        let (held, _) = self.sides(declared, instantiation, Toward::Caller, span)?;
        self.crossed(
            recast(value, held),
            declared,
            instantiation,
            Toward::Caller,
            span,
            out,
        )
    }

    /// `value`, of `declared` as the instance `instantiation` is of holds it, as the generic
    /// function being written does.
    pub(crate) fn of_instance(
        &mut self,
        value: Expression,
        declared: &Type,
        instantiation: &Instantiation,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Expression> {
        let generic = self.ty(declared, span)?;
        let crossed = self.crossed(value, declared, instantiation, Toward::Callee, span, out)?;
        Some(recast(crossed, generic))
    }
}
