//! TypeScript type constructors.

use oxc_ast::ast::{
    Expression, IdentifierName, PropertyKey, TSLiteral, TSMethodSignatureKind, TSPropertySignature,
    TSSignature, TSTupleElement, TSType, TSTypeAnnotation, TSTypeName,
    TSTypeParameterInstantiation,
};
use oxc_span::SPAN;

use super::{Js, Param, TypeParam};

impl<'a> Js<'a> {
    pub fn ty_number(&self) -> TSType<'a> {
        TSType::new_ts_number_keyword(SPAN, self)
    }

    pub fn ty_bigint(&self) -> TSType<'a> {
        TSType::new_ts_big_int_keyword(SPAN, self)
    }

    pub fn ty_string(&self) -> TSType<'a> {
        TSType::new_ts_string_keyword(SPAN, self)
    }

    pub fn ty_boolean(&self) -> TSType<'a> {
        TSType::new_ts_boolean_keyword(SPAN, self)
    }

    pub fn ty_undefined(&self) -> TSType<'a> {
        TSType::new_ts_undefined_keyword(SPAN, self)
    }

    pub fn ty_void(&self) -> TSType<'a> {
        TSType::new_ts_void_keyword(SPAN, self)
    }

    pub fn ty_never(&self) -> TSType<'a> {
        TSType::new_ts_never_keyword(SPAN, self)
    }

    pub fn ty_object_keyword(&self) -> TSType<'a> {
        TSType::new_ts_object_keyword(SPAN, self)
    }

    pub fn ty_null(&self) -> TSType<'a> {
        TSType::new_ts_null_keyword(SPAN, self)
    }

    pub fn ty_unknown(&self) -> TSType<'a> {
        TSType::new_ts_unknown_keyword(SPAN, self)
    }

    /// `Name<args>`; a dotted name becomes a qualified type name.
    pub fn ty_ref(&self, name: &str, arguments: Vec<TSType<'a>>) -> TSType<'a> {
        let mut segments = name.split('.');
        let first = segments.next().unwrap_or(name);
        let mut type_name = TSTypeName::new_identifier_reference(SPAN, self.ident_str(first), self);
        for segment in segments {
            type_name = TSTypeName::new_qualified_name(
                SPAN,
                type_name,
                IdentifierName::new(SPAN, self.ident_str(segment), self),
                self,
            );
        }
        let arguments = if arguments.is_empty() {
            None
        } else {
            Some(TSTypeParameterInstantiation::boxed(
                SPAN,
                self.vec(arguments),
                self,
            ))
        };
        TSType::new_ts_type_reference(SPAN, type_name, arguments, self)
    }

    pub fn ty_union(&self, members: Vec<TSType<'a>>) -> TSType<'a> {
        TSType::new_ts_union_type(SPAN, self.vec(members), self)
    }

    pub fn ty_intersection(&self, members: Vec<TSType<'a>>) -> TSType<'a> {
        TSType::new_ts_intersection_type(SPAN, self.vec(members), self)
    }

    pub fn ty_array(&self, element: TSType<'a>) -> TSType<'a> {
        TSType::new_ts_array_type(SPAN, element, self)
    }

    pub fn ty_tuple(&self, elements: Vec<TSType<'a>>) -> TSType<'a> {
        TSType::new_ts_tuple_type(
            SPAN,
            self.vec(elements.into_iter().map(TSTupleElement::from)),
            self,
        )
    }

    /// `object[index]`.
    pub fn ty_indexed(&self, object: TSType<'a>, index: TSType<'a>) -> TSType<'a> {
        TSType::new_ts_indexed_access_type(SPAN, object, index, self)
    }

    pub fn ty_string_literal(&self, value: &str) -> TSType<'a> {
        TSType::new_ts_literal_type(
            SPAN,
            TSLiteral::new_string_literal(SPAN, self.str(value), None, self),
            self,
        )
    }

    /// `{ readonly? key: ty; ... }`
    pub fn ty_object(&self, members: Vec<(String, TSType<'a>, bool)>) -> TSType<'a> {
        self.ty_literal(
            members
                .into_iter()
                .map(|(key, ty, readonly)| self.property_signature(&key, ty, readonly))
                .collect(),
        )
    }

    pub fn ty_literal(&self, members: Vec<TSSignature<'a>>) -> TSType<'a> {
        TSType::new_ts_type_literal(SPAN, self.vec(members), self)
    }

    /// `readonly key?: ty | undefined`: a member that may be left out or written as `undefined`.
    pub fn optional_property_signature(&self, key: &str, ty: TSType<'a>) -> TSSignature<'a> {
        TSSignature::TSPropertySignature(TSPropertySignature::boxed(
            SPAN,
            false,
            true,
            true,
            self.property_key(key),
            Some(TSTypeAnnotation::boxed(
                SPAN,
                self.ty_union(vec![ty, self.ty_undefined()]),
                self,
            )),
            self,
        ))
    }

    /// `readonly [key]?: ty`, under a computed key such as a symbol.
    pub fn optional_computed_property_signature(
        &self,
        key: Expression<'a>,
        ty: TSType<'a>,
    ) -> TSSignature<'a> {
        TSSignature::TSPropertySignature(TSPropertySignature::boxed(
            SPAN,
            true,
            true,
            true,
            PropertyKey::from(key),
            Some(TSTypeAnnotation::boxed(SPAN, ty, self)),
            self,
        ))
    }

    pub fn property_signature(&self, key: &str, ty: TSType<'a>, readonly: bool) -> TSSignature<'a> {
        TSSignature::TSPropertySignature(TSPropertySignature::boxed(
            SPAN,
            false,
            false,
            readonly,
            self.property_key(key),
            Some(TSTypeAnnotation::boxed(SPAN, ty, self)),
            self,
        ))
    }

    /// `name<T>(params): return_type`. Method signatures check their parameters bivariantly,
    /// which lets an impl taking `self: S` satisfy a record whose `self` is `S | Ref<S>`.
    pub fn method_signature(
        &self,
        name: &str,
        type_params: Vec<TypeParam<'a>>,
        params: Vec<Param<'a>>,
        return_type: TSType<'a>,
    ) -> TSSignature<'a> {
        self.method_signature_of(name, false, type_params, params, return_type)
    }

    /// `name?<T>(params): return_type`: a method a record may leave out.
    pub fn optional_method_signature(
        &self,
        name: &str,
        type_params: Vec<TypeParam<'a>>,
        params: Vec<Param<'a>>,
        return_type: TSType<'a>,
    ) -> TSSignature<'a> {
        self.method_signature_of(name, true, type_params, params, return_type)
    }

    fn method_signature_of(
        &self,
        name: &str,
        optional: bool,
        type_params: Vec<TypeParam<'a>>,
        params: Vec<Param<'a>>,
        return_type: TSType<'a>,
    ) -> TSSignature<'a> {
        // A quoted key also keeps `new(...)` a method rather than a construct signature.
        let key = PropertyKey::new_string_literal(SPAN, self.str(name), None, self);
        TSSignature::new_ts_method_signature(
            SPAN,
            key,
            false,
            optional,
            TSMethodSignatureKind::Method,
            self.constrained_type_parameters(type_params),
            None,
            self.formal_parameters(params),
            Some(TSTypeAnnotation::boxed(SPAN, return_type, self)),
            self,
        )
    }

    /// `readonly [key]: ty`, its key an expression of a unique symbol.
    pub fn computed_property_signature(
        &self,
        key: Expression<'a>,
        ty: TSType<'a>,
    ) -> TSSignature<'a> {
        TSSignature::TSPropertySignature(TSPropertySignature::boxed(
            SPAN,
            true,
            false,
            true,
            PropertyKey::from(key),
            Some(TSTypeAnnotation::boxed(SPAN, ty, self)),
            self,
        ))
    }

    /// `[key]?(params): return_type`, its key an expression of a unique symbol.
    pub fn optional_computed_method_signature(
        &self,
        key: Expression<'a>,
        params: Vec<Param<'a>>,
        return_type: TSType<'a>,
    ) -> TSSignature<'a> {
        TSSignature::new_ts_method_signature(
            SPAN,
            PropertyKey::from(key),
            true,
            true,
            TSMethodSignatureKind::Method,
            None,
            None,
            self.formal_parameters(params),
            Some(TSTypeAnnotation::boxed(SPAN, return_type, self)),
            self,
        )
    }

    pub fn ty_function(&self, params: Vec<Param<'a>>, return_type: TSType<'a>) -> TSType<'a> {
        self.ty_generic_function(Vec::new(), params, return_type)
    }

    /// `<T, U>(params) => return_type`, without type parameters where `type_params` is empty.
    pub fn ty_generic_function(
        &self,
        type_params: Vec<TypeParam<'a>>,
        params: Vec<Param<'a>>,
        return_type: TSType<'a>,
    ) -> TSType<'a> {
        TSType::new_ts_function_type(
            SPAN,
            self.constrained_type_parameters(type_params),
            None,
            self.formal_parameters(params),
            TSTypeAnnotation::boxed(SPAN, return_type, self),
            self,
        )
    }
}
