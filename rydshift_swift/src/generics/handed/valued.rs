//! The callables a method of one of the standard library's traits is handed, which that calls with
//! values where the method's own take references that keep where they lie: the method takes each as
//! the trait's does, and calls it as its own.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId};
use rydshift_ir::item::Function;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::{Type, Tys};

use super::super::callables::{Erased, ErasedAs, ErasedOf, erased};
use super::super::type_params;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

/// A callable a method of a standard trait takes, by the type parameter of the impl's own method, and
/// which of what it takes the trait declares a reference: the library calls it with the value of
/// each, and with anything else, an item among them, as it holds that.
pub(crate) struct ValuedCallable {
    pub(crate) param: GenericParamId,
    pub(crate) referred: Vec<bool>,
}

/// Which of what `callable` takes is declared a reference.
pub(crate) fn referred_params(callable: &Erased) -> Vec<bool> {
    callable
        .params
        .iter()
        .map(|param| matches!(param, Type::Reference { .. }))
        .collect()
}

/// Each callable the standard trait whose provided method `function` is an impl's own of declares
/// that method to take.
pub(crate) fn valued_callables(function: &Function) -> Vec<ValuedCallable> {
    let Some(declared) = &function.declared else {
        return Vec::new();
    };
    let own: Vec<&GenericParam> = type_params(&function.generics).collect();
    let ids: Vec<&GenericParamId> = type_params(declared).map(|param| &param.id).collect();
    erased(declared, ErasedOf::Function)
        .iter()
        .filter_map(|callable| {
            let position = ids.iter().position(|id| **id == callable.param)?;
            Some(ValuedCallable {
                param: own.get(position)?.id.clone(),
                referred: referred_params(callable),
            })
        })
        .collect()
}

impl SwiftCodegen<'_> {
    /// The callable the parameter of type `ty` of a method of `trait_id`'s impl is, where the
    /// standard library calls it with values: as the method calls it, and as the trait declares it.
    pub(crate) fn called_with_values(
        &self,
        trait_id: TraitId,
        function: &Function,
        ty: &Type,
    ) -> Option<[Erased; 2]> {
        let (TraitId::Std(_), Type::Parameter(param)) = (trait_id, ty) else {
            return None;
        };
        let own = self
            .erased
            .borrow()
            .iter()
            .find(|erased| erased.param == *param)
            .cloned()?;
        let valued = valued_callables(function);
        let declared = self.called_with_values_of(&own, &valued)?;
        Some([own, declared])
    }

    /// `own` as code that calls it with values holds it, where `valued` says which of what it takes
    /// its trait declares a reference. `None` where none of those keeps where it lies.
    pub(crate) fn called_with_values_of(
        &self,
        own: &Erased,
        valued: &[ValuedCallable],
    ) -> Option<Erased> {
        let valued = valued.iter().find(|valued| valued.param == own.param)?;
        let read = |param: &Type, referred: bool| referred && self.held_reference(param);
        let params = || own.params.iter().zip(&valued.referred);
        if !params().any(|(param, referred)| read(param, *referred)) {
            return None;
        }
        let values = params().map(|(param, referred)| match param {
            Type::Reference { pointee, .. } if read(param, *referred) => pointee.as_ref().clone(),
            _ => param.clone(),
        });
        Some(Erased {
            params: Tys::new(values.collect()),
            ..own.clone()
        })
    }
}

impl Lowering<'_, '_> {
    /// The callable `name`, the parameter `local` is as its trait declares it, `declared`, made the
    /// one the method calls, `own`: each value it is called with there is read from its `MutRef`.
    pub(crate) fn called_as_own(
        &mut self,
        (local, name): (LocalId, &str),
        [own, declared]: &[Erased; 2],
        span: SpanId,
    ) -> Option<Statement> {
        let called = self.fresh("called");
        let mut taken = Vec::new();
        let mut handed = Vec::new();
        for param in &own.params {
            let argument = self.fresh("argument");
            let value = SwiftExpression::Name(argument.clone());
            handed.push(match param {
                Type::Reference { pointee, .. } if self.module.held_reference(param) => value
                    .member(if matches!(**pointee, Type::Slice(_)) {
                        "shared"
                    } else {
                        "value"
                    }),
                _ => value,
            });
            taken.push((argument, self.ty(param, span)?));
        }
        if own.located {
            for location in ["caller", "trait_caller"] {
                let location = self.fresh(location);
                handed.push(SwiftExpression::Name(location.clone()));
                taken.push((location, Runtime::Location.ty(Vec::new())));
            }
        }
        let output = self.ty(&own.output, span)?;
        let signature = SwiftType::Function {
            params: taken.iter().map(|(_, ty)| ty.clone()).collect(),
            throws: Some(Box::new(panic_type())),
            output: Box::new(output.clone()),
        };
        let calling = |function: SwiftExpression| SwiftExpression::Closure {
            params: taken.clone(),
            throws: Some(panics()),
            output: output.clone(),
            body: vec![Statement::Return(Some(
                function.call(handed.clone()).tried(),
            ))],
        };
        let value = match own.held {
            ErasedAs::Function => calling(SwiftExpression::name(name)),
            ErasedAs::Owning => {
                let owning = self.module.erased_type(declared, Some(span))?;
                SwiftExpression::name(name)
                    .member("adapted")
                    .call(vec![SwiftExpression::Closure {
                        params: vec![(called.clone(), owning)],
                        throws: None,
                        output: signature,
                        body: vec![Statement::Return(Some(calling(
                            SwiftExpression::name(&called).member("call"),
                        )))],
                    }])
            }
        };
        Some(Statement::Let {
            name: self.read_as(local, name),
            ty: None,
            value: Some(value),
        })
    }
}
