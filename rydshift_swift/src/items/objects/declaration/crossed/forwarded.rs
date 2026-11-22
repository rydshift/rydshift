//! The requirements of a crossed conformer met by the original's: as they are, where nothing they
//! take or give names a member, the function a function-trait bound gives, crossed, and the
//! iterators of an `Iterator` subtrait, of items crossed as they are given.

use rydshift_ir::types::{TraitObject, Type};

use super::super::iterator;
use super::super::support::{ObjectIterator, iterator_requirement};
use super::{CrossingWay, Declared, UNCROSSED, original, stored};
use crate::SwiftCodegen;
use crate::items::objects::callables::ObjectCallable;
use crate::items::objects::shape::{ObjectShape, fixing};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Statement, Type as SwiftType,
};

impl<'ir> SwiftCodegen<'ir> {
    /// `requirement` met by the original's as it is, where nothing it takes or gives names a
    /// member of the object: what the conformer cannot cross, where one does, is refused.
    pub(super) fn crossed_as_is(
        &self,
        requirement: SwiftFunction,
        declared: &Declared,
    ) -> Option<SwiftFunction> {
        let names = |ty: &SwiftType| ty.renamed(&declared.renames) != *ty;
        let generic = requirement.generics.iter().any(|generic| {
            declared
                .renames
                .iter()
                .any(|(member, _)| *member == generic.name)
        });
        if generic
            || names(&requirement.output)
            || requirement.params.iter().any(|taken| names(&taken.ty))
            || requirement
                .requirements
                .iter()
                .any(|bound| names(&bound.left) || names(&bound.right))
        {
            return self.unsupported(Some(declared.span), UNCROSSED);
        }
        Some(forwarded(requirement))
    }

    /// `requirement`, which gives the runtime's object `object` of a supertrait of the standard
    /// library's: the original's, crossed as any such object crosses where it names a member.
    pub(super) fn crossed_viewed(
        &self,
        requirement: SwiftFunction,
        object: TraitObject,
        declared: &mut Declared,
    ) -> SwiftFunction {
        let held = requirement.output.renamed(&declared.renames);
        if held == requirement.output {
            return forwarded(requirement);
        }
        let label = format!("{}_output", requirement.name);
        declared.store(
            &label,
            Type::TraitObject(Box::new(object)),
            CrossingWay::PlacedBack,
            (held, requirement.output.clone()),
        );
        let called = original().member(&requirement.name).call(Vec::new());
        SwiftFunction {
            body: Some(vec![Statement::Return(Some(
                stored(&label).call(vec![called]),
            ))]),
            ..requirement
        }
    }

    /// The requirement `requirement` that gives the function `callable`, a bound of the trait by
    /// a function trait, is: the original's, crossed where its type names a member.
    pub(super) fn crossed_callable(
        &self,
        shape: &ObjectShape<'ir>,
        callable: &ObjectCallable,
        opened: &TraitObject,
        requirement: String,
        declared: &mut Declared,
    ) -> Option<SwiftFunction> {
        let fixed = fixing(&callable.function, shape.symbol, &shape.associated, opened);
        let output = self.swift_type(&fixed, Some(declared.span))?;
        let held = output.renamed(&declared.renames);
        let called = original().member(&requirement).call(Vec::new());
        let given = if held == output {
            called
        } else {
            let label = format!("{requirement}_output");
            declared.store(
                &label,
                fixed,
                CrossingWay::PlacedBack,
                (held, output.clone()),
            );
            stored(&label).call(vec![called])
        };
        Some(SwiftFunction {
            name: requirement,
            is_static: false,
            generics: Vec::new(),
            params: Vec::new(),
            throws: None,
            output,
            requirements: Vec::new(),
            body: Some(vec![Statement::Return(Some(given))]),
        })
    }

    /// The iterators an object of an `Iterator` subtrait makes, each the original's of its items
    /// crossed as they are given and crossed back where they are handed back.
    pub(super) fn crossed_iterator_members(
        &self,
        shape: &ObjectShape<'ir>,
        opened: &TraitObject,
        declared: &mut Declared,
    ) -> Option<()> {
        if !declared
            .seen
            .insert(ObjectIterator::Borrowed.member().to_owned())
        {
            return Some(());
        }
        let item = iterator::item(shape)?;
        let fixed = item.fixed(opened)?.clone();
        let outer = self.swift_type(&fixed, Some(declared.span))?;
        let held = outer.renamed(&declared.renames);
        declared.store(
            "item_toward",
            fixed.clone(),
            CrossingWay::PlacedBack,
            (held.clone(), outer.clone()),
        );
        declared.store("item_back", fixed, CrossingWay::PlacedIn, (outer, held));
        for made_iterator in ObjectIterator::ALL {
            let mut requirement = iterator_requirement(made_iterator.member(), &item.name);
            let made = original()
                .member(made_iterator.member())
                .call(Vec::new())
                .member("crossedItems")
                .call(vec![stored("item_toward"), stored("item_back")]);
            requirement.body = Some(vec![Statement::Return(Some(made))]);
            declared.functions.push(Declaration::Function(requirement));
        }
        Some(())
    }
}

/// `requirement` met by the original's, handed what it takes, tried where it may panic.
pub(super) fn forwarded(requirement: SwiftFunction) -> SwiftFunction {
    let call = original().member(&requirement.name).call(
        requirement
            .params
            .iter()
            .map(|taken| {
                let value = Expression::name(&taken.name);
                if taken.inout {
                    Expression::InOut(Box::new(value))
                } else {
                    value
                }
            })
            .collect(),
    );
    let call = if requirement.throws.is_some() {
        call.tried()
    } else {
        call
    };
    SwiftFunction {
        body: Some(vec![Statement::Return(Some(call))]),
        ..requirement
    }
}
