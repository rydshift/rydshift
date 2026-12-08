//! The glue of the standard library's types: a collection's, an option's, a range's or a box's is
//! what it holds; a pointer's, a borrow's or a guard's gives back what it holds; an iterator's is
//! what it still holds of what it owns, and a map's vacant entry's its key.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

mod held;

use super::{Glue, drop_each};
use crate::SwiftCodegen;
use crate::swift::{Expression, Literal, Statement};
use crate::types::runtime_future_output;
use held::Held;

impl SwiftCodegen<'_> {
    /// What dropping a value of `std_type` of `arguments` runs.
    pub(super) fn std_glue(
        &self,
        std_type: StdType,
        arguments: &[Type],
        visiting: &mut Vec<Type>,
    ) -> Glue {
        match Held::of(std_type) {
            Held::Elements
            | Held::Ring
            | Held::Heap
            | Held::Tree
            | Held::Wrapped
            | Held::Variants(_)
            | Held::Span(_)
            | Held::Fields(_)
            | Held::Ready
            | Held::Payload
            | Held::Cases
            | Held::Pinned
            | Held::Contents
            | Held::Once
            | Held::Lazy
            | Held::Table
            | Held::Poisoned
            | Held::TryLocked => self.parts_glue(arguments, visiting),
            // A slice itself is borrowed and has no glue. A boxed slice owns its elements.
            Held::Boxed => self.owned_glue(arguments, visiting),
            Held::Channel => Glue::Runs.and(self.parts_glue(arguments, visiting)),
            // An `Rc` of a slice owns its elements as a box of one does.
            Held::Counted | Held::Weak => Glue::Runs.and(self.owned_glue(arguments, visiting)),
            Held::Guard | Held::Joined | Held::Flushes(_) => {
                Glue::Runs.and(self.parts_glue(arguments, visiting))
            }
            Held::Sifting => Glue::Runs,
            Held::IoError | Held::Closes | Held::Spliced => Glue::Runs,
            Held::Pattern => self.parts_glue(arguments, visiting),
            Held::Suspended => self.parts_glue(arguments.get(1..).unwrap_or_default(), visiting),
            // Every runtime iterator has a `drop` operation. Adapter closures and iterators made
            // through witnesses are not always present in the IR type's arguments.
            Held::Iterated | Held::Made => Glue::Runs,
            Held::VacantKey | Held::TreeKey => {
                self.parts_glue(arguments.get(..1).unwrap_or_default(), visiting)
            }
            // Its arguments are what it borrows, then what owns one.
            Held::Owned => self.parts_glue(arguments.get(1..2).unwrap_or_default(), visiting),
            Held::Kept | Held::Borrowed => Glue::Nothing,
        }
    }

    /// What drops `value`, of `ty`, a `std_type` of `arguments` with glue.
    pub(super) fn std_drop(
        &self,
        ty: &Type,
        std_type: StdType,
        arguments: &[Type],
        value: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let first = arguments.first();
        let dropped = |value: Expression| {
            vec![Statement::Expression(
                value.member("drop").call(Vec::new()).tried(),
            )]
        };
        Some(match Held::of(std_type) {
            Held::Elements | Held::Ring => match first {
                Some(element) => self.drop_all(element, value.member("elements"), span)?,
                None => Vec::new(),
            },
            Held::Heap => match first {
                Some(element) => self.drop_all(element, value.member("values"), span)?,
                None => Vec::new(),
            },
            Held::Tree | Held::TreeKey => dropped(value),
            Held::Wrapped => match first {
                Some(wrapped) if std_type == StdType::AssertUnwindSafe => {
                    let held = self.asserted_field(
                        value,
                        &Type::Std(StdType::AssertUnwindSafe, Tys::new(vec![wrapped.clone()])),
                    );
                    self.drop_value(wrapped, held, span)?
                }
                Some(wrapped) => self.drop_value(wrapped, value.member("_0"), span)?,
                None => Vec::new(),
            },
            Held::Variants(cases) => match first {
                Some(end) => {
                    let mut drops = Vec::new();
                    for case in cases {
                        drops.push(Statement::IfCase {
                            case: (*case).to_owned(),
                            bindings: vec![Some("payload".to_owned())],
                            value: value.clone(),
                            then: self.drop_value(end, Expression::name("payload"), span)?,
                        });
                    }
                    drops
                }
                None => Vec::new(),
            },
            Held::Span(ends) => match first {
                Some(end) => {
                    let mut drops = Vec::new();
                    for field in ends {
                        drops.push(self.drop_value(end, value.clone().member(field), span)?);
                    }
                    drop_each(drops)
                }
                None => Vec::new(),
            },
            Held::Fields(fields) => {
                let mut drops = Vec::new();
                for (field, held) in fields.iter().zip(arguments) {
                    drops.push(self.drop_value(held, value.clone().member(field), span)?);
                }
                drop_each(drops)
            }
            // What is buffered flushed through the writer, then the writer dropped.
            Held::Flushes(path) => {
                let writer = path
                    .iter()
                    .fold(value.clone(), |held, field| held.member(field));
                let mut drops = vec![Statement::Expression(
                    value.member("flushOnDrop").call(Vec::new()).tried(),
                )];
                if let Some(inner) = first {
                    drops.extend(self.drop_value(inner, writer, span)?);
                }
                drops
            }
            Held::Ready => match first {
                Some(payload) => vec![Statement::IfCase {
                    case: "ready".to_owned(),
                    bindings: vec![Some("payload".to_owned())],
                    value,
                    then: self.drop_value(payload, Expression::name("payload"), span)?,
                }],
                None => Vec::new(),
            },
            Held::Owned => match arguments.get(1) {
                Some(owned) => vec![Statement::IfCase {
                    case: "Owned".to_owned(),
                    bindings: vec![Some("payload".to_owned())],
                    value,
                    then: self.drop_value(owned, Expression::name("payload"), span)?,
                }],
                None => Vec::new(),
            },
            Held::Payload => match first {
                Some(payload) => vec![Statement::IfCase {
                    case: "some".to_owned(),
                    bindings: vec![Some("payload".to_owned())],
                    value,
                    then: self.drop_value(payload, Expression::name("payload"), span)?,
                }],
                None => Vec::new(),
            },
            // Only the variants whose payload has glue are matched.
            Held::Cases => {
                let mut drops = Vec::new();
                for (case, part) in ["ok", "err"].into_iter().zip(arguments) {
                    let dropped = self.drop_value(part, Expression::name("payload"), span)?;
                    if dropped.is_empty() {
                        continue;
                    }
                    drops.push(Statement::IfCase {
                        case: case.to_owned(),
                        bindings: vec![Some("payload".to_owned())],
                        value: value.clone(),
                        then: dropped,
                    });
                }
                drops
            }
            // A box of a function is the function's `Owning`.
            Held::Boxed if first.is_some_and(|held| self.callable_signature(held).is_some()) => {
                dropped(value)
            }
            // A boxed slice owns every element in its view.
            Held::Boxed if let Some(Type::Slice(element)) = first => {
                self.drop_all(element, value.member("value"), span)?
            }
            // What the box holds is dropped, and Swift frees the box once nothing holds it.
            Held::Boxed => match first {
                Some(held) => self.drop_value(held, value.member("value"), span)?,
                None => Vec::new(),
            },
            Held::Pinned => match first {
                Some(pinned) => self.drop_value(pinned, value, span)?,
                None => Vec::new(),
            },
            Held::Contents => self.cell_drop(first, value, span)?,
            Held::Once => match first {
                Some(held) if self.has_glue(held, span)? => vec![Statement::Expression(
                    value
                        .member("drop")
                        .call(vec![self.dropping_closure(held, span)?])
                        .tried(),
                )],
                Some(_) | None => Vec::new(),
            },
            Held::Lazy => {
                let dropping = match first {
                    Some(held) if self.has_glue(held, span)? => {
                        self.dropping_closure(held, span)?
                    }
                    Some(_) | None => Expression::Literal(Literal::Nil),
                };
                vec![Statement::Expression(
                    value.member("drop").call(vec![dropping]).tried(),
                )]
            }
            Held::Table => self.table_drop(arguments, value, span)?,
            Held::Poisoned => self.poison_drop(first, value, span)?,
            Held::TryLocked => self.try_lock_drop(arguments, value, span)?,
            Held::Counted => self.rc_drop(first, value, span)?,
            Held::Weak => vec![Statement::Expression(
                value.member("release").call(Vec::new()),
            )],
            Held::Guard | Held::Joined => {
                vec![Statement::Expression(value.member("drop").call(Vec::new()))]
            }
            Held::Channel | Held::Sifting | Held::IoError | Held::Closes => dropped(value),
            // A future suspended unwinds its body from where it stopped.
            Held::Suspended if runtime_future_output(ty).is_some() => dropped(value),
            Held::Iterated | Held::Made | Held::Spliced | Held::Pattern => dropped(value),
            Held::VacantKey => match first {
                Some(key) => vec![Statement::Expression(
                    value
                        .member("drop")
                        .call(vec![self.dropping_closure(key, span)?])
                        .tried(),
                )],
                None => Vec::new(),
            },
            Held::Suspended | Held::Kept | Held::Borrowed => {
                return self.no_glue(span);
            }
        })
    }
}
