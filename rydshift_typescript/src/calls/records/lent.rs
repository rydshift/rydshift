//! Where what the standard library's impls of `Index`, `Deref`, `AsRef` and `Borrow` lend lies, as
//! a member of each impl's record beside the one that gives it: generic code that reads the
//! address of what a bound lends it calls that one.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::body::ElementLayout;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type};

use crate::TsCodegen;
use crate::calls::collections::collection_namespace;
use crate::calls::places::index::nested_standard;
use crate::calls::records::slice_index::slice_index_proof;
use crate::js::Param as JsParam;
use crate::runtime::RuntimeValue;
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::{LentMember, TraitMethod};
use crate::runtime::types::RuntimeType;
use crate::runtime::vec::VecMethod;

/// The element of a vector, an array or a slice.
fn row_element(row: &Type) -> Option<&Type> {
    match row {
        Type::Std(StdType::Vec, parts) => parts.first(),
        Type::Array { element, .. } | Type::Slice(element) => Some(element),
        _ => None,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// `record`, of the standard library's impl of `lending` that `bound` selects, with where what
    /// the impl lends lies, where the crate reads the address of what a bound lends generic code.
    pub(super) fn with_lent(
        &self,
        record: JsExpression<'a>,
        bound: &Proof,
        lending: StdTrait,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(member) = LentMember::of(lending) else {
            return record;
        };
        let standard = matches!(bound.source, ProofSource::Standard | ProofSource::Builtin);
        if !standard || !(self.reads_generic_lends() || self.reads_lent(bound, lending)) {
            return record;
        }
        let holder = self.js.ident(RecordParameter::Value.as_str());
        let lent = if lending == StdTrait::Index {
            self.lent_index(bound, holder, span)
        } else {
            self.lent_view(bound, lending, holder, span)
        };
        let Some(lent) = lent else {
            return record;
        };
        let self_ty = &bound.trait_ref.self_ty;
        let mut params = vec![JsParam {
            name: RecordParameter::Value.as_str().to_owned(),
            ty: Some(self.lent_holder(self_ty)),
            optional: false,
        }];
        if let Some(index) = bound
            .trait_ref
            .types()
            .next()
            .filter(|_| lending == StdTrait::Index)
        {
            params.push(JsParam {
                name: RecordParameter::Right.as_str().to_owned(),
                ty: Some(self.compile_type(index)),
                optional: false,
            });
            params.push(self.location_param());
        }
        self.lending(record, member.as_str(), self.js.arrow_expr(params, lent))
    }

    /// `record`, of the standard library's impl of `lending`, one that lends to change, that `bound`
    /// selects: its method gives what it lends where that lies, where the crate reads that.
    pub(super) fn with_placed_change(
        &self,
        record: JsExpression<'a>,
        bound: &Proof,
        lending: StdTrait,
        span: SpanId,
    ) -> JsExpression<'a> {
        let held = &bound.trait_ref.self_ty;
        let standard = matches!(bound.source, ProofSource::Standard | ProofSource::Builtin);
        if !standard || !self.reads_generic_lends() {
            return record;
        }
        let (method, parameter) = match lending {
            StdTrait::IndexMut => (TraitMethod::IndexMut, RecordParameter::Left),
            StdTrait::DerefMut => (TraitMethod::DerefMut, RecordParameter::Value),
            StdTrait::View(view) if view.mutable() => {
                (TraitMethod::of_view(view), RecordParameter::Value)
            }
            _ => return record,
        };
        let holder = self.js.ident(parameter.as_str());
        let mut params = vec![JsParam {
            name: parameter.as_str().to_owned(),
            ty: Some(self.lent_holder(held)),
            optional: false,
        }];
        let lent = if lending == StdTrait::IndexMut {
            let by_position = bound.trait_ref.types().next() == Some(&Type::Int(IntType::Usize));
            let element = match held {
                Type::Std(StdType::VecDeque, parts) => parts.first(),
                _ => row_element(held),
            };
            if !by_position || !element.is_some_and(|element| self.reference_is_boxed(element)) {
                return record;
            }
            params.push(JsParam {
                name: RecordParameter::Right.as_str().to_owned(),
                ty: Some(self.compile_type(&Type::Int(IntType::Usize))),
                optional: false,
            });
            params.push(self.location_param());
            self.lent_index(bound, holder, span)
        } else {
            match held {
                Type::Std(StdType::Box, _) if self.celled_box_type(held) => {
                    Some(self.placing_call("boxLent", [holder]))
                }
                Type::Std(
                    StdType::RefMut | StdType::MutexGuard | StdType::RwLockWriteGuard,
                    parts,
                ) if parts
                    .first()
                    .is_some_and(|part| self.reference_is_boxed(part)) =>
                {
                    Some(self.placing_call("guarded", [self.read_guard(holder)]))
                }
                _ => None,
            }
        };
        match lent {
            Some(lent) => self.lending(record, method.as_str(), self.js.arrow_expr(params, lent)),
            None => record,
        }
    }

    /// Whether the crate reads the address of a value of a type parameter or a projection.
    fn reads_generic_lends(&self) -> bool {
        self.addressed
            .own()
            .types()
            .iter()
            .any(|read| matches!(read, Type::Parameter(_) | Type::Projection { .. }))
    }

    /// `record` with `lends` as its `member`, which a use that asks for no such member takes too.
    fn lending(
        &self,
        record: JsExpression<'a>,
        member: &str,
        lends: JsExpression<'a>,
    ) -> JsExpression<'a> {
        self.placing_call(
            "lending",
            [record, self.js.object([(member.to_owned(), lends)])],
        )
    }

    /// A reference to `holder` as generic code keeps it: the object it is, or the `Ref` of its place.
    pub(crate) fn lent_holder(&self, holder: &Type) -> TSType<'a> {
        self.js.ty_union(vec![
            self.compile_type(holder),
            self.runtime_type_with_arguments(RuntimeType::Ref, vec![self.compile_type(holder)]),
        ])
    }

    /// Whether the crate reads the address of what the impl of `lending` that `bound` selects lends.
    fn reads_lent(&self, bound: &Proof, lending: StdTrait) -> bool {
        let held = &bound.trait_ref.self_ty;
        let own = self.addressed.own();
        match lending {
            StdTrait::View(_) => bound
                .trait_ref
                .types()
                .next()
                .is_some_and(|viewed| own.holds(viewed)),
            _ => {
                let mut parts = match held {
                    Type::Std(StdType::String, _) | Type::Str => vec![Type::Str],
                    Type::Std(_, parts) => parts.iter().cloned().collect(),
                    Type::Array { element, .. } | Type::Slice(element) => {
                        vec![element.as_ref().clone()]
                    }
                    Type::Reference { pointee, .. } => vec![pointee.as_ref().clone()],
                    _ => Vec::new(),
                };
                parts.push(held.clone());
                parts.iter().any(|part| own.holds(part))
            }
        }
    }

    /// How the elements lie that `bound`'s impl lends.
    fn lent_layout(&self, bound: &Proof, span: SpanId) -> Option<ElementLayout<JsExpression<'a>>> {
        self.laid_elements(bound.elements.as_deref()?, span)
    }

    fn read_holder(&self, holder: JsExpression<'a>) -> JsExpression<'a> {
        self.js.call(self.runtime(RuntimeValue::Deref), [holder])
    }

    /// The guard `holder` is or refers to: a guard is a `Ref` of its own, of what it lends.
    fn read_guard(&self, holder: JsExpression<'a>) -> JsExpression<'a> {
        self.js
            .call(self.runtime(RuntimeValue::DerefPlace), [holder])
    }

    fn placing_call(
        &self,
        member: &str,
        operands: impl IntoIterator<Item = JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js
            .call(self.runtime_member(RuntimeValue::Ptr, member), operands)
    }

    /// The `Ref` of what `holder` lends at the index the record is handed.
    fn lent_index(
        &self,
        bound: &Proof,
        holder: JsExpression<'a>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let held = &bound.trait_ref.self_ty;
        let index = bound.trait_ref.types().next()?;
        // A map is looked up by the value of a key borrowed where it lies.
        let position = self.looked_up(self.js.ident(RecordParameter::Right.as_str()), index);
        let location = self.js.ident(&self.location_param().name);
        if matches!(held, Type::Str | Type::Std(StdType::String, _)) {
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Str, "placedSliceRange"),
                [
                    self.lent_text(held, holder),
                    self.runtime_index(position, index),
                    location,
                ],
            ));
        }
        let layout = self.lent_layout(bound, span)?;
        if let Some(kind) = CollectionKind::of(held) {
            let (lays_out, operands) = self.laid_out_collection(kind, layout)?;
            let laid = self.js.call(
                lays_out,
                std::iter::once(self.read_holder(holder)).chain(operands),
            );
            let mut handed = vec![laid, position];
            handed.extend(self.lookup_records(kind, bound, index, span)?);
            handed.push(location);
            return Some(self.js.call(
                self.runtime_member(collection_namespace(kind), "indexPlaced"),
                handed,
            ));
        }
        let ElementLayout::Row { size, align } = layout else {
            return None;
        };
        let values = self.read_holder(holder);
        // What the `SliceIndex` of an index generic code is handed lends of the row, by place.
        if matches!(index, Type::Parameter(_) | Type::Projection { .. }) {
            let indexing = slice_index_proof(std::slice::from_ref(bound))?;
            let ElementLayout::Row {
                size: row_size,
                align: row_align,
            } = self.lent_layout(bound, span)?
            else {
                return None;
            };
            let row = self.placing_call("placedRow", [values, row_size, row_align]);
            let reached = self.slice_index_call(
                TraitMethod::IndexMut,
                indexing,
                vec![row, position, location],
                span,
            );
            return Some(self.placing_call("indexedLent", [reached, size, align]));
        }
        if *index == Type::Int(IntType::Usize) {
            let element = |values| {
                self.js.call(
                    self.runtime_member(RuntimeValue::Vec, VecMethod::IndexMut.as_str()),
                    [values, self.runtime_index(position, index), location],
                )
            };
            return Some(if matches!(held, Type::Array { .. }) {
                element(self.placing_call("arrayRow", [values, size, align]))
            } else {
                self.placing_call("laidOutElement", [element(values), size, align])
            });
        }
        let sliced = Type::Reference {
            mutable: false,
            pointee: Ty::new(Type::Slice(Ty::new(row_element(held)?.clone()))),
        };
        let sliced = self.js.call(
            self.index_function(held, &sliced)?,
            [values, self.runtime_index(position, index), location],
        );
        Some(self.placing_call("placedSlice", [sliced, size, align]))
    }

    /// `key`, of type `index`, as a map is looked up by it: the value of a reference that keeps its
    /// place.
    pub(crate) fn looked_up(&self, key: JsExpression<'a>, index: &Type) -> JsExpression<'a> {
        if self.addressed_reference(index) {
            self.js.call(self.runtime(RuntimeValue::Deref), [key])
        } else {
            key
        }
    }

    /// The records a map is looked up by, in the order its runtime takes them.
    fn lookup_records(
        &self,
        kind: CollectionKind,
        bound: &Proof,
        index: &Type,
        span: SpanId,
    ) -> Option<Vec<JsExpression<'a>>> {
        let Type::Std(_, parts) = &bound.trait_ref.self_ty else {
            return None;
        };
        let key = parts.first()?;
        let looked_up = index.peel_references();
        let borrow = (StdTrait::View(ViewTrait::Borrow), key);
        let wanted = match kind {
            CollectionKind::VecDeque => Vec::new(),
            CollectionKind::HashMap => vec![
                borrow,
                (StdTrait::Hash, looked_up),
                (StdTrait::PartialEq, looked_up),
                (StdTrait::BuildHasher, parts.get(2)?),
            ],
            CollectionKind::BTreeMap => vec![borrow, (StdTrait::Ord, looked_up)],
            CollectionKind::HashSet
            | CollectionKind::BTreeSet
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList => return None,
        };
        wanted
            .into_iter()
            .map(|(wanted, ty)| self.trait_record(nested_standard(bound, wanted, ty)?, span))
            .collect()
    }

    /// Text as what a placed call of the runtime's takes: a string held as text, and a `str`, by the
    /// `Ref` generic code keeps of it.
    fn lent_text(&self, held: &Type, holder: JsExpression<'a>) -> JsExpression<'a> {
        if matches!(held, Type::Std(StdType::String, _)) && self.holds_string_objects() {
            holder
        } else {
            self.placing_call("kept", [holder])
        }
    }

    /// The `Ref` of what `holder`, a `Cow` of `borrowed`, lends. Until the crate holds its borrow by
    /// its place, that is noted as one it must.
    fn lent_cow(
        &self,
        bound: &Proof,
        borrowed: &Type,
        holder: JsExpression<'a>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        if !matches!(borrowed, Type::Slice(_)) && !self.addressed_pointee(borrowed) {
            self.addresses
                .borrow_mut()
                .through(borrowed.clone(), borrowed.clone());
            return None;
        }
        let cow = self.read_holder(holder);
        if *borrowed == Type::Str {
            return Some(self.placing_call("cowText", [cow]));
        }
        match self.lent_layout(bound, span)? {
            ElementLayout::Row { size, align } => {
                Some(self.placing_call("cowSlice", [cow, size, align]))
            }
            ElementLayout::Payloads { first, .. } => {
                let holder = self.js.ident(RecordParameter::Value.as_str());
                Some(self.placing_call("cowLent", [cow, holder, first]))
            }
            ElementLayout::Entries { .. } | ElementLayout::Nodes { .. } => None,
        }
    }

    /// The `Ref` of what `holder` dereferences to or is viewed as.
    fn lent_view(
        &self,
        bound: &Proof,
        lending: StdTrait,
        holder: JsExpression<'a>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let held = &bound.trait_ref.self_ty;
        let viewed = bound
            .trait_ref
            .types()
            .next()
            .filter(|_| lending != StdTrait::Deref);
        if viewed == Some(held) {
            return Some(self.placing_call("kept", [holder]));
        }
        match held {
            // What a reference refers to is what it is, where the reference keeps that.
            Type::Reference { pointee, .. } if viewed.is_none_or(|viewed| *viewed == **pointee) => {
                Some(self.placing_call("referredLent", [holder]))
            }
            Type::Reference { .. } => {
                let inner = bound
                    .nested
                    .iter()
                    .find(|nested| nested.trait_ref.trait_id == bound.trait_ref.trait_id)?;
                let member = LentMember::of(lending)?;
                let record = self.trait_record(inner, span)?;
                let lends = self.placing_call("lentBy", [self.js.member(record, member.as_str())]);
                Some(
                    self.js
                        .call(lends, [self.placing_call("referredLent", [holder])]),
                )
            }
            Type::Std(StdType::String, _) if viewed.is_none_or(|viewed| *viewed == Type::Str) => {
                Some(self.js.call(
                    self.runtime_member(RuntimeValue::Str, "placedText"),
                    [self.lent_text(held, holder)],
                ))
            }
            Type::Std(StdType::Vec, _) | Type::Array { .. }
                if viewed.is_none_or(|viewed| matches!(viewed, Type::Slice(_))) =>
            {
                let ElementLayout::Row { size, align } = self.lent_layout(bound, span)? else {
                    return None;
                };
                let member = if matches!(held, Type::Array { .. }) {
                    "arrayLent"
                } else {
                    "placedSlice"
                };
                let values = self.read_holder(holder);
                Some(self.placing_call(member, [values, size, align]))
            }
            Type::Std(StdType::Box, parts)
                if viewed.is_none_or(|viewed| parts.first() == Some(viewed)) =>
            {
                self.celled_box_type(held)
                    .then(|| self.placing_call("boxLent", [holder]))
            }
            Type::Std(StdType::Rc, parts)
                if viewed.is_none_or(|viewed| parts.first() == Some(viewed)) =>
            {
                Some(self.placing_call("countedLent", [self.read_holder(holder)]))
            }
            Type::Std(
                StdType::Ref
                | StdType::RefMut
                | StdType::MutexGuard
                | StdType::RwLockReadGuard
                | StdType::RwLockWriteGuard
                | StdType::PeekMut,
                _,
            ) => Some(self.placing_call("guarded", [self.read_guard(holder)])),
            Type::Std(StdType::ManuallyDrop, _) => Some(self.placing_call("kept", [holder])),
            Type::Std(StdType::Cow, parts)
                if viewed.is_none_or(|viewed| parts.first() == Some(viewed)) =>
            {
                self.lent_cow(bound, parts.first()?, holder, span)
            }
            Type::Std(StdType::LazyCell | StdType::LazyLock, _) => {
                let ElementLayout::Payloads { first, .. } = self.lent_layout(bound, span)? else {
                    return None;
                };
                Some(self.placing_call("lazyLent", [self.read_holder(holder), first]))
            }
            // The one field of the wrapper lies where it does.
            Type::Std(StdType::AssertUnwindSafe, _) => {
                let field = self.shared_target(
                    held,
                    self.read_holder(self.js.ident(RecordParameter::Value.as_str())),
                )?;
                Some(self.placing_call("firstPart", [field, holder]))
            }
            _ => None,
        }
    }
}
