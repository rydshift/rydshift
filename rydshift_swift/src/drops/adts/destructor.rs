//! Calling an ADT's destructor from its generated drop glue.

use rydshift_ir::adt::Adt;
use rydshift_ir::generics::{GenericParamId, GenericParamKind};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::KEPT_DESTRUCTOR;
use crate::SwiftCodegen;
use crate::body::references::mut_ref;
use crate::generics::callables::erased_by;
use crate::generics::type_params;
use crate::items::inout::member_place;
use crate::swift::{Expression, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// The call of `destructor` on `place`, through the impl's witness or the destructor closure
    /// kept by a value whose `Drop` impl has runtime bounds.
    pub(super) fn destructor_call(
        &self,
        adt: &Adt,
        destructor: SymbolId,
        place: Expression,
        span: SpanId,
    ) -> Option<Statement> {
        let (Some(implementation), Some(path)) = (
            self.destructor_impl(destructor),
            self.context.index.path(self.context.krate, destructor),
        ) else {
            self.error(span, "rydshift: a destructor the crate does not have");
            return None;
        };
        let Some((method, witness)) = path.split_last() else {
            self.error(span, "rydshift: a destructor the crate does not have");
            return None;
        };
        let of_type = |param: &GenericParamId| -> Option<Type> {
            Some(Type::Parameter(self.destructor_param(
                adt,
                implementation,
                param,
                span,
            )?))
        };
        if self.kept_destructor_impl(adt).is_some() {
            let place_ref = mut_ref(place.clone(), SwiftType::Conforming, "written".to_owned());
            return Some(Statement::Expression(
                place.member(KEPT_DESTRUCTOR).call(vec![place_ref]).tried(),
            ));
        }
        let takes_place = self
            .context
            .index
            .function(destructor)
            .is_some_and(|(_, function)| member_place(self.context, function, 0).is_some());
        let mut handed = vec![if takes_place {
            Expression::InOut(Box::new(place))
        } else {
            mut_ref(place, SwiftType::Conforming, "written".to_owned())
        }];
        for param in self.type_dropped_params(&implementation.generics) {
            handed.push(Expression::Metatype(
                self.drop_glue_type(&of_type(&param.id)?, span)?,
            ));
        }
        let mut arguments = Vec::new();
        for param in type_params(&implementation.generics)
            .filter(|param| !param.id.is_self)
            .filter(|param| !erased_by(param, implementation.generics.bounds.iter()))
        {
            arguments.push(self.swift_type(&of_type(&param.id)?, Some(span))?);
        }
        for param in implementation
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
        {
            let own = self.destructor_const_param(adt, implementation, &param.id, span)?;
            arguments.push(crate::items::consts::const_kind(&own));
        }
        Some(Statement::Expression(
            Expression::TypeName(SwiftType::Named {
                path: witness.to_vec(),
                arguments,
            })
            .member(method)
            .call(handed)
            .tried(),
        ))
    }
}
