//! A pointer to what holds a value made one to what holds that value unsized: a trait object, a
//! function's object or a slice. Each shared pointer, cell, lock and buffered stream on the way is
//! a view of the one it was made of, which shares its counts, its borrows, its lock or its buffer,
//! and each struct is made again around what its last field holds (`structs.rs`). What is made of
//! the value itself is `leaves.rs`.

mod leaves;
mod structs;

use rydshift_ir::call::Proof;
use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::made::{ObjectImpl, Pointer, unpinned};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Cast, Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

/// What the value behind a pointer is made.
pub(crate) enum Unsizing<'made> {
    /// An object of a trait of the crate's or the standard library's, which drops the value where
    /// `owned` is its type.
    Object {
        implementation: ObjectImpl<'made>,
        owned: Option<&'made Type>,
    },
    /// A `dyn Iterator`, by the proofs of the iterator traits.
    Iterator(&'made [Proof]),
    /// A `dyn Future`, by the proof of `Future` and the layout of what it is made of.
    Future(&'made Proof, &'made SwiftExpression),
    Function(StdTrait),
    /// An object, as one of the supertrait `steps` lead to; `viewed` is the object past a view of
    /// the value as one of them.
    Supertrait {
        object: &'made TraitObject,
        steps: &'made [SupertraitStep],
        viewed: TraitObject,
    },
    /// An object of a trait with a function supertrait, as that function.
    Called,
    Slice,
}

/// A value on the way to the one that is unsized, and where it lies.
pub(super) struct Reached {
    /// What reads it, and writes it where the pointer does.
    read: SwiftExpression,
    /// The `MutRef` of its place, where a type of the runtime's holds it.
    place: Option<SwiftExpression>,
    /// Whether that place says where the value lies.
    lies: bool,
    pointer: Pointer,
    /// Whether what is made drops the value.
    owned: bool,
    source: Type,
    target: Type,
}

impl Reached {
    /// The value past each `ManuallyDrop`, which is never dropped, and each `UnsafeCell`, which
    /// Swift holds as what they hold.
    fn peeled(mut self) -> Self {
        loop {
            let (Type::Std(kind, held), Type::Std(made_kind, made)) = (&self.source, &self.target)
            else {
                return self;
            };
            if kind != made_kind || !matches!(kind, StdType::ManuallyDrop | StdType::UnsafeCell) {
                return self;
            }
            let (Some(source), Some(target)) = (held.first().cloned(), made.first().cloned())
            else {
                return self;
            };
            if *kind == StdType::ManuallyDrop {
                self.owned = false;
            }
            (self.source, self.target) = (source, target);
        }
    }

    /// Whether the value is the one that is unsized.
    fn is_unsized(&self) -> bool {
        matches!(
            self.target,
            Type::TraitObject(_) | Type::Slice(_) | Type::Function { .. }
        )
    }

    /// Whether what is made of the value is a value of Swift's that keeps a copy of what it was
    /// made of, so that a place that holds it makes it again each time it is read.
    fn is_copied(&self) -> bool {
        matches!(self.target, Type::Adt(..) | Type::Slice(_))
    }
}

/// What a runtime type that holds a value makes its view with.
#[derive(Clone, Copy)]
enum Holding {
    /// A shared pointer, whose value no other pointer sees changed.
    Counted,
    /// A borrow of a cell's value, which drops none of it.
    Borrowed,
    /// A cell or a lock.
    Celled,
}

impl Holding {
    fn of(kind: StdType) -> Option<Self> {
        [
            (StdType::Rc, Self::Counted),
            (StdType::Weak, Self::Counted),
            (StdType::Ref, Self::Borrowed),
            (StdType::RefMut, Self::Borrowed),
            (StdType::Cell, Self::Celled),
            (StdType::RefCell, Self::Celled),
            (StdType::Mutex, Self::Celled),
            (StdType::RwLock, Self::Celled),
        ]
        .into_iter()
        .find(|(held, _)| *held == kind)
        .map(|(_, holding)| holding)
    }
}

impl Lowering<'_, '_> {
    /// `value`, a pointer of `source`, as one of `target`, whose last pointee `unsizing` makes of
    /// the last of `source`'s.
    pub(crate) fn unsized_pointer(
        &mut self,
        value: SwiftExpression,
        (source, target): (&Type, &Type),
        unsizing: &Unsizing<'_>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (source, target) = (unpinned(source), unpinned(target));
        if let (Type::Std(StdType::Box, held), Type::Std(StdType::Box, made)) = (source, target) {
            let (Some(held), Some(made)) = (held.first(), made.first()) else {
                return self.not_unsized(span);
            };
            let value = self.spill_typed(value, source, span, out)?;
            let reached = Reached {
                read: value.member("value"),
                place: None,
                lies: false,
                pointer: Pointer::Mutable,
                owned: true,
                source: held.clone(),
                target: made.clone(),
            };
            let made = self.unsized_held(reached, unsizing, span, out)?;
            return Some(SwiftExpression::TypeName(self.ty(target, span)?).call(vec![made]));
        }
        if let (
            Type::Reference { mutable, pointee },
            Type::Reference {
                pointee: made_pointee,
                ..
            },
        ) = (source, target)
        {
            let value = self.spill_typed(value, source, span, out)?;
            let placed = *mutable && !mutable_reference_is_object(pointee);
            let reached = Reached {
                read: if placed {
                    value.clone().member("value")
                } else {
                    value.clone()
                },
                place: placed.then_some(value),
                lies: false,
                pointer: if *mutable {
                    Pointer::Mutable
                } else {
                    Pointer::Shared
                },
                owned: false,
                source: pointee.as_ref().clone(),
                target: made_pointee.as_ref().clone(),
            };
            if !*mutable || mutable_reference_is_object(made_pointee) {
                return self.unsized_held(reached, unsizing, span, out);
            }
            return self.unsized_place(reached, unsizing, span);
        }
        if let (
            Type::RawPointer { pointee, .. },
            Type::RawPointer {
                pointee: made_pointee,
                ..
            },
        ) = (source, target)
        {
            return self.unsized_raw(value, (pointee, made_pointee), unsizing, span);
        }
        let reached = Reached {
            read: value,
            place: None,
            lies: false,
            pointer: Pointer::Mutable,
            owned: true,
            source: source.clone(),
            target: target.clone(),
        };
        self.unsized_held(reached, unsizing, span, out)
    }

    /// The value `reached` is, as one of its target's type.
    fn unsized_held(
        &mut self,
        reached: Reached,
        unsizing: &Unsizing<'_>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let reached = reached.peeled();
        if reached.is_unsized() {
            return self.unsized_value(reached, unsizing, span, out);
        }
        if matches!(reached.target, Type::Adt(..)) {
            return self.unsized_struct(reached, unsizing, span, out);
        }
        let Type::Std(kind, held) = &reached.source else {
            return match reached.source {
                Type::Reference { .. } | Type::RawPointer { .. } => {
                    let (source, target) = (reached.source, reached.target);
                    self.unsized_pointer(reached.read, (&source, &target), unsizing, span, out)
                }
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::Adt(..)
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Std(..) => self.not_unsized(span),
            };
        };
        let Type::Std(_, made) = &reached.target else {
            return self.not_unsized(span);
        };
        let (Some(held), Some(made)) = (held.first().cloned(), made.first().cloned()) else {
            return self.not_unsized(span);
        };
        if matches!(kind, StdType::Box | StdType::Pin) {
            let (source, target) = (reached.source, reached.target);
            return self.unsized_pointer(reached.read, (&source, &target), unsizing, span, out);
        }
        if let Some(holding) = Holding::of(*kind) {
            return self.unsized_holder(reached, holding, (held, made), unsizing, span);
        }
        let (held, made) = match kind {
            StdType::BufReader | StdType::BufWriter => (held, made),
            // It holds the buffered writer it writes through.
            StdType::LineWriter => {
                let buffered = |inner: Type| Type::Std(StdType::BufWriter, vec![inner].into());
                (buffered(held), buffered(made))
            }
            _ => return self.not_unsized(span),
        };
        let inner = Reached {
            read: reached.read.clone().member("inner"),
            place: None,
            lies: false,
            pointer: reached.pointer,
            owned: reached.owned,
            source: held,
            target: made,
        };
        let inner = self.unsized_held(inner, unsizing, span, out)?;
        Some(reached.read.member("around").call(vec![inner]))
    }

    /// The view of what `reached` is, a runtime type that holds a value of `held`, of that value
    /// as one of `made`.
    fn unsized_holder(
        &mut self,
        reached: Reached,
        holding: Holding,
        (held, made): (Type, Type),
        unsizing: &Unsizing<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (making, copied) = self.unsized_making(
            |read, place| {
                Reached {
                    read,
                    place: Some(place),
                    lies: matches!(holding, Holding::Counted | Holding::Borrowed),
                    pointer: Pointer::Mutable,
                    owned: reached.owned && !matches!(holding, Holding::Borrowed),
                    source: held,
                    target: made,
                }
                .peeled()
            },
            !matches!(holding, Holding::Counted),
            unsizing,
            span,
        )?;
        let member = if copied { "viewed" } else { "unsized" };
        Some(reached.read.member(member).call(vec![making]))
    }

    /// The closure that makes what `reach` says of the `MutRef` of its place, and whether it makes
    /// a place, as it does where `places` and what is made keeps a copy of what it is made of.
    fn unsized_making(
        &mut self,
        reach: impl FnOnce(SwiftExpression, SwiftExpression) -> Reached,
        places: bool,
        unsizing: &Unsizing<'_>,
        span: SpanId,
    ) -> Option<(SwiftExpression, bool)> {
        let name = self.fresh("place");
        let place = SwiftExpression::Name(name.clone());
        let reached = reach(place.clone().member("value"), place);
        let copied = places && reached.is_copied();
        let held = Runtime::MutRef.ty(vec![self.ty(&reached.source, span)?]);
        let made_type = self.ty(&reached.target, span)?;
        let mut body = Vec::new();
        let (made, output) = if copied {
            (
                self.unsized_place(reached, unsizing, span)?,
                Runtime::MutRef.ty(vec![made_type]),
            )
        } else {
            (
                self.unsized_held(reached, unsizing, span, &mut body)?,
                made_type,
            )
        };
        body.push(Statement::Return(Some(made)));
        let making = SwiftExpression::Closure {
            params: vec![(name, held)],
            throws: None,
            output,
            body,
        };
        Some((making, copied))
    }

    /// `pointer`, a raw pointer to `pointee`, as one to `made`: null where it is.
    fn unsized_raw(
        &mut self,
        pointer: SwiftExpression,
        (pointee, made): (&rydshift_ir::types::Ty, &rydshift_ir::types::Ty),
        unsizing: &Unsizing<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let object = mutable_reference_is_object(pointee);
        // A pointer to an object of the runtime's is the object, and one to a slice its window.
        if mutable_reference_is_object(made) || matches!(**made, Type::Slice(_)) {
            let name = self.fresh("pointer");
            let reached = SwiftExpression::Name(name.clone());
            let mut body = Vec::new();
            let view = if matches!(**made, Type::Slice(_)) {
                self.mutable_slice(reached, pointee, span)?
            } else {
                let reached = Reached {
                    read: if object {
                        reached.clone()
                    } else {
                        reached.clone().member("value")
                    },
                    place: (!object).then_some(reached),
                    lies: !object,
                    pointer: Pointer::Mutable,
                    owned: true,
                    source: pointee.as_ref().clone(),
                    target: made.as_ref().clone(),
                };
                self.unsized_held(reached, unsizing, span, &mut body)?
            };
            body.push(Statement::Return(Some(view)));
            let making = SwiftExpression::Closure {
                params: vec![(name, self.module.pointer_target(pointee, Some(span))?)],
                throws: None,
                output: self.module.pointer_target(made, Some(span))?,
                body,
            };
            // A pointer made of a place may be its object, which only a cast makes the optional.
            let optional = SwiftExpression::Cast {
                value: Box::new(pointer),
                ty: self.module.raw_pointer_type(pointee, Some(span))?,
                cast: Cast::Up,
            };
            return Some(optional.member("map").call(vec![making]));
        }
        let (making, copied) = self.unsized_making(
            |read, place| {
                Reached {
                    read,
                    place: Some(place),
                    lies: true,
                    pointer: Pointer::Mutable,
                    owned: true,
                    source: pointee.as_ref().clone(),
                    target: made.as_ref().clone(),
                }
                .peeled()
            },
            true,
            unsizing,
            span,
        )?;
        let member = if copied { "viewed" } else { "unsized" };
        Some(Runtime::RawPointers.value().member(member).call_with(vec![
            Argument {
                label: object.then(|| "object".to_owned()),
                value: pointer,
            },
            Argument::unlabelled(making),
        ]))
    }

    /// Where the driver hands an unsizing through what rustc unsizes nothing through.
    fn not_unsized(&self, span: SpanId) -> Option<SwiftExpression> {
        self.module.error(
            span,
            "rydshift: a value unsized through what holds none of it in its last field",
        );
        None
    }
}
