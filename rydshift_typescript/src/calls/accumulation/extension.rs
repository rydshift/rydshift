//! `Extend`: the records of the standard library's impls, and the calls of `extend_one` and
//! `extend_reserve`, which reach any impl through its record and Rust's defaults where it writes
//! neither.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::extension::ReferencedItems;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::proc_macro::StreamExtension;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::{IntType, Ty, Type, Tys};

use super::super::super::TsCodegen;
use super::super::super::format::StdCall;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::iterator::IterMethod;
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::trait_records::TraitMethod;
use super::records::type_operand;
use super::{MADE, TAKEN, TAKEN_RECORD};

/// The parameter of a record's `extendReserve` that takes how many more it reserves for.
const ADDITIONAL: &str = "additional";
/// The parameter of a record's `extendOne` that takes the item.
const ITEM: &str = "item";

impl<'a> TsCodegen<'_, 'a> {
    /// The record of a standard impl of `Extend`: the iterable made an iterator through its
    /// record, and handed to the collection's `extend` as a call of it would be, and the impl's
    /// own `extend_one` and `extend_reserve` where Rust's defaults do not stand for them.
    pub(crate) fn extension_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        if let Some(record) = self.path_extension_record(bound, span) {
            return record;
        }
        let extended = &bound.trait_ref.self_ty;
        let element = bound.trait_ref.types().next()?;
        let target = RecordParameter::Value.as_str();
        let iterated = self.stepped_iterable()?;
        let target_value = self.extended_value(extended);
        let borrowed = Type::Reference {
            mutable: true,
            pointee: Ty::new(extended.clone()),
        };
        let operands = [
            type_operand(borrowed.clone(), span),
            type_operand(
                Type::Std(StdType::Iterator, Tys::new(vec![element.clone()])),
                span,
            ),
        ];
        let field_records = || {
            bound
                .nested
                .iter()
                .filter(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Extend))
                .filter_map(|proof| self.trait_record(proof, span))
                .collect::<Vec<_>>()
        };
        let body = self.collect(|| {
            if let Type::Tuple(fields) = extended {
                let records = field_records();
                if records.len() != fields.len() {
                    self.error(
                        span,
                        "rydshift: a tuple's `Extend` without each field's impl",
                    );
                    return;
                }
                let extended = self.js.call(
                    self.runtime_member(RuntimeValue::Iter, IterMethod::ExtendTuple.as_str()),
                    [
                        iterated,
                        target_value,
                        self.js.array(records),
                        self.glues_of(tuple_fields(element)),
                    ],
                );
                self.push(self.js.expr_stmt(extended));
                return;
            }
            if let Some(taken) = StreamExtension::of(extended, element) {
                let visited = self.stream_extended(taken, target_value, iterated);
                self.push(self.js.expr_stmt(visited));
                return;
            }
            // `()` takes each item and keeps none, by a `for_each` of its own.
            if *extended == Type::Unit {
                let visited = self.js.call(
                    self.runtime_member(RuntimeValue::Iter, IterMethod::ExtendUnit.as_str()),
                    [iterated],
                );
                self.push(self.js.expr_stmt(visited));
                return;
            }
            let extending = self.std_call_with(
                StdCall {
                    item: StdItem::Vec(VecFunction::Extend),
                    impls: std::slice::from_ref(bound),
                    layouts: None,
                    caller: None,
                    site: None,
                },
                &[&operands[0], &operands[1]],
                &Type::Unit,
                span,
                vec![target_value, iterated],
            );
            self.push(self.js.expr_stmt(extending));
        });
        let target_param = || JsParam {
            name: target.to_string(),
            ty: Some(self.compile_type(&borrowed)),
            optional: false,
        };
        let params = vec![
            target_param(),
            JsParam {
                name: RecordParameter::Iterator.as_str().to_string(),
                ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                optional: false,
            },
            JsParam {
                name: TAKEN_RECORD.to_string(),
                ty: Some(self.iterable_dictionary(element)),
                optional: false,
            },
            self.location_param(),
            self.taken_glue(),
        ];
        let mut members = vec![(
            TraitMethod::Extend.as_str().to_string(),
            self.js.generic_arrow(
                &[TAKEN.to_string(), MADE.to_string()],
                params,
                self.compile_type(&Type::Unit),
                body,
            ),
        )];
        if let Type::Tuple(_) = extended {
            let records = self.js.array(field_records());
            let one = self.js.call(
                self.runtime_member(RuntimeValue::Iter, "extendOneTuple"),
                [
                    self.extended_value(extended),
                    self.js.ident(ITEM),
                    records,
                    self.glues_of(tuple_fields(element)),
                ],
            );
            members.push((
                "extendOne".to_string(),
                self.js.arrow_expr(
                    vec![
                        target_param(),
                        JsParam {
                            name: ITEM.to_string(),
                            ty: Some(self.compile_type(element)),
                            optional: false,
                        },
                    ],
                    one,
                ),
            ));
        }
        let tuple_records =
            matches!(extended, Type::Tuple(_)).then(|| self.js.array(field_records()));
        if let Some(reserved) = self.extended_reserve(extended, element, tuple_records) {
            members.push((
                "extendReserve".to_string(),
                self.js.arrow_expr(
                    vec![
                        target_param(),
                        JsParam {
                            name: ADDITIONAL.to_string(),
                            ty: Some(self.compile_type(&Type::Int(IntType::Usize))),
                            optional: false,
                        },
                    ],
                    reserved,
                ),
            ));
        }
        Some(self.js.object(members))
    }

    /// The collection a record's method changes, from the mutable reference it is handed: an
    /// object borrowed mutably is the object, which the reference holds.
    fn extended_value(&self, extended: &Type) -> JsExpression<'a> {
        let target = self.js.ident(RecordParameter::Value.as_str());
        if self.reference_is_boxed(extended) {
            target
        } else {
            self.js.call(self.runtime(RuntimeValue::Deref), [target])
        }
    }

    /// What the impl's own `extend_reserve` of `extended` does, where it writes one: a vector's,
    /// a deque's or a heap's `reserve`, the hash tables' share of it, characters' room in a
    /// string, and each field's in a tuple, whose records `tuple_records` holds.
    fn extended_reserve(
        &self,
        extended: &Type,
        element: &Type,
        tuple_records: Option<JsExpression<'a>>,
    ) -> Option<JsExpression<'a>> {
        let additional = self.js.ident(ADDITIONAL);
        let namespace = match extended {
            Type::Std(StdType::Vec, _) => RuntimeValue::Vec,
            Type::Std(StdType::VecDeque, _) => RuntimeValue::VecDeque,
            Type::Std(StdType::BinaryHeap, _) => RuntimeValue::BinaryHeap,
            Type::Std(StdType::HashMap, _) => RuntimeValue::HashMap,
            Type::Std(StdType::HashSet, _) => RuntimeValue::HashSet,
            // A string's text has no room to reserve where it is held as text.
            Type::Std(StdType::String, _)
                if *element.peel_references() == Type::Char && self.holds_string_objects() =>
            {
                return Some(self.js.call(
                    self.runtime_member(RuntimeValue::RustString, "extendReserveChars"),
                    [self.js.ident(RecordParameter::Value.as_str()), additional],
                ));
            }
            Type::Tuple(_) => {
                return Some(self.js.call(
                    self.runtime_member(RuntimeValue::Iter, "extendReserveTuple"),
                    [self.extended_value(extended), tuple_records?, additional],
                ));
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => return None,
        };
        Some(self.js.call(
            self.runtime_member(namespace, "extendReserve"),
            [self.extended_value(extended), additional],
        ))
    }

    /// What an `extend` of a standard collection is handed, `values`' second, wrapped in what
    /// Rust's impl of `Extend` of references steps it through: `cloned`, by the `Clone` the impl's
    /// proof among `impls` carries, `copied`, or a `map` of each pair to itself.
    pub(crate) fn referenced_items(
        &self,
        impls: &[Proof],
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> std::vec::IntoIter<JsExpression<'a>> {
        let Some(extended) = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        else {
            return values;
        };
        let Some(proof) = impls.iter().find(|proof| {
            proof.trait_ref.trait_id == TraitId::Std(StdTrait::Extend)
                && proof.trait_ref.self_ty == *extended
        }) else {
            return values;
        };
        let Some(kind) = proof
            .trait_ref
            .types()
            .next()
            .and_then(|element| ReferencedItems::of(extended, element))
        else {
            return values;
        };
        let mut values: Vec<_> = values.collect();
        let Some(items) = values.get_mut(1) else {
            return values.into_iter();
        };
        let taken = std::mem::replace(items, self.js.undefined());
        let iterated = self
            .js
            .call(self.runtime_member(RuntimeValue::Iter, "from"), [taken]);
        let iterated = match proof.trait_ref.types().next() {
            Some(element) => self.read_items(iterated, element),
            None => iterated,
        };
        let adapter = |method: IterMethod| self.runtime_member(RuntimeValue::Iter, method.as_str());
        *items = match kind {
            ReferencedItems::Cloned => {
                let record = proof
                    .trait_ref
                    .types()
                    .next()
                    .and_then(|element| {
                        let Type::Reference { pointee, .. } = element else {
                            return None;
                        };
                        proof.nested.iter().find(|nested| {
                            nested.trait_ref.trait_id == TraitId::Std(StdTrait::Clone)
                                && nested.trait_ref.self_ty == **pointee
                        })
                    })
                    .and_then(|clone| self.trait_record(clone, span));
                let Some(record) = record else {
                    *items = self.rejected(
                        span,
                        "rydshift: an `Extend` of references without its items' `Clone`",
                    );
                    return values.into_iter();
                };
                self.js
                    .call(adapter(IterMethod::Cloned), [iterated, record])
            }
            ReferencedItems::Copied => self.js.call(adapter(IterMethod::Copied), [iterated]),
            ReferencedItems::Mapped => {
                let pair = "pair";
                let identity = self.js.arrow_expr(
                    vec![JsParam {
                        name: pair.to_string(),
                        ty: None,
                        optional: false,
                    }],
                    self.js.ident(pair),
                );
                self.js.call(adapter(IterMethod::Map), [iterated, identity])
            }
        };
        values.into_iter()
    }

    /// The glue of each part of a tuple an extension takes, `undefined` where none has any.
    pub(crate) fn glues_of(&self, parts: &[Type]) -> JsExpression<'a> {
        let drops = parts
            .iter()
            .map(|part| self.drop_function(part))
            .collect::<Vec<_>>();
        if drops.iter().all(Option::is_none) {
            return self.js.undefined();
        }
        self.js.array(
            drops
                .into_iter()
                .map(|glue| glue.unwrap_or_else(|| self.js.undefined())),
        )
    }

    /// `Extend::extend_one` or `extend_reserve`, `method`, through the record of the impl
    /// `proof` selects: the runtime's call of the record's own, or of Rust's default.
    pub(crate) fn extension_method_call(
        &self,
        method: StdTraitMethodName,
        proof: &Proof,
        arguments: &[&Expression],
        handed: Option<CallerLocation>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        let mut values = vec![record];
        values.extend(self.operands(arguments));
        // Where it is called, which an impl's own that tracks its caller reports, last.
        let location = self.handed_caller(handed, span);
        let helper = match method {
            StdTraitMethodName::ExtendOne => {
                // What drops the item where Rust's default hands it to an `extend` that leaves it.
                let glue = proof
                    .trait_ref
                    .types()
                    .next()
                    .and_then(|item| self.drop_function(item));
                match glue {
                    Some(glue) => values.push(glue),
                    None if location.is_some() => values.push(self.js.undefined()),
                    None => {}
                }
                IterMethod::ExtendOne
            }
            StdTraitMethodName::ExtendReserve => IterMethod::ExtendReserve,
            StdTraitMethodName::From
            | StdTraitMethodName::Into
            | StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::IndexMut
            | StdTraitMethodName::TryFrom
            | StdTraitMethodName::TryInto
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::Index
            | StdTraitMethodName::Hash
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::CloneInto
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Description
            | StdTraitMethodName::Cause
            | StdTraitMethodName::Report
            | StdTraitMethodName::Wake(_)
            | StdTraitMethodName::Descriptor(_)
            | StdTraitMethodName::BuildHasher
            | StdTraitMethodName::HashOne
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::RangeBounds(_)
            | StdTraitMethodName::Write(_)
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::IoRead(_)
            | StdTraitMethodName::BufRead(_)
            | StdTraitMethodName::Seek(_) => {
                return self.rejected(span, "rydshift: an extension method of another trait");
            }
        };
        values.extend(location);
        self.js.call(
            self.runtime_member(RuntimeValue::Iter, helper.as_str()),
            values,
        )
    }
}

/// The parts of the tuple items an extension of a tuple takes.
pub(super) fn tuple_fields(element: &Type) -> &[Type] {
    match element {
        Type::Tuple(parts) => parts,
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => &[],
    }
}
