//! TypeScript interface declarations, and the types only an interface's members may name.

use oxc_ast::ast::{
    BindingIdentifier, Declaration, NumberBase, Statement, TSInterfaceBody, TSInterfaceHeritage,
    TSLiteral, TSSignature, TSType, TSTypeName,
};
use oxc_span::SPAN;

use super::{Js, TypeParam};

impl<'a> Js<'a> {
    /// `this`, the type of the object a member of an interface is of.
    pub fn ty_this(&self) -> TSType<'a> {
        TSType::new_ts_this_type(SPAN, self)
    }

    /// The literal type of `value`, an index.
    pub fn ty_index_literal(&self, value: usize) -> TSType<'a> {
        TSType::new_ts_literal_type(
            SPAN,
            TSLiteral::new_numeric_literal(
                SPAN,
                f64::from(u32::try_from(value).unwrap_or(u32::MAX)),
                None,
                NumberBase::Decimal,
                self,
            ),
            self,
        )
    }

    /// `interface name<type_params> extends heritage { members }`, exported where `exported`.
    pub fn interface_decl(
        &self,
        name: &str,
        exported: bool,
        type_params: Vec<TypeParam<'a>>,
        heritage: Option<&str>,
        members: Vec<TSSignature<'a>>,
    ) -> Statement<'a> {
        let declaration = Declaration::new_ts_interface_declaration(
            SPAN,
            BindingIdentifier::new(SPAN, self.ident_str(name), self),
            self.constrained_type_parameters(type_params),
            self.vec(heritage.map(|heritage| {
                TSInterfaceHeritage::new(
                    SPAN,
                    TSTypeName::new_identifier_reference(SPAN, self.ident_str(heritage), self),
                    None,
                    self,
                )
            })),
            TSInterfaceBody::boxed(SPAN, self.vec(members), self),
            false,
            self,
        );
        if exported {
            Statement::new_export_declaration(SPAN, declaration, self)
        } else {
            Statement::from(declaration)
        }
    }
}
