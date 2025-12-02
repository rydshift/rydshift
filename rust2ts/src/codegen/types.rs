use crate::semantic::{self, ResolvedType, GenericParam};
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{TsArrayType, TsTupleElement, TsTupleType};
use swc_ecma_ast::{
    TsKeywordType, TsKeywordTypeKind, TsType, TsTypeRef, TsUnionOrIntersectionType, TsUnionType,
};

pub struct TypeCompiler;

impl TypeCompiler {
    pub fn new() -> Self {
        Self
    }

    pub fn compile(&self, resolved_type: &ResolvedType) -> TsType {
        match resolved_type {
            ResolvedType::Primitive(primitive) => self.compile_primitive(primitive),
            ResolvedType::Named(named_type) => self.compile_named_type(named_type),
            ResolvedType::Generic(generic_type) => self.compile_generic_type(generic_type),
            ResolvedType::Tuple(elements) => self.compile_tuple(elements),
            ResolvedType::Unit => self.compile_unit(),
            ResolvedType::Reference(r) => self.compile(&r.element_type),
            ResolvedType::Array { element_type, .. } => {
                 TsType::TsArrayType(TsArrayType {
                    span: DUMMY_SP,
                    elem_type: Box::new(self.compile(element_type)),
                })
            }
            _ => self.compile_any(),
        }
    }

    fn compile_any(&self) -> TsType {
        TsType::TsKeywordType(TsKeywordType {
            span: DUMMY_SP,
            kind: TsKeywordTypeKind::TsAnyKeyword,
        })
    }

    fn compile_primitive(&self, primitive: &semantic::PrimitiveType) -> TsType {
        let kind = match primitive {
            semantic::PrimitiveType::String => TsKeywordTypeKind::TsStringKeyword,
            semantic::PrimitiveType::Bool => TsKeywordTypeKind::TsBooleanKeyword,
            semantic::PrimitiveType::Number => TsKeywordTypeKind::TsNumberKeyword,
            semantic::PrimitiveType::Char => TsKeywordTypeKind::TsStringKeyword,
            semantic::PrimitiveType::BigInt => TsKeywordTypeKind::TsBigIntKeyword,
        };
        TsType::TsKeywordType(TsKeywordType {
            span: DUMMY_SP,
            kind,
        })
    }

    fn compile_named_type(&self, named_type: &semantic::NamedType) -> TsType {
        let type_name = swc_ecma_ast::Ident::new(named_type.name.clone().into(), DUMMY_SP, SyntaxContext::empty());
        TsType::TsTypeRef(TsTypeRef {
            span: DUMMY_SP,
            type_name: swc_ecma_ast::TsEntityName::Ident(type_name),
            type_params: None,
        })
    }

    fn extract_type<'a, 'b>(&self, param: &'a GenericParam<'b>) -> Option<&'a ResolvedType<'b>> {
        match param {
            GenericParam::Type(t) => Some(t),
            _ => None, 
        }
    }

    fn compile_generic_type(&self, generic_type: &semantic::GenericType) -> TsType {
        match generic_type.base.name.as_str() {
            "Option" => {
                if let Some(inner) = generic_type.params.first().and_then(|p| self.extract_type(p)) {
                    let inner_type = self.compile(inner);
                    let null_type = TsType::TsKeywordType(TsKeywordType {
                        span: DUMMY_SP,
                        kind: TsKeywordTypeKind::TsNullKeyword,
                    });
                    return TsType::TsUnionOrIntersectionType(TsUnionOrIntersectionType::TsUnionType(
                        TsUnionType {
                            span: DUMMY_SP,
                            types: vec![Box::new(inner_type), Box::new(null_type)],
                        },
                    ));
                }
                self.compile_any()
            }
            "Vec" => {
                if let Some(inner) = generic_type.params.first().and_then(|p| self.extract_type(p)) {
                    let inner_type = self.compile(inner);
                    return TsType::TsArrayType(TsArrayType {
                        span: DUMMY_SP,
                        elem_type: Box::new(inner_type),
                    });
                }
                self.compile_any()
            }
            _ => {
                let base_type_name =
                    swc_ecma_ast::Ident::new(generic_type.base.name.clone().into(), DUMMY_SP, SyntaxContext::empty());
                
                let params: Vec<Box<TsType>> = generic_type.params.iter()
                    .filter_map(|p| self.extract_type(p).map(|t| Box::new(self.compile(t))))
                    .collect();

                let type_params = if params.is_empty() {
                    None
                } else {
                    Some(Box::new(swc_ecma_ast::TsTypeParamInstantiation {
                        span: DUMMY_SP,
                        params,
                    }))
                };

                TsType::TsTypeRef(TsTypeRef {
                    span: DUMMY_SP,
                    type_name: swc_ecma_ast::TsEntityName::Ident(base_type_name),
                    type_params,
                })
            }
        }
    }

    fn compile_tuple(&self, elements: &[ResolvedType]) -> TsType {
        let elem_types = elements
            .iter()
            .map(|el| TsTupleElement {
                span: DUMMY_SP,
                label: None,
                ty: Box::new(self.compile(el)),
            })
            .collect();

        TsType::TsTupleType(TsTupleType {
            span: DUMMY_SP,
            elem_types,
        })
    }

    fn compile_unit(&self) -> TsType {
        TsType::TsKeywordType(TsKeywordType {
            span: DUMMY_SP,
            kind: TsKeywordTypeKind::TsVoidKeyword,
        })
    }
}