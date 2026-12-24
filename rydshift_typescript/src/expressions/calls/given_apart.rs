//! What a call hands and is given where its function is a published translation's, which another
//! build generated: that crate holds a shared reference, or what a `Cow` borrows, as the value where it reads no
//! address of one, and this one as the `Ref` of where it lies. What passes the call inside
//! another type is walked as what holds a pinned `Cow` is (`given_within.rs`), each such reference
//! made the other side's.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::body::OperandRow;
use rydshift_ir::call::{Call, CallItem, Proof};
use rydshift_ir::generics::{GenericParamId, ParamOwner, Placeholder};
use rydshift_ir::item::{Code, Function};
use rydshift_ir::places::generic_cow;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{CrateKey, SpanId};
use rydshift_ir::types::{Ty, Type, Tys};

use super::given_sides::Side;
use super::given_walk::{Leaf, MadeParam, Reach, Walk};
use super::given_within::Within;
use super::kept_cows::cow_parts;
use crate::TsCodegen;
use crate::runtime::RuntimeValue;
use crate::runtime::types::RuntimeType;

const APART: &str = "rydshift: a value that holds references whose places the crate keeps, handed to code that keeps none in a shape no conversion is written of";

/// Which side of a call takes what the walk makes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Toward {
    /// The other crate's function, of what this crate hands it.
    Callee,
    /// This crate, of what the function gives.
    Caller,
}

/// What stands inside a type for a value two sides of a call hold otherwise, which no type says of
/// itself.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum StandIn {
    /// The `Cow` of `borrowed` that owns `owned` as generic code that keeps where what it borrows
    /// lies holds it.
    KeptCow { borrowed: Type, owned: Type },
    /// The same as a crate that keeps no place of what it borrows holds it.
    ValuedCow { borrowed: Type, owned: Type },
    /// A shared reference to `pointee` on its way `toward` a side of a call to another crate,
    /// which holds it as the value.
    Reference { pointee: Type, toward: Toward },
    /// A `Cow` on its way so, whose borrow the other crate holds as the value.
    Cow { toward: Toward },
}

impl StandIn {
    /// Where what this stands for goes, where another crate holds it as the value.
    fn toward(&self) -> Option<Toward> {
        match self {
            StandIn::Reference { toward, .. } | StandIn::Cow { toward } => Some(*toward),
            StandIn::KeptCow { .. } | StandIn::ValuedCow { .. } => None,
        }
    }
}

/// Whether `side` of a walk `toward` a side of the call is this crate's, which holds the `Ref`.
fn holds_ref(side: Side, toward: Toward) -> bool {
    match toward {
        Toward::Callee => side == Side::Plain,
        Toward::Caller => side == Side::Kept,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The type parameter that stands inside a type for `stand_in`.
    pub(super) fn standing_in(&self, stand_in: StandIn) -> Type {
        let mut known = self.stand_ins.borrow_mut();
        let position = known
            .iter()
            .position(|known| *known == stand_in)
            .unwrap_or_else(|| {
                known.push(stand_in);
                known.len().saturating_sub(1)
            });
        Type::Parameter(GenericParamId {
            index: u32::try_from(position).unwrap_or(u32::MAX),
            name: "HeldApart".to_owned(),
            is_self: false,
            owner: ParamOwner::Placeholder(Placeholder::HeldApart),
        })
    }

    /// What `param` stands for, where it is one `standing_in` makes.
    fn stand_in(&self, param: &GenericParamId) -> Option<StandIn> {
        if param.owner != ParamOwner::Placeholder(Placeholder::HeldApart) {
            return None;
        }
        self.stand_ins
            .borrow()
            .get(usize::try_from(param.index).ok()?)
            .cloned()
    }

    /// The type `param` stands for, where it stands for a `Cow` as one side of a call holds it.
    pub(crate) fn stand_in_type(&self, param: &GenericParamId) -> Option<TSType<'a>> {
        match self.stand_in(param)? {
            StandIn::KeptCow { borrowed, owned } => Some(self.kept_cow_type(&borrowed, &owned)),
            StandIn::ValuedCow { borrowed, owned } => Some(self.runtime_type_with_arguments(
                RuntimeType::Cow,
                vec![self.compile_type(&borrowed), self.compile_type(&owned)],
            )),
            StandIn::Reference { .. } | StandIn::Cow { .. } => None,
        }
    }

    /// Whether `declared` stands for a value another crate holds otherwise.
    pub(super) fn held_apart(&self, declared: &Type) -> bool {
        matches!(declared, Type::Parameter(id)
            if self.stand_in(id).is_some_and(|stand_in| stand_in.toward().is_some()))
    }

    /// `declared`, at `actual`, as `side` holds it, where it stands for a value another crate holds
    /// otherwise.
    pub(super) fn apart_on_side(
        &self,
        (declared, actual): (&GenericParamId, &Type),
        proofs: &[Proof],
        params: &[MadeParam],
        side: Side,
    ) -> Option<Type> {
        let stand_in = self.stand_in(declared)?;
        if holds_ref(side, stand_in.toward()?) {
            return Some(actual.clone());
        }
        match (stand_in, actual) {
            (
                StandIn::Reference { pointee, .. },
                Type::Reference {
                    pointee: actual, ..
                },
            ) => Some(self.on_side((&pointee, actual), proofs, params, side)),
            (StandIn::Cow { .. }, actual) => {
                let (borrowed, owned) = cow_parts(actual)?;
                Some(self.standing_in(StandIn::ValuedCow {
                    borrowed: borrowed.clone(),
                    owned: owned.clone(),
                }))
            }
            (
                StandIn::Reference { .. } | StandIn::KeptCow { .. } | StandIn::ValuedCow { .. },
                _,
            ) => None,
        }
    }

    /// `value`, of `declared`, which stands for a value another crate holds otherwise, at `actual`,
    /// as the side `walk` makes it for holds it. Err with `value` where `declared` stands for none.
    pub(super) fn apart_leaf(
        &self,
        value: JsExpression<'a>,
        (declared, actual): (&GenericParamId, &Type),
        (proofs, walk): (&[Proof], Walk<'_>),
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        let Some((stand_in, toward)) = self
            .stand_in(declared)
            .and_then(|stand_in| stand_in.toward().map(|toward| (stand_in, toward)))
        else {
            return Err(value);
        };
        let reads = holds_ref(walk.leaf.from(), toward);
        if let (
            StandIn::Reference { pointee, .. },
            Type::Reference {
                pointee: actual, ..
            },
        ) = (&stand_in, actual)
        {
            let inner = |held: JsExpression<'a>| {
                // What it refers to is shared, however the reference is reached.
                let shared = walk.reaching(Reach::Shared);
                if self.remakes((pointee, actual), proofs, shared) {
                    self.remade_within(held, (pointee, actual), proofs, shared)
                } else {
                    held
                }
            };
            if reads {
                return Ok(inner(self.js.member(value, "v")));
            }
            return Ok(self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "unplaced"),
                [inner(value)],
            ));
        }
        let Some((borrowed, owned)) = cow_parts(actual) else {
            return Err(value);
        };
        // Inference would take the type of the borrow for what the `Cow` owns.
        Ok(self.js.call_typed(
            self.runtime_member(RuntimeValue::Cow, if reads { "plain" } else { "unplaced" }),
            vec![self.compile_type(borrowed), self.compile_type(owned)],
            vec![value],
        ))
    }

    /// Whether what `call` calls is another crate's function whose references to `pointee` inside what
    /// it gives are the values: each is given as a `Ref` that refuses to say where it lies.
    pub(in crate::expressions) fn given_as_values(&self, call: &Call, pointee: &Type) -> bool {
        let CallItem::Function(symbol) = &call.item else {
            return false;
        };
        !self.addressed.alike(symbol.krate)
            && self
                .index
                .function(*symbol)
                .is_some_and(|callee| !matches!(callee.function.code, Code::Island(_)))
            && !self.addressed.crate_holds(symbol.krate, pointee)
    }

    /// `actual`, which the crate `krate` declares `declared`, with a stand-in for each shared
    /// reference and `Cow` in it whose place this crate keeps and that one does not.
    fn standing_apart(
        &self,
        (declared, actual): (&Type, &Type),
        krate: CrateKey,
        toward: Toward,
    ) -> Type {
        let valued = |declared: &Type, actual: &Type| {
            self.addressed_pointee(actual) && !self.addressed.crate_holds(krate, declared)
        };
        match (declared, actual) {
            (
                Type::Reference {
                    mutable: false,
                    pointee: declared,
                },
                Type::Reference {
                    mutable: false,
                    pointee: actual,
                },
            ) if valued(declared, actual) => self.standing_in(StandIn::Reference {
                pointee: self.standing_apart((declared, actual), krate, toward),
                toward,
            }),
            (Type::Std(StdType::Cow, declared), Type::Std(StdType::Cow, actual))
                if let (Some(declared), Some(actual)) = (declared.first(), actual.first())
                    && valued(declared, actual) =>
            {
                self.standing_in(StandIn::Cow { toward })
            }
            _ => self.paired((declared, actual), &|declared, actual| {
                self.standing_apart((declared, actual), krate, toward)
            }),
        }
    }

    /// What `function`, a published translation's, declares `declared`, at `actual`, with a stand-in for each
    /// value inside it the two crates hold otherwise, and `actual`: what the reference is to where
    /// it is itself passed as the value, as one not `kept` is. None where they hold it alike.
    pub(super) fn parts_apart(
        &self,
        function: &Function,
        (declared, actual): (&Type, &Type),
        kept: bool,
        toward: Toward,
    ) -> Option<(Type, Type)> {
        let krate = function.symbol.krate;
        if self.addressed.alike(krate) || matches!(function.code, Code::Island(_)) {
            return None;
        }
        let (declared, actual) = match (declared, actual) {
            (
                Type::Reference {
                    pointee: declared, ..
                },
                Type::Reference {
                    pointee: passed, ..
                },
            ) if !kept && self.addressed_reference(actual) => (&**declared, &**passed),
            _ => (declared, actual),
        };
        let apart = self.standing_apart((declared, actual), krate, toward);
        (apart != *actual).then(|| (apart, actual.clone()))
    }

    /// `value`, handed at `site` to `function` where it declares `declared`, as `function` holds
    /// what is inside it.
    pub(in crate::expressions) fn handed_apart(
        &self,
        value: JsExpression<'a>,
        function: &Function,
        (declared, handed): (&Type, &Type),
        kept: bool,
        site: (SpanId, usize),
    ) -> JsExpression<'a> {
        // A `Cow` of a type parameter is `plain_cow`'s.
        if generic_cow(declared) {
            return value;
        }
        let Some((apart, handed)) =
            self.parts_apart(function, (declared, handed), kept, Toward::Callee)
        else {
            return value;
        };
        self.handed_walked(value, (&apart, &handed), (&[], APART), site)
    }

    /// `called`, what a call of `function` at `span` gives as `output`, as this crate holds what is
    /// inside it.
    pub(super) fn given_apart(
        &self,
        called: JsExpression<'a>,
        (function, kept): (&Function, bool),
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let declared = &function.output;
        let Some((apart, given)) =
            self.parts_apart(function, (declared, output), kept, Toward::Caller)
        else {
            return called;
        };
        let walk = Walk {
            site: Some((span, OperandRow::OUTPUT)),
            ..Walk::at(Leaf::Handed(Reach::Exclusive))
        };
        // The function goes on holding what it lends to change as it does.
        let mut changed = Vec::new();
        apart.mutable_pointees(&mut changed);
        let lent = changed.iter().any(names_stand_in);
        match self.within((&apart, &given), &[], walk) {
            Within::Nothing => called,
            Within::Remade if !lent => self.remade_within(called, (&apart, &given), &[], walk),
            Within::Remade | Within::Unwritten => {
                self.error(span, APART);
                called
            }
        }
    }

    /// `declared`, at `actual`, the same type at a call, with each of its parts made by `each` of
    /// that part on either side.
    pub(super) fn paired(
        &self,
        (declared, actual): (&Type, &Type),
        each: &dyn Fn(&Type, &Type) -> Type,
    ) -> Type {
        let part = |declared: &Ty, actual: &Ty| Ty::new(each(declared, actual));
        match (declared, actual) {
            (
                Type::Reference {
                    pointee: declared, ..
                },
                Type::Reference { mutable, pointee },
            ) => Type::Reference {
                mutable: *mutable,
                pointee: part(declared, pointee),
            },
            (
                Type::RawPointer {
                    pointee: declared, ..
                },
                Type::RawPointer { mutable, pointee },
            ) => Type::RawPointer {
                mutable: *mutable,
                pointee: part(declared, pointee),
            },
            (Type::Slice(declared), Type::Slice(element)) => Type::Slice(part(declared, element)),
            (
                Type::Array {
                    element: declared, ..
                },
                Type::Array { element, length },
            ) => Type::Array {
                element: part(declared, element),
                length: length.clone(),
            },
            (Type::Tuple(declared), Type::Tuple(parts)) => {
                Type::Tuple(sided(declared, parts, each))
            }
            (Type::Std(_, declared), Type::Std(standard, parts)) => {
                Type::Std(*standard, sided(declared, parts, each))
            }
            (Type::Adt(_, declared, _), Type::Adt(symbol, parts, consts)) => {
                Type::Adt(*symbol, sided(declared, parts, each), consts.clone())
            }
            (
                Type::Function {
                    output: declared, ..
                },
                Type::Function {
                    params,
                    output,
                    captures,
                    cloning,
                    caller,
                },
            ) => Type::Function {
                params: params.clone(),
                output: part(declared, output),
                captures: captures.clone(),
                cloning: *cloning,
                caller: *caller,
            },
            (Type::TraitObject(declared), Type::TraitObject(object)) => {
                Type::TraitObject(Box::new(self.object_sided(declared, object, each)))
            }
            _ => actual.clone(),
        }
    }
}

/// Whether `ty` holds what `standing_in` made.
fn names_stand_in(ty: &Type) -> bool {
    let mut named = Vec::new();
    ty.collect_parameters(&mut named);
    named
        .iter()
        .any(|param| param.owner == ParamOwner::Placeholder(Placeholder::HeldApart))
}

/// `declared` with its type arguments made by `each` of them and of those `actual` has, where
/// both have as many.
pub(super) fn sided(declared: &Tys, actual: &Tys, each: &dyn Fn(&Type, &Type) -> Type) -> Tys {
    if declared.len() != actual.len() {
        return actual.clone();
    }
    Tys::new(
        declared
            .iter()
            .zip(actual.iter())
            .map(|(declared, actual)| each(declared, actual))
            .collect(),
    )
}
