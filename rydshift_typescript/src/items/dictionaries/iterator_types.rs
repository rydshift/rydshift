//! The types of the records of `Iterator` and of the traits beside it: what an iterator hands
//! generic code, its own methods where its impl writes them.

use oxc_ast::ast::{TSSignature, TSType};
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{IntType, Type, Tys};

use crate::TsCodegen;
use crate::js::{Param as JsParam, TypeParam};
use crate::runtime::iterator::IteratorRecordMethod;
use crate::runtime::iterator_overrides::{IteratorOverride, OwnConsumer};
use crate::runtime::records::RecordParameter;
use crate::runtime::types::RuntimeType;
use crate::types::size_hint_type;

/// The type parameter of what an iterator's own `fold` accumulates.
const FOLDED: &str = "Folded";
/// The type parameter of what an iterator's own `find_map` maps to.
const MAPPED: &str = "Mapped";

impl<'a> TsCodegen<'_, 'a> {
    /// The members of the record of `Iterator` of `iterator`, which yields `item`: its `next`,
    /// and its own `size_hint` where it overrides it.
    pub(super) fn iterator_record_members(
        &self,
        iterator: &Type,
        item: Type,
    ) -> Vec<TSSignature<'a>> {
        self.iterator_record_members_of(&|| self.compile_type(iterator), item)
    }

    /// The members of the record of `Iterator` of the iterator of the type `iterator` makes.
    pub(crate) fn iterator_record_members_of(
        &self,
        iterator: &dyn Fn() -> TSType<'a>,
        item: Type,
    ) -> Vec<TSSignature<'a>> {
        let iterator_param = || JsParam {
            name: RecordParameter::Iterator.as_str().to_string(),
            ty: Some(iterator()),
            optional: false,
        };
        // Where the library calls it, which an impl's own that tracks its caller is handed.
        let at = || JsParam {
            optional: true,
            ..self.caller_param()
        };
        // Where the vtable erases the iterator's type, each member is a method, which checks
        // its iterator bivariantly and so holds the record of whatever type the object was made
        // of; elsewhere a member is a function of the iterator's own type. One an impl may leave
        // out is the method's type, which a record that writes it `undefined` meets too.
        let erased = self.erasing_objects();
        let member =
            |name: &str, params: Vec<JsParam<'a>>, output: TSType<'a>, optional: bool| match (
                erased, optional,
            ) {
                (true, true) => self.js.optional_property_signature(
                    name,
                    self.js.ty_indexed(
                        self.js.ty_literal(vec![self.js.method_signature(
                            name,
                            Vec::new(),
                            params,
                            output,
                        )]),
                        self.js.ty_string_literal(name),
                    ),
                ),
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
        let optional_item = Type::Std(StdType::Option, Tys::new(vec![item]));
        let usize_type = Type::Int(IntType::Usize);
        vec![
            member(
                IteratorRecordMethod::Next.as_str(),
                vec![iterator_param(), at()],
                self.compile_type(&optional_item),
                false,
            ),
            member(
                IteratorRecordMethod::SizeHint.as_str(),
                vec![iterator_param(), at()],
                self.compile_type(&size_hint_type()),
                true,
            ),
            // What the impl writes its own of, which generic code calls in place of Rust's.
            member(
                IteratorOverride::Count.as_str(),
                vec![iterator_param(), at()],
                self.compile_type(&usize_type),
                true,
            ),
            member(
                IteratorOverride::Last.as_str(),
                vec![iterator_param(), at()],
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
                    at(),
                ],
                self.compile_type(&optional_item),
                true,
            ),
            self.fold_signature(iterator, &item_type),
        ]
        .into_iter()
        .chain(OwnConsumer::ALL.into_iter().map(|consumer| {
            // A closure is taken as `unknown`, an index as a `usize`.
            let handed = match consumer {
                OwnConsumer::NthBack => JsParam {
                    name: RecordParameter::Index.as_str().to_string(),
                    ty: Some(self.compile_type(&usize_type)),
                    optional: false,
                },
                OwnConsumer::Any
                | OwnConsumer::All
                | OwnConsumer::Find
                | OwnConsumer::Rfind
                | OwnConsumer::Position
                | OwnConsumer::Rposition
                | OwnConsumer::ForEach
                | OwnConsumer::Reduce
                | OwnConsumer::MaxBy
                | OwnConsumer::MinBy
                | OwnConsumer::FindMap => JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.js.ty_unknown()),
                    optional: false,
                },
            };
            let output = match consumer {
                OwnConsumer::Any | OwnConsumer::All => self.js.ty_boolean(),
                OwnConsumer::Position | OwnConsumer::Rposition => self.compile_type(&Type::Std(
                    StdType::Option,
                    Tys::new(vec![usize_type.clone()]),
                )),
                OwnConsumer::ForEach => self.compile_type(&Type::Unit),
                OwnConsumer::Find
                | OwnConsumer::Rfind
                | OwnConsumer::Reduce
                | OwnConsumer::MaxBy
                | OwnConsumer::MinBy
                | OwnConsumer::NthBack => self.compile_type(&optional_item),
                OwnConsumer::FindMap => self.runtime_type_with_arguments(
                    RuntimeType::Option,
                    vec![self.js.ty_ref(MAPPED, Vec::new())],
                ),
            };
            let generics = match consumer {
                OwnConsumer::FindMap => vec![TypeParam {
                    default: None,
                    name: MAPPED.to_string(),
                    constraint: None,
                }],
                OwnConsumer::Any
                | OwnConsumer::All
                | OwnConsumer::Find
                | OwnConsumer::Rfind
                | OwnConsumer::Position
                | OwnConsumer::Rposition
                | OwnConsumer::ForEach
                | OwnConsumer::Reduce
                | OwnConsumer::MaxBy
                | OwnConsumer::MinBy
                | OwnConsumer::NthBack => Vec::new(),
            };
            // A method, whose parameters are checked both ways, so the impl's own of a type
            // parameter's bound and the runtime's of a function are both held by it.
            self.js.optional_method_signature(
                consumer.as_str(),
                generics,
                vec![iterator_param(), handed, at()],
                output,
            )
        }))
        .collect()
    }

    /// `fold?<A>(iterator, initial: A, folder: (accumulated: A, value: Item) => A, foldCodecs?,
    /// at?): A`: the iterator's own `fold`, where its impl writes one.
    fn fold_signature(&self, iterator: &dyn Fn() -> TSType<'a>, item: &Type) -> TSSignature<'a> {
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
                default: None,
                name: FOLDED.to_string(),
                constraint: None,
            }],
            vec![
                JsParam {
                    name: RecordParameter::Iterator.as_str().to_string(),
                    ty: Some(iterator()),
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
                // What a call of the program's hands the impl's own, as its record's member is.
                JsParam {
                    name: RecordParameter::FoldCodecs.as_str().to_string(),
                    ty: Some(self.js.ty_unknown()),
                    optional: true,
                },
                self.location_param(),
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
        // A method, which a record of a concrete iterator meets as the record of an object's
        // iterator, as a record's method of `Iterator` does. One an impl may leave out is the
        // method's type, which a record that writes it `undefined` meets too.
        let params = vec![JsParam {
            name: RecordParameter::Iterator.as_str().to_string(),
            ty: Some(self.compile_type(iterator)),
            optional: false,
        }];
        let member = method.as_str();
        let stepping =
            self.js
                .method_signature(member, Vec::new(), params, self.compile_type(output));
        self.js.ty_literal(vec![match method {
            IteratorRecordMethod::Len => self.js.optional_property_signature(
                member,
                self.js.ty_indexed(
                    self.js.ty_literal(vec![stepping]),
                    self.js.ty_string_literal(member),
                ),
            ),
            IteratorRecordMethod::Next
            | IteratorRecordMethod::SizeHint
            | IteratorRecordMethod::NextBack => stepping,
        }])
    }
}
