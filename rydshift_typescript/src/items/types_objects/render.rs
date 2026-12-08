//! Objects of types as TypeScript writes them.

use oxc_ast::ast::TSType;
use rydshift_ir::call::TraitId;
use rydshift_ir::symbol::SymbolId;

use super::super::super::TsCodegen;
use super::super::super::naming::records::RecordForm;
use super::object::TypesArgument;
use super::{NESTED, TypeValue, TypesBase, TypesObject, nested_member, projection_member};

impl<'a> TsCodegen<'_, 'a> {
    /// `object` whole, a `Types` of its trait: a member for each projection, and `N`, its nested
    /// pairs, where its trait has some.
    pub(crate) fn types_object_type(&self, object: &TypesObject) -> TSType<'a> {
        match object {
            TypesObject::Named { base, path } => self.named_types(base, path),
            TypesObject::Fields {
                projections,
                nested,
            } => self.js.ty_object(
                projections
                    .iter()
                    .enumerate()
                    .map(|(index, value)| {
                        (projection_member(index), self.type_value_type(value), true)
                    })
                    .chain(
                        (!nested.is_empty())
                            .then(|| (NESTED.to_owned(), self.nested_object_type(object), true)),
                    )
                    .collect(),
            ),
        }
    }

    /// The nested pairs of `object`, a `Nested` of its trait: what a record type and a parameter
    /// of nested types are given, and the `N` of a whole one. A bound's are its parameter.
    pub(crate) fn nested_object_type(&self, object: &TypesObject) -> TSType<'a> {
        if let Some(name) = object.nested_parameter() {
            return self.js.ty_ref(name, Vec::new());
        }
        match object {
            TypesObject::Named { base, path } => self.js.ty_indexed(
                self.named_types(base, path),
                self.js.ty_string_literal(NESTED),
            ),
            TypesObject::Fields { nested, .. } => self.js.ty_object(
                nested
                    .iter()
                    .enumerate()
                    .map(|(index, object)| {
                        (nested_member(index), self.types_object_type(object), true)
                    })
                    .collect(),
            ),
        }
    }

    /// The type `value` is.
    pub(crate) fn type_value_type(&self, value: &TypeValue) -> TSType<'a> {
        match value {
            TypeValue::Type(ty) => self.compile_type(ty),
            TypeValue::Member(object, index) => match object.as_ref() {
                TypesObject::Named { base, path } => self.js.ty_indexed(
                    self.named_types(base, path),
                    self.js.ty_string_literal(&projection_member(*index)),
                ),
                TypesObject::Fields { projections, .. } => projections
                    .get(*index)
                    .map_or_else(|| self.js.ty_never(), |value| self.type_value_type(value)),
            },
        }
    }

    /// `base` read through the nested pairs at `path`, whole: from a whole object through its
    /// `N`, from a parameter of nested types directly.
    fn named_types(&self, base: &TypesBase, path: &[usize]) -> TSType<'a> {
        let (named, path) = match (base, path.split_first()) {
            (TypesBase::Nested(name, _), Some((first, rest))) => (
                self.js.ty_indexed(
                    self.js.ty_ref(name, Vec::new()),
                    self.js.ty_string_literal(&nested_member(*first)),
                ),
                rest,
            ),
            // Only the members of a parameter of nested types are objects whole.
            (TypesBase::Nested(name, _), None) => (self.js.ty_ref(name, Vec::new()), path),
            (TypesBase::Parameter(name), _) => (self.js.ty_ref(name, Vec::new()), path),
            (TypesBase::Impl { symbol, arguments }, _) => {
                let name = self.impl_types_reference(*symbol);
                let named = self.js.ty_ref(
                    &name,
                    arguments
                        .iter()
                        .map(|argument| match argument {
                            TypesArgument::Type(ty) => self.compile_type(ty),
                            TypesArgument::Object(object) => self.types_object_type(object),
                        })
                        .collect(),
                );
                (named, path)
            }
        };
        path.iter().fold(named, |read, index| {
            self.js.ty_indexed(
                self.js.ty_indexed(read, self.js.ty_string_literal(NESTED)),
                self.js.ty_string_literal(&nested_member(*index)),
            )
        })
    }

    /// The name this module refers to the interface of what the impl `symbol` gives by.
    pub(crate) fn impl_types_reference(&self, symbol: SymbolId) -> String {
        let Some(name) = self.naming.impl_types.get(&symbol).cloned() else {
            if let Some(span) = self.symbol_span(symbol) {
                self.error(
                    span,
                    "rydshift: the interface of the associated types an impl gives was not named; this is a bug in rydshift",
                );
            }
            return "never".to_owned();
        };
        self.lambda_reference(symbol, name)
    }

    /// The interface `form` of the trait `trait_id`, as this module refers to it.
    pub(crate) fn trait_interface(&self, trait_id: TraitId, form: RecordForm) -> TSType<'a> {
        let TraitId::User(symbol) = trait_id else {
            return self.js.ty_never();
        };
        let Some(span) = self.symbol_span(symbol) else {
            return self.js.ty_never();
        };
        let name = self.record_name(symbol, form, span);
        self.js.ty_ref(&name, Vec::new())
    }
}
