//! The type parameters of a glue function: each as the types the glue drops constrain it. A
//! parameter a type of the crate's takes as a callable is the callable's signature, as that
//! type's `Drop` impl and each glue it calls take it.

use std::cell::RefCell;

use rydshift_ir::generics::{GenericParamId, GenericParamKind};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

use crate::TsCodegen;
use crate::js::TypeParam;

impl<'a> TsCodegen<'_, 'a> {
    /// The type parameters of the glue of `ty`: `mentioned`, each constrained as a type of the
    /// crate's that `ty` holds it in takes it, then `associated`, unconstrained.
    pub(super) fn glue_type_params(
        &self,
        ty: &Type,
        mentioned: &[GenericParamId],
        associated: Vec<String>,
    ) -> Vec<TypeParam<'a>> {
        let held: RefCell<Vec<(SymbolId, Vec<Type>)>> = RefCell::new(Vec::new());
        // The walk every substitution goes through, which reads each part here.
        ty.replaced(&|part| {
            if let Type::Adt(symbol, arguments, _) = part {
                held.borrow_mut().push((*symbol, arguments.to_vec()));
            }
            None
        });
        let held = held.into_inner();
        mentioned
            .iter()
            .map(|parameter| TypeParam {
                default: None,
                name: self.generic_parameter(parameter),
                constraint: held
                    .iter()
                    .find_map(|(symbol, arguments)| {
                        self.callable_argument(*symbol, arguments, parameter)
                    })
                    .map(|callable| self.compile_type(&callable)),
            })
            .chain(associated.into_iter().map(|name| TypeParam {
                default: None,
                name,
                constraint: None,
            }))
            .collect()
    }

    /// The signature the type of the crate's `symbol`, at `arguments`, takes `parameter` as,
    /// where one of `arguments` is `parameter` and the type bounds it by a trait a closure
    /// meets.
    fn callable_argument(
        &self,
        symbol: SymbolId,
        arguments: &[Type],
        parameter: &GenericParamId,
    ) -> Option<Type> {
        let adt = self.index.adt(symbol)?;
        let declared: Vec<&GenericParamId> = adt
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| &param.id)
            .collect();
        let position = arguments
            .iter()
            .position(|argument| *argument == Type::Parameter(parameter.clone()))?;
        let own = declared.get(position)?;
        let callable =
            self.callable_parameter_type(&Type::Parameter((*own).clone()), None, &adt.generics)?;
        Some(callable.with_parameters(&|id| {
            declared
                .iter()
                .position(|declared| *declared == id)
                .and_then(|index| arguments.get(index).cloned())
        }))
    }
}
