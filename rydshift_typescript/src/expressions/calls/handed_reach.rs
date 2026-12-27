//! How what a call hands generic code is reached on the way to each pinned `Cow` it holds: what
//! the call owns or is lent by `&mut` is placed in place, a `&mut` made the caller's again as the
//! call ends (`Cow.lentMut`), and what other code may read while the call runs, behind a shared
//! reference or a pointer, is copied, or is a view of the cell or lock it is
//! (`borrow/kept-handed.ts`, `borrow/kept-handed-holders.ts`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::body::ElementLayout;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::{EntryVariant, StdType};
use rydshift_ir::types::{Ty, Type, Tys};

use super::given_walk::{Leaf, Reach, Walk};
use crate::RuntimeValue;
use crate::TsCodegen;

/// The holders of the standard library whose shared copy is a copy of the holder, its parts made
/// in the copy as they are made in place.
const COPIED: [StdType; 14] = [
    StdType::Reverse,
    StdType::AssertUnwindSafe,
    StdType::PoisonError,
    StdType::Range,
    StdType::RangeInclusive,
    StdType::RangeFrom,
    StdType::RangeTo,
    StdType::RangeToInclusive,
    StdType::Cursor,
    StdType::IoTake,
    StdType::IoChain,
    StdType::BufReader,
    StdType::BufWriter,
    StdType::IntoInnerError,
];

/// The guards that lend what they guard exclusively, by the member that makes it in place.
const EXCLUSIVE_GUARDS: [(StdType, &str); 4] = [
    (StdType::RefMut, "givenRefMut"),
    (StdType::MutexGuard, "givenMutexGuard"),
    (StdType::RwLockWriteGuard, "givenRwLockWriteGuard"),
    (StdType::PeekMut, "givenPeekMut"),
];

/// The holders a shared one of is a view or a copy of its own, by the member that makes it, and
/// whether it is handed what makes its value back, and what a borrow of it is lent.
const VIEWED: [(StdType, &str, Viewed); 15] = [
    (StdType::Cell, "handedCell", Viewed::Written),
    (StdType::RefCell, "handedRefCell", Viewed::Borrowed),
    (StdType::Mutex, "handedMutex", Viewed::Borrowed),
    (StdType::RwLock, "handedRwLock", Viewed::Borrowed),
    (StdType::OnceCell, "handedOnceCell", Viewed::Written),
    (StdType::OnceLock, "handedOnceCell", Viewed::Written),
    (StdType::LazyCell, "handedLazyCell", Viewed::Written),
    (StdType::LazyLock, "handedLazyCell", Viewed::Written),
    (StdType::TryLockError, "handedTryLockError", Viewed::Read),
    (StdType::LineWriter, "handedLineWriter", Viewed::Read),
    (StdType::VecDeque, "handedDeque", Viewed::Read),
    (StdType::BinaryHeap, "handedHeap", Viewed::Read),
    (StdType::LinkedList, "handedList", Viewed::Read),
    (StdType::BTreeSet, "handedBTreeSet", Viewed::Read),
    (StdType::HashSet, "handedHashSet", Viewed::Read),
];

/// The maps and entries of maps a shared one of is a copy of its own, by the member that makes it,
/// handed what makes a copy of each key and of each value.
const PAIRED: [(StdType, &str); 8] = [
    (StdType::BTreeMap, "handedBTreeMap"),
    (StdType::HashMap, "handedHashMap"),
    (StdType::HashEntry(EntryVariant::Entry), "handedEntry"),
    (StdType::HashEntry(EntryVariant::Occupied), "handedEntry"),
    (StdType::HashEntry(EntryVariant::Vacant), "handedEntry"),
    (StdType::BTreeEntry(EntryVariant::Entry), "handedBTreeEntry"),
    (
        StdType::BTreeEntry(EntryVariant::Occupied),
        "handedBTreeEntry",
    ),
    (
        StdType::BTreeEntry(EntryVariant::Vacant),
        "handedBTreeEntry",
    ),
];

/// What a view or a copy of a shared holder is handed besides what makes a copy of its value.
#[derive(Clone, Copy)]
enum Viewed {
    /// Nothing: no code writes it through a shared reference.
    Read,
    /// What makes a value written in it the caller's.
    Written,
    /// That, and what makes its value in place while a borrow, a lock or a write lends it.
    Borrowed,
}

/// The member that makes a vector, an array, a tuple or an iterator, `member` where it is made in
/// place, as `walk` reaches it: copied where it is shared.
pub(super) fn reached(member: &'static str, walk: Walk<'_>) -> &'static str {
    if walk.leaf != Leaf::Handed(Reach::Shared) {
        return member;
    }
    match member {
        "givenElements" => "handedElements",
        "givenParts" => "handedParts",
        "givenIterator" => "handedIterator",
        other => other,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, a `Cow` of `borrowed` the caller holds by value, as the leaf of `walk` makes it: a
    /// shell of a slice placed where its first element lies, in the rows the driver measured at
    /// the walk's operand, which generic code writes back where it reaches it exclusively, or the
    /// `Cow` placed in itself; anything else lies in itself.
    pub(super) fn handed_leaf(
        &self,
        value: JsExpression<'a>,
        (borrowed, owned): (&Type, &Type),
        walk: Walk<'_>,
    ) -> JsExpression<'a> {
        let Some((span, position)) = walk.site else {
            return value;
        };
        let Type::Slice(element) = borrowed else {
            return value;
        };
        let laid = self
            .body
            .get()
            .and_then(|body| body.nested_row(span, position, borrowed));
        let layout = laid.and_then(|laid| self.laid_elements(laid, span));
        let Some(ElementLayout::Row { size, align }) = layout else {
            return value;
        };
        match walk.leaf {
            Leaf::Handed(reach) => {
                let writes = self.js.bool(reach == Reach::Exclusive);
                self.placed_cow(
                    "handedShell",
                    (element, owned),
                    vec![value, size, align, writes],
                )
            }
            Leaf::Placed => {
                self.placed_cow("placedRowIn", (element, owned), vec![value, size, align])
            }
            Leaf::Given | Leaf::Plain => value,
        }
    }

    /// The call of `member`, which places what a `Cow` borrows, named at the slice's `element` and
    /// what the `Cow` owns: nothing it is handed says what one that borrows owns.
    pub(super) fn placed_cow(
        &self,
        member: &str,
        (element, owned): (&Type, &Type),
        operands: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Cow, member),
            vec![self.compile_type(element), self.compile_type(owned)],
            operands,
        )
    }

    /// `(part) => made`, which makes what a reference to `part`, a declared type and the one at a
    /// call, refers to as `walk` makes it in place: a slice's elements in its slots.
    fn pointee_made(
        &self,
        part: &(Type, Type),
        proofs: &[Proof],
        walk: Walk<'_>,
    ) -> JsExpression<'a> {
        if let (Type::Slice(declared), Type::Slice(actual)) = part {
            let element = (declared.as_ref().clone(), actual.as_ref().clone());
            let made = self.made_part(Some(&element), proofs, walk);
            let lent = |slice: &Type| Type::Reference {
                mutable: true,
                pointee: Ty::new(slice.clone()),
            };
            let slice = (lent(&part.0), lent(&part.1));
            return self.made_of(&slice, (proofs, walk), |read| {
                self.given_by("givenSlice", vec![read, made])
            });
        }
        self.made_part(Some(part), proofs, walk)
    }

    /// `value`, a reference declared `declared` to `part`, as what the caller hands or what generic
    /// code lends the caller's method: a `&mut` reached exclusively lent and made back as the call
    /// ends, and a shared one a copy or a `Ref` of one. Err with `value` where the walk makes it
    /// as it makes what generic code gives.
    pub(super) fn reached_reference(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        part: &(Type, Type),
        (proofs, walk): (&[Proof], Walk<'_>),
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        let mutable = matches!(declared, Type::Reference { mutable: true, .. });
        let lends = mutable && !walk.lending.is_empty();
        match walk.leaf {
            Leaf::Handed(Reach::Exclusive) | Leaf::Plain if lends => {
                let back = match walk.leaf {
                    Leaf::Plain => walk.with(Leaf::Placed),
                    Leaf::Given | Leaf::Handed(_) | Leaf::Placed => walk.with(Leaf::Given),
                };
                let operands = vec![
                    self.js.ident(walk.lending),
                    value,
                    self.pointee_made(part, proofs, walk),
                    self.pointee_made(part, proofs, back),
                ];
                // What a `&mut` of a reference refers to is that reference, whatever it refers to, and
                // a type parameter's value may be one. An option is held as what it holds, whose own
                // place is no place of the option's.
                let member = match part.1 {
                    Type::Reference { .. } => return Ok(self.given_by("lentMutRef", operands)),
                    Type::Parameter(_)
                    | Type::Projection { .. }
                    | Type::Std(StdType::Option, _) => "lentMutRef",
                    _ => "lentMut",
                };
                let lent = self.given_by(member, operands);
                Ok(self.lent_place(lent, declared, part, walk))
            }
            Leaf::Handed(_) => {
                let shared = walk.reaching(Reach::Shared);
                if let (Type::Slice(declared), Type::Slice(actual)) = part {
                    let element = (declared.as_ref().clone(), actual.as_ref().clone());
                    let made = self.made_part(Some(&element), proofs, shared);
                    return Ok(self.given_by("handedSlice", vec![value, made]));
                }
                let either = if mutable {
                    self.generic_reference(declared) || self.reference_is_boxed(&part.0)
                } else {
                    self.addressed_pointee(&part.0) || self.addressed_pointee(&part.1)
                };
                if either {
                    let made = self.made_part(Some(part), proofs, shared);
                    return Ok(self.given_by("handedRef", vec![value, made]));
                }
                Ok(self.remade_within(value, (&part.0, &part.1), proofs, shared))
            }
            Leaf::Given | Leaf::Plain | Leaf::Placed => Err(value),
        }
    }

    /// `value`, a holder of the standard library's `standard` whose type arguments are `parts` on
    /// either side, as what the caller hands: a pointer's value and a thread's key shared however
    /// they are reached, a guard that lends exclusively and that the call owns lent and made back
    /// as the call ends, and a shared one a view or a copy. Err with the value and the walk the
    /// holder's parts are made in place by, a copy's where it is one.
    pub(super) fn handed_held<'w>(
        &self,
        value: JsExpression<'a>,
        standard: StdType,
        parts: &[(Type, Type)],
        (proofs, walk): (&[Proof], Walk<'w>),
    ) -> Result<JsExpression<'a>, (JsExpression<'a>, Walk<'w>)> {
        let Leaf::Handed(reach) = walk.leaf else {
            return Err((value, walk));
        };
        let shared = walk.reaching(Reach::Shared);
        let made = |position: usize, by: Walk<'_>| self.made_part(parts.get(position), proofs, by);
        let given = walk.with(Leaf::Given);
        let viewed = |member: &str, value: JsExpression<'a>, with: Viewed| {
            let mut operands = vec![value, made(0, shared)];
            if let Viewed::Borrowed = with {
                operands.push(made(0, walk.reaching(Reach::Exclusive)));
            }
            if let Viewed::Written | Viewed::Borrowed = with {
                operands.push(made(0, given));
            }
            self.given_by(member, operands)
        };
        // Other pointers share a pointer's value and other code a thread's key, however each is
        // reached, and a shared guard lends what other guards may read.
        if standard == StdType::Rc {
            return Ok(self.given_by("handedRc", vec![value, made(0, shared)]));
        }
        if standard == StdType::Weak {
            return Ok(self.given_by("handedWeak", vec![value, made(0, shared)]));
        }
        if standard == StdType::LocalKey {
            return Ok(viewed("handedLocalKey", value, Viewed::Written));
        }
        if matches!(standard, StdType::Ref | StdType::RwLockReadGuard) {
            return Ok(viewed("handedGuard", value, Viewed::Read));
        }
        let guard = EXCLUSIVE_GUARDS.iter().find(|(held, _)| *held == standard);
        if reach == Reach::Exclusive {
            return match guard {
                Some((_, member)) if !walk.lending.is_empty() => {
                    let held = |side: fn(&(Type, Type)) -> &Type| {
                        Type::Std(
                            standard,
                            Tys::new(parts.iter().map(side).cloned().collect()),
                        )
                    };
                    let guard = (held(|part| &part.0), held(|part| &part.1));
                    let in_place = |by: Walk<'_>| {
                        self.made_of(&guard, (proofs, by), |read| {
                            self.given_by(member, vec![read, made(0, by)])
                        })
                    };
                    let operands = vec![
                        self.js.ident(walk.lending),
                        value,
                        in_place(walk),
                        in_place(given),
                    ];
                    Ok(self.given_by("lentMut", operands))
                }
                Some(_) | None => Err((value, walk)),
            };
        }
        if guard.is_some() {
            return Ok(viewed("handedGuard", value, Viewed::Read));
        }
        if let Some((_, member, with)) = VIEWED.iter().find(|(held, ..)| *held == standard) {
            return Ok(viewed(member, value, *with));
        }
        if let Some((_, member)) = PAIRED.iter().find(|(held, _)| *held == standard) {
            let operands = vec![value, made(0, shared), made(1, shared)];
            return Ok(self.given_by(member, operands));
        }
        if COPIED.contains(&standard) {
            return Err((self.given_by("handedCopy", vec![value]), shared));
        }
        Err((value, walk))
    }
}
