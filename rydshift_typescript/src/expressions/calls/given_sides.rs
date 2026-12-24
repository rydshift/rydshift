//! The type of each side of a value a call converts. Generic code holds a pinned `Cow` with its
//! borrow as the `Ref` of where that lies, and its caller with the borrow as the value. TypeScript
//! infers neither from what converts one into the other, so generated code names both.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::{Call, CallItem, Proof, TraitMethodId};
use rydshift_ir::generics::GenericArgument;
use rydshift_ir::types::{ObjectBinding, TraitObject, Ty, Type};

use super::given_apart::{StandIn, Toward};
use super::given_walk::{Leaf, MadeParam, Reach, Walk};
use super::handed_reach::reached;
use crate::TsCodegen;
use crate::expressions::addressed::signatures::Slot;
use crate::js::Param as JsParam;
use crate::runtime::RuntimeValue;
use crate::runtime::types::RuntimeType;

/// Who holds a value.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    /// Generic code that keeps where what its `Cow` borrows lies.
    Kept,
    /// The caller, whose `Cow` holds what it borrows by value.
    Plain,
}

impl Side {
    const fn other(self) -> Side {
        match self {
            Side::Kept => Side::Plain,
            Side::Plain => Side::Kept,
        }
    }
}

impl Leaf {
    /// Who holds what this way makes something of.
    pub(super) const fn from(self) -> Side {
        match self {
            Leaf::Given | Leaf::Plain => Side::Kept,
            Leaf::Handed(_) | Leaf::Placed => Side::Plain,
        }
    }

    /// Who holds what this way makes.
    pub(super) const fn to(self) -> Side {
        self.from().other()
    }
}

/// The arguments of a trait object, as `sided`.
fn sided_arguments(
    declared: &[GenericArgument],
    actual: &[GenericArgument],
    each: &dyn Fn(&Type, &Type) -> Type,
) -> Vec<GenericArgument> {
    if declared.len() != actual.len() {
        return actual.to_vec();
    }
    declared
        .iter()
        .zip(actual)
        .map(|(declared, actual)| match (declared, actual) {
            (GenericArgument::Type(declared), GenericArgument::Type(actual)) => {
                GenericArgument::Type(each(declared, actual))
            }
            (GenericArgument::Type(_) | GenericArgument::Const(_), _) => actual.clone(),
        })
        .collect()
}

impl<'a> TsCodegen<'_, 'a> {
    /// The type of the `Cow` of `borrowed` that owns `owned` as generic code that keeps where what
    /// it borrows lies holds it.
    pub(super) fn kept_cow_type(&self, borrowed: &Type, owned: &Type) -> TSType<'a> {
        let lent = Type::Reference {
            mutable: false,
            pointee: Ty::new(borrowed.clone()),
        };
        let placed =
            self.runtime_type_with_arguments(RuntimeType::Ref, vec![self.compile_type(&lent)]);
        self.runtime_type_with_arguments(
            RuntimeType::Cow,
            vec![
                self.js.ty_union(vec![self.compile_type(&lent), placed]),
                self.compile_type(owned),
            ],
        )
    }

    /// `declared`, at `actual`, as `side` holds it.
    pub(super) fn on_side(
        &self,
        (declared, actual): (&Type, &Type),
        proofs: &[Proof],
        params: &[MadeParam],
        side: Side,
    ) -> Type {
        let each =
            |declared: &Type, actual: &Type| self.on_side((declared, actual), proofs, params, side);
        if let Type::Parameter(id) = declared {
            if let Some(param) = params.iter().find(|param| param.id == *id) {
                return Type::Parameter(match side {
                    Side::Kept => param.kept.clone(),
                    Side::Plain => param.plain.clone(),
                });
            }
            if let Some(apart) = self.apart_on_side((id, actual), proofs, params, side) {
                return apart;
            }
            return match (side, self.pinned_within((declared, actual), proofs)) {
                (Side::Kept, Some((borrowed, owned))) => self.standing_in(StandIn::KeptCow {
                    borrowed: borrowed.clone(),
                    owned: owned.clone(),
                }),
                (Side::Kept, None) | (Side::Plain, _) => actual.clone(),
            };
        }
        self.paired((declared, actual), &each)
    }

    /// The trait object `object` with what it is generic at and what it fixes made by `each`.
    pub(super) fn object_sided(
        &self,
        declared: &TraitObject,
        object: &TraitObject,
        each: &dyn Fn(&Type, &Type) -> Type,
    ) -> TraitObject {
        let associated = if declared.associated.len() == object.associated.len() {
            declared
                .associated
                .iter()
                .zip(&object.associated)
                .map(|(declared, binding)| ObjectBinding {
                    arguments: sided_arguments(&declared.arguments, &binding.arguments, each),
                    ty: each(&declared.ty, &binding.ty),
                    ..binding.clone()
                })
                .collect()
        } else {
            object.associated.clone()
        };
        TraitObject {
            trait_id: object.trait_id,
            arguments: sided_arguments(&declared.arguments, &object.arguments, each),
            associated,
        }
    }

    /// The type of `declared`, at `actual`, as `side` holds it where `walk` meets it.
    pub(super) fn side_type(
        &self,
        (declared, actual): (&Type, &Type),
        proofs: &[Proof],
        walk: Walk<'_>,
        side: Side,
    ) -> TSType<'a> {
        self.compile_type(&self.on_side((declared, actual), proofs, walk.params, side))
    }

    /// The type of what `call` gives as `output`, as generic code gives it: what holds it until it is
    /// made the caller's.
    pub(in crate::expressions) fn called_type(&self, call: &Call, output: &Type) -> TSType<'a> {
        let given = |declared: &Type, proofs: &[Proof]| {
            let walk = Walk::at(Leaf::Given);
            self.side_type((declared, output), proofs, walk, Side::Kept)
        };
        match &call.item {
            CallItem::Function(symbol) if let Some(callee) = self.index.function(*symbol) => {
                let function = callee.function;
                let kept = self.signature_ref(function, Slot::Output, &function.output);
                match self.parts_apart(function, (&function.output, output), kept, Toward::Caller) {
                    // What the function gives is as the other crate holds it.
                    Some((apart, given)) => {
                        let walk = Walk::at(Leaf::Handed(Reach::Exclusive));
                        self.side_type((&apart, &given), &call.proofs, walk, Side::Plain)
                    }
                    None => given(&function.output, &call.proofs),
                }
            }
            CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } if let Some((_, declared)) = self.declared_method(*method) => {
                given(&declared.output, call.proofs.get(1..).unwrap_or_default())
            }
            CallItem::Function(_)
            | CallItem::TraitMethod { .. }
            | CallItem::Std(_)
            | CallItem::Host(_) => self.compile_type(output),
        }
    }

    /// The type of `actual` handed to generic code that declares it `declared`.
    pub(in crate::expressions) fn kept_argument_type(
        &self,
        (declared, actual): (&Type, &Type),
        proofs: &[Proof],
    ) -> TSType<'a> {
        let walk = Walk::at(Leaf::Handed(Reach::Exclusive));
        self.side_type((declared, actual), proofs, walk, Side::Kept)
    }

    /// The same of `part`, a declared type and the one handed, before it is written.
    pub(in crate::expressions) fn kept_argument(
        &self,
        part: &(Type, Type),
        proofs: &[Proof],
    ) -> Type {
        self.on_side((&part.0, &part.1), proofs, &[], Side::Kept)
    }

    /// The function generic code declares it takes as `declared`, a callable of its own type
    /// parameters, and the one `argument` is: what an object of a trait with a function supertrait
    /// holds, or itself. None where what it gives holds no pinned `Cow`.
    pub(in crate::expressions) fn kept_function(
        &self,
        declared: Type,
        argument: &Type,
        proofs: &[Proof],
    ) -> Option<(Type, Type)> {
        let function = match argument.peel_references() {
            function @ Type::Function { .. } => function.clone(),
            object => self.callable_object_function(object)?,
        };
        let part = (declared, function);
        let walk = Walk::at(Leaf::Handed(Reach::Exclusive));
        self.remakes((&part.0, &part.1), proofs, walk)
            .then_some(part)
    }

    /// `made`, the `Ref` of a place or the object in it that `walk` makes of a `&mut` declared
    /// `declared` of `part`, as the side it makes it for holds one: an object is its own `&mut`
    /// where that side names its type.
    pub(super) fn lent_place(
        &self,
        made: JsExpression<'a>,
        declared: &Type,
        part: &(Type, Type),
        walk: Walk<'_>,
    ) -> JsExpression<'a> {
        let place = match walk.leaf.to() {
            Side::Kept => self.generic_reference(declared) || self.reference_is_boxed(&part.0),
            Side::Plain => self.reference_is_boxed(&part.1),
        };
        if place {
            return made;
        }
        self.js.call(self.runtime(RuntimeValue::DerefPlace), [made])
    }

    /// `Cow.member(value, operands..)`, which makes a holder of each of `parts` that `walk` makes:
    /// the types of what it holds are named, as a literal it is handed says too little of its own.
    pub(super) fn sided_by(
        &self,
        member: &str,
        parts: &[(Type, Type)],
        (proofs, walk): (&[Proof], Walk<'_>),
        operands: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let types = [walk.leaf.from(), walk.leaf.to()]
            .into_iter()
            .flat_map(|side| {
                parts
                    .iter()
                    .map(move |part| self.side_type((&part.0, &part.1), proofs, walk, side))
            })
            .collect();
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Cow, member),
            types,
            operands,
        )
    }

    /// `(name) => made`, of a value of `part`, a declared type and the one at a call, that `walk`
    /// makes, each side named; `lending` names what it lends by, where it is handed that.
    pub(super) fn sided_arrow(
        &self,
        (name, lending): (&str, Option<JsParam<'a>>),
        part: &(Type, Type),
        (proofs, walk): (&[Proof], Walk<'_>),
        made: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let part = (&part.0, &part.1);
        let held = JsParam {
            name: name.to_owned(),
            ty: Some(self.side_type(part, proofs, walk, walk.leaf.from())),
            optional: false,
        };
        self.js.constrained_arrow_expr(
            Vec::new(),
            std::iter::once(held).chain(lending).collect(),
            Some(self.side_type(part, proofs, walk, walk.leaf.to())),
            made,
        )
    }

    /// `held`, of `part`, a declared type and the one at a call, with `written`, what `walk` makes
    /// of its parts, written over its own.
    pub(super) fn rewritten(
        &self,
        part: &(Type, Type),
        (proofs, walk): (&[Proof], Walk<'_>),
        written: Vec<(String, JsExpression<'a>)>,
    ) -> JsExpression<'a> {
        let side = |side| self.side_type((&part.0, &part.1), proofs, walk, side);
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Cow, reached("givenParts", walk)),
            vec![side(walk.leaf.from()), side(walk.leaf.to())],
            vec![self.js.ident("held"), self.js.object(written)],
        )
    }

    /// `((held) => made)(value)`, of a value of `part` that `walk` makes.
    pub(super) fn on_held(
        &self,
        value: JsExpression<'a>,
        part: &(Type, Type),
        (proofs, walk): (&[Proof], Walk<'_>),
        made: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let making = self.sided_arrow(("held", None), part, (proofs, walk), made);
        self.js.call(making, [value])
    }
}
