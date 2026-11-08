//! The types of the records of `Iterator` and of the traits beside it: what an iterator hands
//! generic code, its own methods where its impl writes them.

use oxc_ast::ast::{TSSignature, TSType};
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{IntType, Type};

use crate::TsCodegen;
use crate::js::{Param as JsParam, TypeParam};
use crate::runtime::iterator::{IteratorOverride, IteratorRecordMethod};
use crate::runtime::records::RecordParameter;
use crate::types::size_hint_type;

/// The type parameter of what an iterator's own `fold` accumulates.
const FOLDED: &str = "Folded";

impl<'a> TsCodegen<'_, 'a> {
    /// The members of the record of `Iterator` of `iterator`, which yields `item`: its `next`,
    /// and its own `size_hint` where it overrides it.
    pub(super) fn iterator_record_members(
        &self,
        iterator: &Type,
        item: Type,
    ) -> Vec<TSSignature<'a>> {
        let iterator_param = || JsParam {
            name: RecordParameter::Iterator.as_str().to_string(),
            ty: Some(self.compile_type(iterator)),
            optional: false,
        };
        // Where the vtable erases the iterator's type, each member is a method, which checks
        // its iterator bivariantly and so holds the record of whatever type the object was made
        // of; elsewhere a member is a function of the iterator's own type.
        let erased = self.erase_dyn.get();
        let member =
            |name: &str, params: Vec<JsParam<'a>>, output: TSType<'a>, optional: bool| match (
                erased, optional,
            ) {
                (true, true) => self
                    .js
                    .optional_method_signature(name, Vec::new(), params, output),
                (true, false) => self.js.method_signature(name, Vec::new(), params, output),
                (false, true) => self
                    .js
                    .optional_property_signature(name, self.js.ty_function(params, output)),
                (false, false) => {
                    self.js
                        .property_signature(name, self.js.ty_function(params, output), true)
                }
            };
        let item_type = item.clone();
        let optional_item = Type::Std(StdType::Option, vec![item]);
        let usize_type = Type::Int(IntType::Usize);
        vec![
            member(
                IteratorRecordMethod::Next.as_str(),
                vec![iterator_param()],
                self.compile_type(&optional_item),
                false,
            ),
            member(
                IteratorRecordMethod::SizeHint.as_str(),
                vec![iterator_param()],
                self.compile_type(&size_hint_type()),
                true,
            ),
            // What the impl writes its own of, which generic code calls in place of Rust's.
            member(
                IteratorOverride::Count.as_str(),
                vec![iterator_param()],
                self.compile_type(&usize_type),
                true,
            ),
            member(
                IteratorOverride::Last.as_str(),
                vec![iterator_param()],
                self.compile_type(&optional_item),
                true,
            ),
            member(
                IteratorOverride::Nth.as_str(),
                vec![
                    iterator_param(),
                    JsParam {
                        name: RecordParameter::Index.as_str().to_string(),
                        ty: Some(self.compile_type(&usize_type)),
                        optional: false,
                    },
                ],
                self.compile_type(&optional_item),
                true,
            ),
            self.fold_signature(iterator, &item_type),
        ]
    }

    /// `fold?<A>(iterator, initial: A, folder: (accumulated: A, value: Item) => A): A`: the
    /// iterator's own `fold`, where its impl writes one.
    fn fold_signature(&self, iterator: &Type, item: &Type) -> TSSignature<'a> {
        let accumulated = || self.js.ty_ref(FOLDED, Vec::new());
        let folder = self.js.ty_function(
            vec![
                JsParam {
                    name: "accumulated".to_string(),
                    ty: Some(accumulated()),
                    optional: false,
                },
                JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.compile_type(item)),
                    optional: false,
                },
            ],
            accumulated(),
        );
        self.js.optional_method_signature(
            IteratorOverride::Fold.as_str(),
            vec![TypeParam {
                name: FOLDED.to_string(),
                constraint: None,
            }],
            vec![
                JsParam {
                    name: RecordParameter::Iterator.as_str().to_string(),
                    ty: Some(self.compile_type(iterator)),
                    optional: false,
                },
                JsParam {
                    name: "initial".to_string(),
                    ty: Some(accumulated()),
                    optional: false,
                },
                JsParam {
                    name: "folder".to_string(),
                    ty: Some(folder),
                    optional: false,
                },
            ],
            accumulated(),
        )
    }

    /// The record of a trait an iterator has beside `Iterator`, of its one method. An exact
    /// size iterator's `len` is Rust's where the impl does not write its own.
    pub(super) fn iterator_method_record(
        &self,
        method: IteratorRecordMethod,
        iterator: &Type,
        output: &Type,
    ) -> TSType<'a> {
        let stepping = self.js.ty_function(
            vec![JsParam {
                name: RecordParameter::Iterator.as_str().to_string(),
                ty: Some(self.compile_type(iterator)),
                optional: false,
            }],
            self.compile_type(output),
        );
        let member = method.as_str();
        self.js.ty_literal(vec![match method {
            IteratorRecordMethod::Len => self.js.optional_property_signature(member, stepping),
            IteratorRecordMethod::Next
            | IteratorRecordMethod::SizeHint
            | IteratorRecordMethod::NextBack => self.js.property_signature(member, stepping, true),
        }])
    }
}
