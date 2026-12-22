//! The getters of slices, vectors and the standard library's collections where the crate reads the
//! addresses of references to what they give: each gives the `Ref` of where the element lies, by
//! the layout of the elements the driver gives at the call (`rydshift_ir::body::ElementLayout`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::body::ElementLayout;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::expressions::access::without_copy;
use super::super::runtime::RuntimeValue;
use super::super::runtime::option_result::OptionResultMethod;

/// Which parts of an entry a getter gives references to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Given {
    Keys,
    Values,
    Entries,
}

/// How the result of a placed getter holds the `Ref`s of objects it gives, which are mapped to
/// the objects, each placed where its `Ref` lies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ObjectsGiven {
    /// An option of one.
    One,
    /// An iterator of each.
    Each,
}

/// The placed getter of a collection's call: its member, and how what it gives holds objects.
pub(crate) struct PlacedGetter {
    member: &'static str,
    /// The part of `Ptr` each `Ref` it gives is given as, where that is not the `Ref`.
    given: Option<(ObjectsGiven, &'static str)>,
}

/// How a getter lends what it gives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lent {
    Shared,
    Mutable,
}

impl<'a> TsCodegen<'_, 'a> {
    /// Whether a getter that lends `element` gives the `Ref` of its place: where the crate reads
    /// the addresses of references to it.
    fn places_element(&self, element: &Type) -> bool {
        self.addressed_pointee(element)
    }

    /// Whether a getter that lends `part`, an object, places it where it lies: where the crate
    /// reads the addresses of references to it, which are otherwise where it alone lies.
    fn places_object(&self, part: &Type) -> bool {
        !matches!(part, Type::Unit | Type::TraitObject(_))
            && !self.held_by_value(part)
            && self.addressed.own().holds(part)
    }

    /// Whether the crate reads where an element of type `element` lies.
    pub(crate) fn places_item(&self, element: &Type) -> bool {
        self.places_element(element) || self.places_object(element)
    }

    /// The row of elements `value` is, the receiver of the getter at `span` of a slice, a vector
    /// or an array `receiver`, laid out as the driver gives where the crate reads the addresses of
    /// references to its elements, `element`. None where it does not, or where no layout is given.
    pub(crate) fn laid_out_row(
        &self,
        value: JsExpression<'a>,
        receiver: &Expression,
        element: &Type,
        span: SpanId,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        let row = self
            .places_element(element)
            .then(|| self.row_layout(span))
            .flatten();
        let Some([size, align]) = row else {
            return Err(self.placed_objects(value, receiver, element, span));
        };
        self.views_slice(&receiver.ty, element);
        let lying = self.array_lying(receiver);
        self.reaches_sliced(receiver, element, span);
        Ok(self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "laidOut"),
            [value, size, align].into_iter().chain(lying),
        ))
    }

    /// `value`, the receiver of the getter at `span` of a row of objects `element`, which gives
    /// each where it lies in the row, where the crate reads the addresses of references to them:
    /// an object is otherwise where it alone lies.
    fn placed_objects(
        &self,
        value: JsExpression<'a>,
        receiver: &Expression,
        element: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        if matches!(element, Type::Unit | Type::TraitObject(_)) || self.held_by_value(element) {
            return value;
        }
        let Some([size, align]) = self.row_layout(span) else {
            return value;
        };
        if !self.addressed.own().holds(element) {
            self.unplaced(element, span);
            return value;
        }
        self.views_slice(&receiver.ty, element);
        let lying = self.array_lying(receiver);
        self.reaches_sliced(receiver, element, span);
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "placedRow"),
            [value, size, align].into_iter().chain(lying),
        )
    }

    /// Where `receiver` borrows an array that is a part of something as the slice of its elements,
    /// they lie in it once references to its type keep where it lies, until which its elements, of
    /// type `element`, have no place at `span`.
    fn reaches_sliced(&self, receiver: &Expression, element: &Type, span: SpanId) {
        let ExpressionKind::Coerce {
            kind: CoercionKind::Unsize,
            operand,
        } = &without_copy(receiver).kind
        else {
            return;
        };
        let ExpressionKind::Borrow { place, .. } = &without_copy(operand).kind else {
            return;
        };
        let place = without_copy(place);
        if matches!(place.ty, Type::Array { .. })
            && !matches!(place.kind, ExpressionKind::Local(_))
            && self.array_lying(receiver).is_none()
            && !self.addressed.own().holds(&place.ty)
        {
            self.addresses
                .borrow_mut()
                .through(place.ty.clone(), element.clone());
            self.unplaced(element, span);
        }
    }

    /// Where the elements of `receiver` lie where it borrows an array, perhaps made a slice: in
    /// the array's own place, where the back end names it.
    pub(crate) fn array_lying(&self, receiver: &Expression) -> Option<JsExpression<'a>> {
        let receiver = if let ExpressionKind::Coerce {
            kind: CoercionKind::Unsize,
            operand,
        } = &without_copy(receiver).kind
        {
            without_copy(operand)
        } else {
            without_copy(receiver)
        };
        if let ExpressionKind::Borrow { place, .. } = &receiver.kind
            && matches!(place.ty, Type::Array { .. })
        {
            self.place_address(place, None)
        } else {
            None
        }
    }

    /// The member of the placed getter of `call` at `span`, with `values`, its operands, given as
    /// it takes them, where the collection's getter gives references the crate reads the
    /// addresses of. `parts` are the collection's type arguments.
    pub(crate) fn placed_collection_getter(
        &self,
        call: CollectionCall,
        parts: &[Type],
        values: &mut Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> Option<PlacedGetter> {
        let operation = call.operation;
        let (given, lent) = given_parts(call.kind, operation)?;
        let (key, value) = match call.kind {
            CollectionKind::HashMap | CollectionKind::BTreeMap => (parts.first(), parts.get(1)),
            CollectionKind::HashSet
            | CollectionKind::BTreeSet
            | CollectionKind::VecDeque
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList => (parts.first(), None),
        };
        let object = |part: Option<&Type>| part.is_some_and(|part| self.places_object(part));
        let placed = |part: Option<&Type>| {
            part.is_some_and(|part| self.places_element(part)) || object(part)
        };
        let places = match given {
            Given::Keys => placed(key),
            Given::Values => placed(value),
            Given::Entries => placed(key) || placed(value),
        };
        if !places {
            return None;
        }
        let layout = self.layout_at(span)?;
        let laid_out = self.laid_out_collection(call.kind, layout)?;
        let receiver = values.first_mut()?;
        let held = std::mem::replace(receiver, self.js.null());
        *receiver = self
            .js
            .call(laid_out.0, [held].into_iter().chain(laid_out.1));
        // An entry's key and value are each its place's `Ref` or the value, as its type holds it.
        if given == Given::Entries
            && matches!(
                call.kind,
                CollectionKind::HashMap | CollectionKind::BTreeMap
            )
        {
            let part = |part: Option<&Type>, lending: Lent| {
                let kept = match (lending, part) {
                    (Lent::Mutable, Some(part)) => self.reference_is_boxed(part),
                    (Lent::Shared, Some(part)) => self.places_element(part),
                    (Lent::Mutable | Lent::Shared, None) => false,
                };
                let member = if kept && lending == Lent::Shared && part.is_some_and(generic) {
                    "genericPart"
                } else if kept {
                    "keptPart"
                } else if object(part) {
                    "objectPart"
                } else {
                    "valuePart"
                };
                self.runtime_member(RuntimeValue::Ptr, member)
            };
            values.push(part(key, Lent::Shared));
            values.push(part(value, lent));
        }
        // An object is given as itself, and what may be one as generic code holds it.
        let part = match given {
            Given::Keys => key,
            Given::Values => value,
            Given::Entries => None,
        };
        let given_as = if object(part) {
            Some("objectPart")
        } else if lent == Lent::Shared && part.is_some_and(generic) {
            Some("genericPart")
        } else {
            None
        };
        Some(PlacedGetter {
            member: placed_member(call.kind, operation)?,
            // A heap's guard lends the object where it lies itself (`Ptr.guardedObject`).
            given: given_as
                .filter(|_| operation != CollectionOperation::PeekMut)
                .map(|part| (gives_one(operation), part)),
        })
    }

    /// The call of `placed`, a placed getter of a collection of `kind`, with `values`.
    pub(crate) fn placed_getter_call(
        &self,
        kind: CollectionKind,
        placed: PlacedGetter,
        values: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let given = self.js.call(
            self.runtime_member(collection_namespace(kind), placed.member),
            values,
        );
        match placed.given {
            None => given,
            Some((ObjectsGiven::One, part)) => self.js.call(
                self.runtime_member(RuntimeValue::Option, OptionResultMethod::Map.as_str()),
                [given, self.runtime_member(RuntimeValue::Ptr, part)],
            ),
            // An iterator of them is the same kind of iterator, of the objects.
            Some((ObjectsGiven::Each, part)) => {
                let parts = if part == "objectPart" {
                    "objectParts"
                } else {
                    "genericParts"
                };
                self.js
                    .call(self.runtime_member(RuntimeValue::Ptr, parts), [given])
            }
        }
    }

    /// The function that lays out a collection of `kind` as `layout` says, and what it takes after
    /// the collection.
    pub(crate) fn laid_out_collection(
        &self,
        kind: CollectionKind,
        layout: ElementLayout<JsExpression<'a>>,
    ) -> Option<(JsExpression<'a>, Vec<JsExpression<'a>>)> {
        let (namespace, member, operands) = self.collection_layout(kind, layout)?;
        Some((self.runtime_member(namespace, member), operands))
    }

    /// The layout of the entries of a map of `kind` as `layout` says, as its namespace takes it.
    pub(super) fn entry_layout(
        &self,
        kind: CollectionKind,
        layout: ElementLayout<JsExpression<'a>>,
    ) -> Option<(RuntimeValue, Vec<JsExpression<'a>>)> {
        self.collection_layout(kind, layout)
            .map(|(namespace, _, operands)| (namespace, operands))
    }

    /// The namespace of a collection of `kind`, its member that lays out one, and the layout it
    /// takes.
    fn collection_layout(
        &self,
        kind: CollectionKind,
        layout: ElementLayout<JsExpression<'a>>,
    ) -> Option<(RuntimeValue, &'static str, Vec<JsExpression<'a>>)> {
        Some(match (kind, layout) {
            (
                CollectionKind::HashMap,
                ElementLayout::Entries {
                    size,
                    align,
                    key,
                    value,
                },
            ) => (
                RuntimeValue::HashMap,
                "laidOutEntries",
                vec![size, align, key, value],
            ),
            (CollectionKind::HashSet, ElementLayout::Entries { size, align, .. }) => {
                (RuntimeValue::HashSet, "laidOutElements", vec![size, align])
            }
            (CollectionKind::VecDeque, ElementLayout::Row { size, align }) => {
                (RuntimeValue::VecDeque, "laidOutElements", vec![size, align])
            }
            (CollectionKind::BinaryHeap, ElementLayout::Row { size, align }) => (
                RuntimeValue::BinaryHeap,
                "laidOutElements",
                vec![size, align],
            ),
            (CollectionKind::LinkedList, ElementLayout::Payloads { size, first, .. }) => (
                RuntimeValue::LinkedList,
                "laidOutElements",
                vec![size, first],
            ),
            (
                CollectionKind::BTreeMap | CollectionKind::BTreeSet,
                ElementLayout::Nodes {
                    node,
                    key,
                    value,
                    keys,
                    values,
                },
            ) => {
                let layout = self.js.object([
                    ("node".to_owned(), node),
                    ("key".to_owned(), key),
                    ("value".to_owned(), value),
                    ("keys".to_owned(), keys),
                    ("values".to_owned(), values),
                ]);
                let (namespace, member) = if kind == CollectionKind::BTreeMap {
                    (RuntimeValue::BTreeMap, "laidOutNodes")
                } else {
                    (RuntimeValue::BTreeSet, "laidOutElements")
                };
                (namespace, member, vec![layout])
            }
            (
                CollectionKind::HashMap
                | CollectionKind::HashSet
                | CollectionKind::VecDeque
                | CollectionKind::BTreeMap
                | CollectionKind::BTreeSet
                | CollectionKind::BinaryHeap
                | CollectionKind::LinkedList,
                ElementLayout::Row { .. }
                | ElementLayout::Entries { .. }
                | ElementLayout::Nodes { .. }
                | ElementLayout::Payloads { .. },
            ) => return None,
        })
    }
}

/// What the getter `operation` of a collection of `kind` gives references to, and how it lends
/// them. None for anything else.
fn given_parts(kind: CollectionKind, operation: CollectionOperation) -> Option<(Given, Lent)> {
    let given = if matches!(
        operation,
        CollectionOperation::Get
            | CollectionOperation::Values
            | CollectionOperation::First
            | CollectionOperation::Last
            | CollectionOperation::Front
            | CollectionOperation::Back
            | CollectionOperation::Peek
    ) {
        (Given::Values, Lent::Shared)
    } else if matches!(
        operation,
        CollectionOperation::GetMut
            | CollectionOperation::ValuesMut
            | CollectionOperation::FrontMut
            | CollectionOperation::BackMut
            | CollectionOperation::PeekMut
    ) {
        (Given::Values, Lent::Mutable)
    } else if operation == CollectionOperation::Keys {
        (Given::Keys, Lent::Shared)
    } else if matches!(
        operation,
        CollectionOperation::Iter
            | CollectionOperation::FirstKeyValue
            | CollectionOperation::LastKeyValue
    ) {
        (Given::Entries, Lent::Shared)
    } else if operation == CollectionOperation::IterMut {
        (Given::Entries, Lent::Mutable)
    } else {
        return None;
    };
    // What a set or a sequence holds is in its keys' place, which each of its getters gives.
    if matches!(kind, CollectionKind::HashMap | CollectionKind::BTreeMap) {
        Some(given)
    } else {
        Some((Given::Keys, given.1))
    }
}

/// The namespace of a collection of `kind`.
pub(crate) fn collection_namespace(kind: CollectionKind) -> RuntimeValue {
    match kind {
        CollectionKind::HashMap => RuntimeValue::HashMap,
        CollectionKind::HashSet => RuntimeValue::HashSet,
        CollectionKind::BTreeMap => RuntimeValue::BTreeMap,
        CollectionKind::BTreeSet => RuntimeValue::BTreeSet,
        CollectionKind::VecDeque => RuntimeValue::VecDeque,
        CollectionKind::BinaryHeap => RuntimeValue::BinaryHeap,
        CollectionKind::LinkedList => RuntimeValue::LinkedList,
    }
}

/// How the placed getter `operation` gives what it gives: one, or each of an iterator.
fn gives_one(operation: CollectionOperation) -> ObjectsGiven {
    if matches!(
        operation,
        CollectionOperation::Get
            | CollectionOperation::GetMut
            | CollectionOperation::First
            | CollectionOperation::Last
            | CollectionOperation::Front
            | CollectionOperation::Back
            | CollectionOperation::FrontMut
            | CollectionOperation::BackMut
            | CollectionOperation::Peek
            | CollectionOperation::FirstKeyValue
            | CollectionOperation::LastKeyValue
    ) {
        ObjectsGiven::One
    } else {
        ObjectsGiven::Each
    }
}

/// The member of the placed getter `operation` of a collection of `kind`.
fn placed_member(kind: CollectionKind, operation: CollectionOperation) -> Option<&'static str> {
    let map = matches!(kind, CollectionKind::HashMap | CollectionKind::BTreeMap);
    let linked = matches!(kind, CollectionKind::VecDeque | CollectionKind::LinkedList);
    let member = if operation == CollectionOperation::Peek {
        "peekPlaced"
    } else if operation == CollectionOperation::PeekMut {
        "peekMutPlaced"
    } else if matches!(
        operation,
        CollectionOperation::Get | CollectionOperation::GetMut
    ) {
        "getPlaced"
    } else if matches!(
        operation,
        CollectionOperation::Iter | CollectionOperation::IterMut
    ) {
        "iterPlaced"
    } else if map && operation == CollectionOperation::Keys {
        "keysPlaced"
    } else if map
        && matches!(
            operation,
            CollectionOperation::Values | CollectionOperation::ValuesMut
        )
    {
        "valuesPlaced"
    } else if kind == CollectionKind::BTreeMap && operation == CollectionOperation::FirstKeyValue {
        "firstKeyValuePlaced"
    } else if kind == CollectionKind::BTreeMap && operation == CollectionOperation::LastKeyValue {
        "lastKeyValuePlaced"
    } else if kind == CollectionKind::BTreeSet && operation == CollectionOperation::First {
        "firstPlaced"
    } else if kind == CollectionKind::BTreeSet && operation == CollectionOperation::Last {
        "lastPlaced"
    } else if linked
        && matches!(
            operation,
            CollectionOperation::Front | CollectionOperation::FrontMut
        )
    {
        "frontPlaced"
    } else if linked
        && matches!(
            operation,
            CollectionOperation::Back | CollectionOperation::BackMut
        )
    {
        "backPlaced"
    } else {
        return None;
    };
    Some(member)
}

/// Whether `part` is of a type parameter, whose references generic code holds as an object where
/// what it is instantiated at is one.
fn generic(part: &Type) -> bool {
    matches!(part, Type::Parameter(_) | Type::Projection { .. })
}
