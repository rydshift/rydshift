//! Drop glue that a trait's defaults reach through each implementation's witness.

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::item::Trait;

use super::{HeldGlue, VALUE};
use crate::SwiftCodegen;
use crate::generics::callables::{ErasedOf, erased};
use crate::host::witnesses_method;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Declaration, Expression, Function, Generic, Param, Statement, Type as SwiftType,
};
use crate::witnesses::associated::associated_drop;

/// Whether a default of `trait_item` its witnesses have may drop a value of its `Self`.
pub(crate) fn drops_self(trait_item: &Trait) -> bool {
    trait_item
        .methods
        .iter()
        .any(|method| method.default.is_some() && witnesses_method(trait_item, method))
}

/// Whether a default of `trait_item` may drop a value of one of the trait's type parameters.
pub(crate) fn drops_trait_parameter(trait_item: &Trait, param: &GenericParamId) -> bool {
    trait_item
        .generics
        .params
        .iter()
        .find(|known| known.id == *param)
        .is_some_and(|known| known.may_need_drop)
        && !erased(&trait_item.generics, ErasedOf::Parent)
            .iter()
            .any(|known| known.param == *param)
        && (trait_item
            .methods
            .iter()
            .any(|method| method.default.is_some())
            || trait_item
                .associated_constants
                .iter()
                .any(|constant| constant.default.is_some()))
}

fn default_glue_name(protocol: &str) -> String {
    format!("{protocol}_Glue")
}

/// The enum beside `protocol` that drops values of its associated type or parameter `member`.
pub(crate) fn member_glue_name(protocol: &str, member: &str) -> String {
    format!("{protocol}_{member}_Glue")
}

impl SwiftCodegen<'_> {
    /// What a default drops values of its `Self` and type parameters with.
    pub(crate) fn default_glues(&self, trait_item: &Trait) -> Vec<(GenericParamId, HeldGlue)> {
        trait_item
            .generics
            .params
            .iter()
            .filter(|param| {
                param.may_need_drop
                    && (param.id.is_self || drops_trait_parameter(trait_item, &param.id))
            })
            .map(|param| {
                let glue = match self.default_glue(trait_item, &param.id) {
                    Some(glue) => HeldGlue::Kind(glue),
                    None => HeldGlue::Unhanded,
                };
                (param.id.clone(), glue)
            })
            .collect()
    }

    fn default_glue(&self, trait_item: &Trait, param: &GenericParamId) -> Option<SwiftType> {
        if param.is_self && !drops_self(trait_item)
            || !param.is_self && !drops_trait_parameter(trait_item, param)
        {
            return None;
        }
        let mut path = self
            .context
            .index
            .path(self.context.krate, trait_item.symbol)?;
        let last = path.pop()?;
        let name = if param.is_self {
            default_glue_name(&last)
        } else {
            member_glue_name(&last, &self.parameter_name(param))
        };
        path.push(name);
        Some(SwiftType::Named {
            path,
            arguments: vec![SwiftType::Conforming],
        })
    }

    /// The enum beside `protocol` that drops its `Self` through a witness.
    pub(crate) fn default_glue_declaration(protocol: &str) -> Declaration {
        Self::default_member_glue_declaration(protocol, VALUE, default_glue_name(protocol))
    }

    /// The enum beside `protocol` that drops its associated type or parameter `member` through
    /// a witness.
    pub(crate) fn member_glue_declaration(protocol: &str, member: &str) -> Declaration {
        Self::default_member_glue_declaration(protocol, member, member_glue_name(protocol, member))
    }

    fn default_member_glue_declaration(protocol: &str, member: &str, name: String) -> Declaration {
        let witness = SwiftType::named("Witness", &[]);
        let value = witness.clone().member(member, Vec::new());
        Declaration::Witness {
            name,
            generics: vec![Generic {
                name: "Witness".to_owned(),
                conforms: Some(SwiftType::named(protocol, &[])),
            }],
            conforms: vec![Runtime::DropGlue.ty(Vec::new())],
            requirements: Vec::new(),
            members: vec![
                Declaration::TypeAlias {
                    name: VALUE.to_owned(),
                    ty: value.clone(),
                },
                Declaration::Function(Function {
                    name: "drop".to_owned(),
                    is_static: true,
                    generics: Vec::new(),
                    params: vec![Param {
                        escaping: true,
                        label: None,
                        name: "value".to_owned(),
                        ty: value,
                        inout: false,
                    }],
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    requirements: Vec::new(),
                    body: Some(vec![Statement::Expression(
                        Expression::TypeName(witness)
                            .member(&associated_drop(member))
                            .call(vec![Expression::name("value")])
                            .tried(),
                    )]),
                }),
            ],
        }
    }
}
