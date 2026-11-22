//! Where the values of the program's type are in what a member of the record of another trait of
//! such a value gives, is lent, or hands the closures it is handed, as `heldRecord` reads it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::provided::ProvidedMethod;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::super::js::Js;
use super::super::super::names::value_case;
use super::super::super::runtime::iterator::IteratorRecordMethod;
use super::super::super::runtime::iterator_overrides::{IteratorOverride, OwnConsumer};

/// Where in a value of a type the values of the program's type are, which `heldRecord` makes the
/// function of: the value itself, inside an `Option`, a `Result`, an array, a vector or a slice, or
/// a tuple, a box and a reference being the value they hold.
#[derive(Clone)]
pub(super) enum HeldShape {
    Held,
    Some(Box<HeldShape>),
    /// What a `ControlFlow` goes on with.
    Continued(Box<HeldShape>),
    /// Each item of an iterator or an iterable generic code hands.
    Items(Box<HeldShape>),
    Result(Option<Box<HeldShape>>, Option<Box<HeldShape>>),
    Each(Box<HeldShape>),
    Parts(Vec<Option<HeldShape>>),
}

impl HeldShape {
    /// Where in a value of `ty` the values `is_held` says are of the program's type are, where it
    /// holds any.
    pub(super) fn of(ty: &Type, is_held: &dyn Fn(&Type) -> bool) -> Option<Self> {
        if is_held(ty) {
            return Some(Self::Held);
        }
        let boxed = |part: &Type| Self::of(part, is_held).map(Box::new);
        if let Type::Std(StdType::Option, parts) = ty {
            return Some(Self::Some(boxed(parts.first()?)?));
        }
        if let Type::Std(StdType::Result, parts) = ty {
            let ok = parts.first().and_then(boxed);
            let err = parts.get(1).and_then(boxed);
            return (ok.is_some() || err.is_some()).then_some(Self::Result(ok, err));
        }
        if let Type::Std(StdType::Vec, parts) = ty {
            return Some(Self::Each(boxed(parts.first()?)?));
        }
        // A box is the value it holds.
        if let Type::Std(StdType::Box, parts) = ty {
            return Self::of(parts.first()?, is_held);
        }
        if let Type::Array { element, .. } | Type::Slice(element) = ty {
            return Some(Self::Each(boxed(element)?));
        }
        if let Type::Reference { pointee, .. } = ty {
            return Self::of(pointee, is_held);
        }
        let Type::Tuple(parts) = ty else {
            return None;
        };
        let shapes: Vec<Option<Self>> = parts.iter().map(|part| Self::of(part, is_held)).collect();
        shapes
            .iter()
            .any(Option::is_some)
            .then_some(Self::Parts(shapes))
    }

    /// The shape as `heldRecord` reads it.
    pub(super) fn expression<'a>(&self, js: &Js<'a>) -> JsExpression<'a> {
        let either = |shape: &Option<Box<Self>>| {
            shape
                .as_deref()
                .map_or_else(|| js.null(), |shape| shape.expression(js))
        };
        match self {
            Self::Held => js.string("held"),
            Self::Some(inner) => js.object([("some".to_owned(), inner.expression(js))]),
            Self::Continued(inner) => js.object([("continued".to_owned(), inner.expression(js))]),
            Self::Items(inner) => js.object([("items".to_owned(), inner.expression(js))]),
            Self::Result(ok, err) => {
                js.object([("result".to_owned(), js.array([either(ok), either(err)]))])
            }
            Self::Each(inner) => js.object([("each".to_owned(), inner.expression(js))]),
            Self::Parts(parts) => js.object([(
                "parts".to_owned(),
                js.array(parts.iter().map(|part| {
                    part.as_ref()
                        .map_or_else(|| js.null(), |shape| shape.expression(js))
                })),
            )]),
        }
    }
}

/// How a closure handed to a member crosses: each argument the impl calls it with, and what it
/// gives back to the impl.
pub(super) struct CalledShape {
    pub(super) params: Vec<Option<HeldShape>>,
    pub(super) result: Option<HeldShape>,
}

impl CalledShape {
    fn expression<'a>(&self, js: &Js<'a>) -> JsExpression<'a> {
        let shape = |shape: &Option<HeldShape>| {
            shape
                .as_ref()
                .map_or_else(|| js.null(), |shape| shape.expression(js))
        };
        js.object([
            ("params".to_owned(), js.array(self.params.iter().map(shape))),
            ("result".to_owned(), shape(&self.result)),
        ])
    }
}

/// Where the members of a record give, are lent, and hand the closures they are handed values of
/// the program's type, by member.
#[derive(Default)]
pub(super) struct RecordShapes {
    pub(super) given: Vec<(String, HeldShape)>,
    pub(super) lent: Vec<(String, Vec<Option<HeldShape>>)>,
    pub(super) called: Vec<(String, Vec<Option<CalledShape>>)>,
}

impl RecordShapes {
    /// The three maps `heldRecord` takes after the remaker.
    pub(super) fn expressions<'a>(self, js: &Js<'a>) -> [JsExpression<'a>; 3] {
        let at_each = |shapes: Vec<Option<JsExpression<'a>>>| {
            js.array(
                shapes
                    .into_iter()
                    .map(|shape| shape.unwrap_or_else(|| js.null())),
            )
        };
        let given = js.object(
            self.given
                .into_iter()
                .map(|(member, shape)| (member, shape.expression(js))),
        );
        let lent = js.object(self.lent.into_iter().map(|(member, params)| {
            let params = params
                .iter()
                .map(|param| param.as_ref().map(|shape| shape.expression(js)))
                .collect();
            (member, at_each(params))
        }));
        let called = js.object(self.called.into_iter().map(|(member, params)| {
            let params = params
                .iter()
                .map(|param| param.as_ref().map(|shape| shape.expression(js)))
                .collect();
            (member, at_each(params))
        }));
        [given, lent, called]
    }

    /// The shapes of an iterator's record whose items are of `item`: each member that gives an
    /// item, of a double-ended one's `double_ended` members too, and each closure a member hands
    /// items to, by the record's member names, the iterator its first parameter.
    pub(super) fn iterator(item: &HeldShape, double_ended: bool) -> Self {
        let some = || HeldShape::Some(Box::new(item.clone()));
        let each = || CalledShape {
            params: vec![Some(item.clone())],
            result: None,
        };
        let folded = || CalledShape {
            params: vec![None, Some(item.clone())],
            result: None,
        };
        let pair = |result: Option<HeldShape>| CalledShape {
            params: vec![Some(item.clone()), Some(item.clone())],
            result,
        };
        let at = |position: usize, called: CalledShape| {
            let mut params: Vec<Option<CalledShape>> = (0..position).map(|_| None).collect();
            params.push(Some(called));
            params
        };
        let override_name = |method: IteratorOverride| method.as_str().to_owned();
        let consumer = |method: OwnConsumer| method.as_str().to_owned();
        let provided = |method: ProvidedMethod| value_case(method.rust_name());
        let mut given = vec![
            (IteratorRecordMethod::Next.as_str().to_owned(), some()),
            (override_name(IteratorOverride::Last), some()),
            (override_name(IteratorOverride::Nth), some()),
            (consumer(OwnConsumer::Find), some()),
            (consumer(OwnConsumer::Reduce), some()),
            (consumer(OwnConsumer::MaxBy), some()),
            (consumer(OwnConsumer::MinBy), some()),
            (
                override_name(IteratorOverride::TryFind),
                HeldShape::Continued(Box::new(some())),
            ),
            (
                override_name(IteratorOverride::TryReduce),
                HeldShape::Continued(Box::new(some())),
            ),
        ];
        let mut called = vec![
            (override_name(IteratorOverride::Fold), at(2, folded())),
            (override_name(IteratorOverride::TryFold), at(2, folded())),
            (override_name(IteratorOverride::TryForEach), at(1, each())),
            (override_name(IteratorOverride::TryFind), at(1, each())),
            (
                override_name(IteratorOverride::TryReduce),
                at(1, pair(Some(HeldShape::Continued(Box::new(item.clone()))))),
            ),
            (consumer(OwnConsumer::Any), at(1, each())),
            (consumer(OwnConsumer::All), at(1, each())),
            (consumer(OwnConsumer::Find), at(1, each())),
            (consumer(OwnConsumer::Position), at(1, each())),
            (consumer(OwnConsumer::ForEach), at(1, each())),
            (consumer(OwnConsumer::FindMap), at(1, each())),
            (
                consumer(OwnConsumer::Reduce),
                at(1, pair(Some(item.clone()))),
            ),
            (consumer(OwnConsumer::MaxBy), at(1, pair(None))),
            (consumer(OwnConsumer::MinBy), at(1, pair(None))),
        ];
        if double_ended {
            given.extend([
                (IteratorRecordMethod::NextBack.as_str().to_owned(), some()),
                (consumer(OwnConsumer::NthBack), some()),
                (consumer(OwnConsumer::Rfind), some()),
            ]);
            called.extend([
                (provided(ProvidedMethod::Rfold), at(2, folded())),
                (provided(ProvidedMethod::TryRfold), at(2, folded())),
                (consumer(OwnConsumer::Rfind), at(1, each())),
                (consumer(OwnConsumer::Rposition), at(1, each())),
            ]);
        }
        Self {
            given,
            lent: Vec::new(),
            called,
        }
    }
}
