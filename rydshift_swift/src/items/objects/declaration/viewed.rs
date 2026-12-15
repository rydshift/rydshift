//! What a trait object declares of each supertrait of the standard library's it views the value it
//! was made of as (`objects/viewed.rs`): the protocol's requirement that gives the runtime's object
//! of it, each conformer's implementation, made by the impl of the supertrait the value's impl
//! stands on, and the namespace's view of it.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::TraitObject;

use super::super::layout::LAYOUT_FIELD;
use super::support::{mutable_box_reference, receiver};
use super::{Conformer, GLUE, Holder, VALUE_FIELD, param, witness_value};
use crate::SwiftCodegen;
use crate::body::operators::assign_method;
use crate::drops::glues::VALUE;
use crate::items::objects::shape::{ObjectShape, ObjectSupertrait, Receiver};
use crate::items::objects::standard_kinds::Standard;
use crate::items::objects::viewed::{ViewForm, erased_witness, viewed_requirement};
use crate::runtime::thrown::panics;
use crate::runtime::{Runtime, Viewed};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Statement, Type as SwiftType,
};
use crate::witnesses::associated::bound_member;

/// What the runtime's view protocol names the object it views as.
const VIEWED_OBJECT: &str = "ViewedObject";

impl SwiftCodegen<'_> {
    /// The object protocol's requirement that gives the runtime's object of `supertrait`, of
    /// `standard`, one `shape`'s trait has, of an object `opened`, in `form`: none in the erased
    /// form where it is the fixed one.
    pub(super) fn viewed_requirement_declaration(
        &self,
        shape: &ObjectShape<'_>,
        supertrait: &ObjectSupertrait,
        standard: Standard,
        opened: &TraitObject,
        form: ViewForm,
        place: SpanId,
    ) -> Option<Option<SwiftFunction>> {
        let trait_name = self.object_trait_name(shape.symbol)?;
        let (witness, output) = match form {
            ViewForm::Fixed => {
                let object = self.standard_supertrait_object(shape, supertrait, opened);
                (
                    supertrait.witness.clone(),
                    self.standard_object_type(standard, &object, Some(place))?,
                )
            }
            ViewForm::Erased => {
                let Some(erased) = self.erased_supertrait_object(shape, supertrait, opened) else {
                    return Some(None);
                };
                (
                    erased_witness(&supertrait.witness),
                    self.in_trait_scope(shape, || {
                        self.standard_object_type(standard, &erased, Some(place))
                    })?,
                )
            }
        };
        Some(Some(SwiftFunction {
            name: viewed_requirement(&trait_name, &witness),
            is_static: false,
            generics: Vec::new(),
            params: Vec::new(),
            throws: None,
            output,
            requirements: Vec::new(),
            body: None,
        }))
    }

    /// The implementation `conformer` declares of that requirement: the runtime's object over the
    /// value it holds, where that value is, by `witness`, the impl of the supertrait the value's
    /// impl stands on. It drops the value as the object does, where it is upcast from an owning
    /// one. Both forms are the same object, as a conformer holds a parameter the trait takes as a
    /// function as the trait's protocol writes it.
    pub(super) fn viewed_implementation(
        &self,
        shape: &ObjectShape<'_>,
        supertrait: &ObjectSupertrait,
        standard: Standard,
        conformer: &Conformer<'_>,
        witness: SwiftType,
        form: ViewForm,
    ) -> Option<Option<SwiftFunction>> {
        let Some(mut function) = self.viewed_requirement_declaration(
            shape,
            supertrait,
            standard,
            conformer.opened,
            form,
            conformer.place,
        )?
        else {
            return Some(None);
        };
        let holder = conformer.holder;
        let value = Expression::SelfValue.member(VALUE_FIELD);
        let glue = Expression::SelfValue.member(GLUE);
        // The layout of what the object was made of, which the runtime's object of it keeps.
        let layout = Expression::SelfValue.member(LAYOUT_FIELD);
        let shared = receiver(holder, Receiver::Shared, witness_value(&witness))
            .unwrap_or_else(|| value.clone());
        let metatype = Expression::Metatype(witness.clone());
        let runtime = standard.runtime().value();
        // An object of a writer, a reader or a mutable view lends through the place the value is
        // in, and only reads it behind a shared reference.
        let lending = |(made, shared): (Expression, Expression), extra: Vec<Expression>| {
            let (constructor, held) = match holder {
                Holder::Boxed => (made, mutable_box_reference(witness_value(&witness))),
                Holder::Placed => (made, value.clone()),
                Holder::Lent => (shared, value.clone()),
            };
            constructor.call(
                [held, metatype.clone()]
                    .into_iter()
                    .chain(extra)
                    .chain([glue.clone(), layout.clone()])
                    .collect(),
            )
        };
        let makers = (runtime.clone(), runtime.clone().member("shared"));
        let made = match standard {
            Standard::Format(_) => {
                let formatter = "formatter".to_owned();
                let render = Expression::Closure {
                    params: vec![(formatter.clone(), Runtime::Formatter.ty(Vec::new()))],
                    throws: Some(panics()),
                    output: Runtime::FmtResult.ty(Vec::new()),
                    body: vec![Statement::Return(Some(
                        Expression::TypeName(witness.clone())
                            .member("fmt")
                            .call(vec![shared, Expression::Name(formatter)])
                            .tried(),
                    ))],
                };
                runtime.call(vec![render, glue, layout])
            }
            Standard::PartialEq
            | Standard::ToString
            | Standard::Descriptor(_)
            | Standard::Deref
            | Standard::Index
            | Standard::BuildHasher => runtime.call(vec![shared, metatype, glue, layout]),
            Standard::View(view) if !view.mutable() => {
                runtime.call(vec![shared, metatype, glue, layout])
            }
            Standard::View(_)
            | Standard::Hasher
            | Standard::IoWrite
            | Standard::IoRead
            | Standard::Seek
            | Standard::FmtWrite
            | Standard::DerefMut
            | Standard::IndexMut => lending(makers, Vec::new()),
            // A compound assignment's object is made by the maker of its operator.
            Standard::Assign(op) => {
                let method = assign_method(op);
                let shared = runtime.clone().member(&format!("{method}Shared"));
                lending((runtime.member(&method), shared), Vec::new())
            }
            Standard::Future => {
                let future = Expression::TypeName(Runtime::Future.ty(Vec::new()));
                let makers = (
                    future.clone().member("viewing"),
                    future.member("viewingShared"),
                );
                lending(makers, Vec::new())
            }
            // A buffered reader reads by the impl of `Read` its impl of `BufRead` stands on.
            Standard::BufRead => lending(
                makers,
                vec![Expression::Metatype(
                    witness.clone().member(&bound_member(0), Vec::new()),
                )],
            ),
            // An order compares for equality by the value's impl of the `PartialEq` it stands on,
            // which the conformer is generic at.
            Standard::PartialOrd => {
                let Some(reached) = conformer.implied.iter().find(|reached| {
                    reached.declaring == shape.symbol && reached.witness == supertrait.witness
                }) else {
                    self.error(
                        conformer.place,
                        "rydshift: a trait object views its value as a supertrait it has no view of",
                    );
                    return None;
                };
                let equality = SwiftType::named(&reached.implied_equality(), &[]);
                runtime.call(vec![
                    shared,
                    metatype,
                    Expression::Metatype(equality),
                    glue,
                    layout,
                ])
            }
            Standard::Error | Standard::Any | Standard::Auto => {
                self.error(
                    conformer.place,
                    "rydshift: a trait object views its value as a supertrait it has no view of",
                );
                return None;
            }
        };
        function.body = Some(vec![Statement::Return(Some(made))]);
        Some(Some(function))
    }

    /// The namespace's view of an object of `shape`, `object` of `opened`, as each supertrait of
    /// the standard library's it views the value as, in each form: generic at the types the object
    /// fixes, as its formatting witnesses are.
    pub(super) fn object_views(
        &self,
        shape: &ObjectShape<'_>,
        object: &SwiftType,
        opened: &TraitObject,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let generics: Vec<Generic> = shape
            .associated
            .iter()
            .map(|associated| Generic {
                name: associated.name.clone(),
                conforms: None,
            })
            .collect();
        let mut views = Vec::new();
        for reached in self.reached_standards(shape, opened, place)? {
            for form in [ViewForm::Fixed, ViewForm::Erased] {
                if form == ViewForm::Erased && reached.erased.is_none() {
                    continue;
                }
                let viewed = self.reached_object_type(&reached, form, place)?;
                views.push(Declaration::Witness {
                    name: reached.view(form),
                    generics: generics.clone(),
                    conforms: vec![Runtime::Viewed(Viewed::ObjectView).ty(Vec::new())],
                    requirements: Vec::new(),
                    members: vec![
                        Declaration::TypeAlias {
                            name: VALUE.to_owned(),
                            ty: object.clone(),
                        },
                        Declaration::TypeAlias {
                            name: VIEWED_OBJECT.to_owned(),
                            ty: viewed.clone(),
                        },
                        Declaration::Function(SwiftFunction {
                            name: "view".to_owned(),
                            is_static: true,
                            generics: Vec::new(),
                            params: vec![param("object", object.clone())],
                            throws: None,
                            output: viewed,
                            requirements: Vec::new(),
                            body: Some(vec![Statement::Return(Some(
                                Expression::name("object")
                                    .member(&reached.requirement(form))
                                    .call(Vec::new()),
                            ))]),
                        }),
                    ],
                });
            }
        }
        Some(views)
    }
}
