//! What a call gives back that holds pinned `Cow`s in a place the caller reaches, or that makes
//! them as it is called: behind a reference or a raw pointer, in a slice, as the items of an
//! iterator or what a function gives. A `Ref` is written through, an object, its own place, is
//! made the caller's in itself, and an iterator and a function make each item and result the
//! caller's as they give it (`borrow/kept-places.ts`, `borrow/kept-iterators.ts`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{Cloning, TraitObject, Ty, Type, Tys};

use super::given_walk::Walk;
use super::handed_reach::reached;
use crate::TsCodegen;
use crate::runtime::RuntimeValue;

/// What an iterator of the standard library's, or an object of `Iterator`, yields.
fn yielded(ty: &Type) -> Option<Type> {
    let lent = |part: &Type| Type::Reference {
        mutable: false,
        pointee: Ty::new(part.clone()),
    };
    if let Type::TraitObject(object) = ty {
        return object.iterator_item().cloned();
    }
    let Type::Std(standard, arguments) = ty else {
        return None;
    };
    let first = arguments.first();
    let pairs = |each: &dyn Fn(&Type) -> Type| {
        Type::Tuple(Tys::new(arguments.iter().take(2).map(each).collect()))
    };
    if matches!(
        standard,
        StdType::Iterator
            | StdType::Iterated(_)
            | StdType::Peekable
            | StdType::VecSplice
            | StdType::MapIntoKeys
    ) {
        first.cloned()
    } else if matches!(
        standard,
        StdType::SliceIter | StdType::OptionIter | StdType::MapKeys
    ) {
        first.map(lent)
    } else if *standard == StdType::SliceIterMut {
        first.map(|part| Type::Reference {
            mutable: true,
            pointee: Ty::new(part.clone()),
        })
    } else if *standard == StdType::MapValues {
        arguments.get(1).map(lent)
    } else if *standard == StdType::MapIntoValues {
        arguments.get(1).cloned()
    } else if matches!(standard, StdType::HashMapIter | StdType::BTreeMapRange) {
        Some(pairs(&lent))
    } else if *standard == StdType::HashMapIntoIter {
        Some(pairs(&Type::clone))
    } else if matches!(standard, StdType::Windows | StdType::Chunks) {
        first.map(|element| lent(&Type::Slice(Ty::new(element.clone()))))
    } else {
        None
    }
}

/// What `declared`, an iterator, and `actual`, the same at a call, yield.
pub(super) fn iterated(declared: &Type, actual: &Type) -> Option<(Type, Type)> {
    yielded(declared).zip(yielded(actual))
}

/// What `declared`, a function a program's closure or pointer is, and `actual` give, and how a
/// clone of both is made.
pub(super) fn function_outputs<'ty>(
    declared: &'ty Type,
    actual: &'ty Type,
) -> Option<(&'ty Type, &'ty Type, Cloning)> {
    if let (
        Type::Function {
            output: declared,
            cloning,
            ..
        },
        Type::Function {
            output: actual,
            cloning: actual_cloning,
            ..
        },
    ) = (declared, actual)
        && cloning == actual_cloning
    {
        return Some((&**declared, &**actual, *cloning));
    }
    None
}

impl<'a> TsCodegen<'_, 'a> {
    /// Whether an object of `object`'s trait, one of the crate's, gives back nothing of what it is
    /// generic at, through what its methods give or the places they are lent: its methods are then
    /// only handed values of the caller's, each one of generic code's.
    pub(super) fn object_takes_only(&self, object: &TraitObject) -> bool {
        let Some(declaration) = self.index.user_trait(object.trait_id) else {
            return false;
        };
        let own: Vec<&GenericParamId> = declaration
            .generics
            .params
            .iter()
            .map(|param| &param.id)
            .filter(|id| !id.is_self)
            .collect();
        let names_own = |ty: &Type| {
            let mut named = Vec::new();
            ty.collect_parameters(&mut named);
            named.iter().any(|id| own.contains(&id))
        };
        let gives_nothing = declaration.methods.iter().all(|method| {
            let mut lent = Vec::new();
            for param in &method.params {
                param.mutable_pointees(&mut lent);
            }
            !names_own(&method.output) && !lent.iter().any(&names_own)
        });
        object.associated.is_empty() && declaration.supertraits.is_empty() && gives_nothing
    }

    /// `(part) => made`, of what `made` makes of a value of `part` as `walk` makes it.
    pub(super) fn made_of(
        &self,
        part: &(Type, Type),
        making: (&[Proof], Walk<'_>),
        made: impl FnOnce(JsExpression<'a>) -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        self.sided_arrow(("part", None), part, making, made(self.js.ident("part")))
    }

    /// `Cow.member(value, operands..)`.
    pub(super) fn given_by(
        &self,
        member: &str,
        operands: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js
            .call(self.runtime_member(RuntimeValue::Cow, member), operands)
    }

    /// `value`, a reference generic code declares as `declared`, of `part`, what it refers to on
    /// either side, made the caller's in the place it refers to.
    pub(super) fn remade_reference(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        part: &(Type, Type),
        (proofs, walk): (&[Proof], Walk<'_>),
    ) -> JsExpression<'a> {
        let value = match self.reached_reference(value, declared, part, (proofs, walk)) {
            Ok(made) => return made,
            Err(value) => value,
        };
        if let (Type::Slice(declared_element), Type::Slice(actual_element)) = part {
            let element = (
                declared_element.as_ref().clone(),
                actual_element.as_ref().clone(),
            );
            let made = self.made_part(Some(&element), proofs, walk);
            return self.given_by("givenSlice", vec![value, made]);
        }
        let made = self.made_part(Some(part), proofs, walk);
        let mutable = matches!(declared, Type::Reference { mutable: true, .. });
        // Generic code's `&mut` of a type parameter is the `Ref` of its place or the object, which
        // the runtime tells apart, and its value is made the caller's where it lies. A shared
        // reference whose place either side keeps is either too, read through a `Ref` of the value
        // made the caller's at the same place, as Rust writes nothing through it.
        if mutable && self.generic_reference(declared) {
            let made = self.given_by("givenMut", vec![value, made]);
            return self.lent_place(made, declared, part, walk);
        }
        if !mutable && (self.addressed_pointee(&part.0) || self.addressed_pointee(&part.1)) {
            return self.given_by("handedRef", vec![value, made]);
        }
        if mutable && self.reference_is_boxed(&part.0) {
            return self.given_by("givenRef", vec![value, made]);
        }
        // What the reference is, an object made the caller's in itself.
        self.remade_within(value, (&part.0, &part.1), proofs, walk)
    }

    /// `value`, a raw pointer to `part` on either side, null or what a `&mut` of that is.
    pub(super) fn remade_pointer(
        &self,
        value: JsExpression<'a>,
        part: &(Type, Type),
        (proofs, walk): (&[Proof], Walk<'_>),
    ) -> JsExpression<'a> {
        let lent = |pointee: &Type| Type::Reference {
            mutable: true,
            pointee: Ty::new(pointee.clone()),
        };
        let reference = (lent(&part.0), lent(&part.1));
        let made = self.made_of(&reference, (proofs, walk), |read| {
            self.remade_reference(read, &reference.0, part, (proofs, walk))
        });
        self.given_by("givenPointer", vec![value, made])
    }

    /// `value`, an iterator or a function `declared` at `actual`, each item or result made the
    /// caller's as it gives it: none where it is neither.
    pub(super) fn remade_given(
        &self,
        value: JsExpression<'a>,
        (declared, actual): (&Type, &Type),
        (proofs, walk): (&[Proof], Walk<'_>),
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        if let Some(item) = iterated(declared, actual) {
            let made = self.made_part(Some(&item), proofs, walk);
            return Ok(self.given_by(reached("givenIterator", walk), vec![value, made]));
        }
        if let Some((declared, actual, cloning)) = function_outputs(declared, actual) {
            let output = (declared.clone(), actual.clone());
            let made = self.made_part(Some(&output), proofs, walk);
            // One that holds values a clone copies is made again, its clone made the caller's.
            let member = match cloning {
                Cloning::Shares => "givenFunction",
                Cloning::Remakes => "givenRemade",
            };
            return Ok(self.given_by(member, vec![value, made]));
        }
        Err(value)
    }
}
