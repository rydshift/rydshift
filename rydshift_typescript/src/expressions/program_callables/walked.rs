//! Where in a value the mutable references generic code makes are, and the parts of a value that
//! hold them turned.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::crossing::CrossingMethod;
use super::super::super::runtime::dynamic::ClosureMethod;
use super::fields::Direction;
use super::{Origin, Turning, held_by, shared, transparent};

impl<'a> TsCodegen<'_, 'a> {
    /// Whether `actual`, which is declared as `declared`, is a mutable reference to an object
    /// that may be a reference object instead.
    fn turned_reference(&self, declared: &Type, actual: &Type, origin: Origin) -> bool {
        let open =
            origin == Origin::Unknown || is_open(declared) || self.generic_reference(declared);
        open && self.object_reference(actual)
    }

    /// `declared` and `origin` as they say what `actual` holds: where the declared type is a type
    /// parameter, what it stands for may hold any.
    pub(super) fn opened<'ty>(
        declared: &'ty Type,
        actual: &'ty Type,
        origin: Origin,
    ) -> (&'ty Type, Origin) {
        if is_open(declared) {
            (actual, Origin::Unknown)
        } else {
            (declared, origin)
        }
    }

    /// The same of what a conversion turns, which a type parameter generic code takes as a
    /// function says by itself.
    pub(super) fn opened_for<'ty, 'c>(
        declared: &'ty Type,
        actual: &'ty Type,
        turning: Turning<'c>,
    ) -> (&'ty Type, Turning<'c>) {
        match turning {
            Turning::Callables(_) => (declared, turning),
            Turning::References(origin) => {
                let (declared, origin) = Self::opened(declared, actual, origin);
                (declared, Turning::References(origin))
            }
        }
    }

    /// Whether `actual`, which is declared as `declared`, holds a mutable reference generic code
    /// may have made.
    pub(super) fn holds_references(
        &self,
        declared: &Type,
        actual: &Type,
        origin: Origin,
        within: &mut Vec<Type>,
    ) -> bool {
        let (declared, origin) = Self::opened(declared, actual, origin);
        let flags = declared.flags();
        if origin == Origin::Declared && !flags.has_type_param() && !flags.has_projection() {
            return false;
        }
        if self.turned_reference(declared, actual, origin) {
            return true;
        }
        let turning = Turning::References(origin);
        let mut holds =
            |held: &Type, made: &Type| self.holds_turned_within(held, made, turning, within);
        match (declared, actual) {
            (Type::Reference { pointee: held, .. }, Type::Reference { pointee: made, .. })
            | (Type::Slice(held), Type::Slice(made))
            | (Type::Array { element: held, .. }, Type::Array { element: made, .. }) => {
                holds(held, made)
            }
            (Type::Tuple(held), Type::Tuple(made)) => {
                held.iter().zip(made).any(|(held, made)| holds(held, made))
            }
            // What a future gives is turned where it is polled.
            (
                Type::Std(
                    StdType::PhantomData
                    | StdType::BuildHasherDefault
                    | StdType::Discriminant
                    | StdType::Future,
                    _,
                ),
                _,
            ) => false,
            (Type::Std(declared_std, held), Type::Std(actual_std, made)) => {
                if declared_std != actual_std {
                    return false;
                }
                match iterated(declared, actual) {
                    Some((held, made)) => holds(&held, &made),
                    None => held.iter().zip(made).any(|(held, made)| holds(held, made)),
                }
            }
            _ => self.adt_holds_turned(declared, actual, turning, within),
        }
    }

    /// Whether what turns `actual` makes nothing but the value again: a reference, alone or in an
    /// option, a result or a tuple.
    pub(super) fn turned_by_value(&self, declared: &Type, actual: &Type, origin: Origin) -> bool {
        if !self.holds_turned(declared, actual, Turning::References(origin)) {
            return true;
        }
        let (declared, origin) = Self::opened(declared, actual, origin);
        let by_value = |held: &Type, made: &Type| self.turned_by_value(held, made, origin);
        if let (Type::Reference { pointee: held, .. }, Type::Reference { pointee: made, .. }) =
            (declared, actual)
        {
            return by_value(held, made);
        }
        if let Some((held, made)) = transparent(declared, actual)
            .or_else(|| held_by(declared, actual, StdType::Option))
            .or_else(|| shared::variant_parts(declared, actual))
        {
            return by_value(held, made);
        }
        if let Some((held, made)) = shared::result_parts(declared, actual) {
            return held
                .iter()
                .zip(made)
                .all(|(held, made)| by_value(held, made));
        }
        if let (Type::Tuple(held), Type::Tuple(made)) = (declared, actual) {
            return held
                .iter()
                .zip(made)
                .all(|(held, made)| by_value(held, made));
        }
        false
    }

    /// `value`, of `actual` and holding a reference to turn, where what holds it is a reference, a
    /// tuple or an iterator; nothing where it is what every conversion walks alike.
    pub(super) fn turned_reference_holder(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        actual: &Type,
        origin: Origin,
        span: SpanId,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        let js = &self.js;
        let turning = Turning::References(origin);
        if let (
            Type::Reference { pointee: held, .. },
            Type::Reference {
                mutable,
                pointee: made,
            },
        ) = (declared, actual)
        {
            let (held, inner) = Self::opened(held, made, origin);
            let value = if self.turned_reference(declared, actual, origin) {
                // A guard has the shape of a reference object, and is no place.
                js.call_typed(
                    self.runtime(RuntimeValue::DerefPlace),
                    vec![self.compile_type(actual)],
                    [value],
                )
            } else {
                value
            };
            if !self.holds_turned(held, made, Turning::References(inner)) {
                return Ok(value);
            }
            if *mutable && self.reference_is_boxed(made) {
                let mapping = self.direction_mapping(
                    held,
                    made,
                    Turning::References(inner),
                    Direction::GivenBack,
                    span,
                );
                return Ok(js.call(self.runtime(RuntimeValue::MappedRef), [value, mapping]));
            }
            return Ok(self.turned_where_held(value, (held, made), actual, inner, span));
        }
        if let (Type::Tuple(held), Type::Tuple(made)) = (declared, actual) {
            let parts = held.iter().zip(made).map(|(held, made)| {
                if self.holds_turned(held, made, turning) {
                    self.direction_mapping(held, made, turning, Direction::GivenBack, span)
                } else {
                    self.runtime_member(
                        RuntimeValue::IntegerCrossing,
                        CrossingMethod::Same.as_str(),
                    )
                }
            });
            let method = match made.len() {
                2 => CrossingMethod::Pair,
                3 => CrossingMethod::Triple,
                _ => CrossingMethod::Tuple,
            };
            return Ok(js.call(
                self.runtime_member(RuntimeValue::IntegerCrossing, method.as_str()),
                std::iter::once(value).chain(parts).collect::<Vec<_>>(),
            ));
        }
        if let Some((held, made)) = iterated(declared, actual) {
            // A slice's own iterator gives back what is left of the slice, so it stays one.
            if matches!(actual, Type::Std(StdType::SliceIterMut, _)) {
                let mapping =
                    self.direction_mapping(&held, &made, turning, Direction::GivenBack, span);
                return Ok(js.call(
                    self.runtime_member(
                        RuntimeValue::Closure,
                        ClosureMethod::MapRemaining.as_str(),
                    ),
                    [value, mapping],
                ));
            }
            return Ok(self.iterated_callables(
                value,
                (&held, &made),
                actual,
                turning,
                Direction::GivenBack,
                span,
            ));
        }
        Err(value)
    }

    /// `value`, a borrow of type `borrow` of an object, with what the object holds turned where it
    /// holds it. What is no object of its own is read and never changed through a shared borrow,
    /// and is the value turned.
    pub(super) fn turned_where_held(
        &self,
        value: JsExpression<'a>,
        (held, made): (&Type, &Type),
        borrow: &Type,
        origin: Origin,
        span: SpanId,
    ) -> JsExpression<'a> {
        if self.turned_by_value(held, made, origin) || !held_in_place(made) {
            return self.turned_references(value, held, made, origin, span);
        }
        let given = self.spill("given", value, borrow);
        for statement in self.converted_in_place(
            &given,
            held,
            made,
            Turning::References(origin),
            Direction::GivenBack,
            span,
        ) {
            self.push(statement);
        }
        self.js.ident(&given)
    }
}

/// Whether what `ty` is is only known to the code that calls the one declaring it.
const fn is_open(ty: &Type) -> bool {
    matches!(ty, Type::Parameter(_) | Type::Projection { .. })
}

/// Whether a value of type `ty` is an object of its own, whose parts a borrow of it changes.
fn held_in_place(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Std(StdType::Vec, _)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Tuple(_)
            | Type::Adt(..)
    )
}

/// What the iterators `declared` and `actual` both are yield, each way.
fn iterated(declared: &Type, actual: &Type) -> Option<(Type, Type)> {
    Some((yielded(declared)?, yielded(actual)?))
}

fn yielded(ty: &Type) -> Option<Type> {
    let Type::Std(iterator, arguments) = ty else {
        return None;
    };
    let shared = |pointee: &Type| Type::Reference {
        mutable: false,
        pointee: Ty::new(pointee.clone()),
    };
    match iterator {
        StdType::SliceIterMut => Some(Type::Reference {
            mutable: true,
            pointee: Ty::new(arguments.first()?.clone()),
        }),
        StdType::SliceIter | StdType::MapKeys => Some(shared(arguments.first()?)),
        StdType::MapValues => Some(shared(arguments.get(1)?)),
        StdType::OptionIter | StdType::MapIntoKeys => arguments.first().cloned(),
        StdType::MapIntoValues => arguments.get(1).cloned(),
        StdType::HashMapIntoIter => Some(Type::Tuple(arguments.clone())),
        StdType::HashMapIter | StdType::BTreeMapRange => Some(Type::Tuple(
            [shared(arguments.first()?), shared(arguments.get(1)?)]
                .into_iter()
                .collect(),
        )),
        StdType::Iterator | StdType::Iterated(_) | StdType::Peekable | StdType::VecSplice => {
            ty.iterator_item().cloned()
        }
        _ => None,
    }
}
