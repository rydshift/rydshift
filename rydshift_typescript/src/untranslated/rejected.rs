//! The rejections of what TypeScript does not translate: each call where it is, and each type
//! where an item declares it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::item::{Code, Constant, Function, Item};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::{Untranslated, untranslated_in};
use crate::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// A call of a family TypeScript does not translate, rejected where it is.
    pub(crate) fn reject_untranslated(
        &self,
        family: Untranslated,
        span: SpanId,
    ) -> JsExpression<'a> {
        self.rejected(span, family.message())
    }

    /// Rejects each type `item` declares that holds a family TypeScript does not translate,
    /// where it is declared, and a `thread_local!` whose value has a destructor.
    pub(crate) fn reject_untranslated_declarations(&self, item: &Item) {
        match item {
            Item::Adt(adt) => self.reject_declared(
                adt.fields()
                    .into_iter()
                    .flat_map(|fields| &fields.variants)
                    .flat_map(|variant| &variant.fields)
                    .map(|field| &field.ty),
                adt.symbol,
            ),
            Item::TypeAlias(alias) => self.reject_declared([&alias.ty], alias.symbol),
            Item::Constant(constant) => self.reject_constant(constant),
            Item::Function(function) => self.reject_signature(function),
            Item::Trait(trait_item) => {
                for method in &trait_item.methods {
                    self.reject_declared(
                        method.params.iter().chain([&method.output]),
                        method.symbol,
                    );
                }
                for constant in &trait_item.associated_constants {
                    self.reject_declared([&constant.ty], constant.symbol);
                }
                self.reject_declared(
                    trait_item
                        .associated_types
                        .iter()
                        .filter_map(|associated| associated.default.as_ref()),
                    trait_item.symbol,
                );
            }
            Item::Impl(implementation) => {
                self.reject_declared(
                    std::iter::once(&implementation.self_ty)
                        .chain(
                            implementation
                                .trait_ref
                                .iter()
                                .flat_map(|trait_ref| trait_ref.types()),
                        )
                        .chain(
                            implementation
                                .associated_types
                                .iter()
                                .map(|associated| &associated.ty),
                        ),
                    implementation.symbol,
                );
                for function in &implementation.functions {
                    self.reject_signature(function);
                }
                for constant in &implementation.associated_constants {
                    self.reject_constant(constant);
                }
            }
        }
    }

    fn reject_constant(&self, constant: &Constant) {
        self.reject_declared([&constant.ty], constant.symbol);
    }

    /// A function's parameters, each where it is declared, and what it gives, at the function.
    fn reject_signature(&self, function: &Function) {
        if let Code::Body { params, .. } | Code::Declared { params, .. } = &function.code {
            for param in params {
                if let Some(family) = untranslated_in(&param.ty) {
                    self.error(param.span, family.message());
                }
            }
        }
        self.reject_declared([&function.output], function.symbol);
    }

    fn reject_declared<'t>(&self, types: impl IntoIterator<Item = &'t Type>, symbol: SymbolId) {
        if let Some(family) = types.into_iter().find_map(untranslated_in)
            && let Some(span) = self.symbol_span(symbol)
        {
            self.error(span, family.message());
        }
    }
}
