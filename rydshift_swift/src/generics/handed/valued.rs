//! The callables a method of one of the standard library's traits is handed, which that calls with
//! values where the method's own take references that keep where they lie: the method takes each as
//! the trait's does, and calls it as its own.

use rydshift_ir::call::TraitId;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::{Type, Tys};

use super::super::callables::{Erased, ErasedAs};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// The callable the parameter of type `ty` of a method of `trait_id`'s impl is, where the
    /// standard library calls it with values: as the method calls it, and as the trait declares it.
    pub(crate) fn called_with_values(&self, trait_id: TraitId, ty: &Type) -> Option<[Erased; 2]> {
        let (TraitId::Std(_), Type::Parameter(param)) = (trait_id, ty) else {
            return None;
        };
        let own = self
            .erased
            .borrow()
            .iter()
            .find(|erased| erased.param == *param)
            .cloned()?;
        let declared = self.called_with_values_of(&own)?;
        Some([own, declared])
    }

    /// `own` as code that calls it with values holds it. `None` where it takes no reference that
    /// keeps where it lies.
    pub(crate) fn called_with_values_of(&self, own: &Erased) -> Option<Erased> {
        if !own.params.iter().any(|param| self.held_reference(param)) {
            return None;
        }
        let values = own.params.iter().map(|param| match param {
            Type::Reference { pointee, .. } if self.held_reference(param) => {
                pointee.as_ref().clone()
            }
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
