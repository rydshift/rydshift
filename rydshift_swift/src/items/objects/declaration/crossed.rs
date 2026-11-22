//! The conformer a trait object of the crate's crosses a call to generic code as, where the two
//! sides hold a closure the object names otherwise: a struct of the object protocol generic at the
//! types the object fixes on the side it reaches and on the original's, which holds the original
//! object and a closure for each value a requirement takes or gives that names one of them, which
//! the call hands it (`generics/crossed/objects.rs`). Each requirement, its supertraits' of the
//! crate's and `Iterator`'s among them, calls the original's with what it takes crossed back and
//! crosses what it gives; a place handed `inout` is crossed back as the call ends, however it ends.
//! The module declares one per trait it crosses an object of.

mod forwarded;

use std::collections::BTreeSet;

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use self::forwarded::forwarded;
use super::support::{
    any_requirement, counted_receiver, drop_requirement, error_source_requirement,
    format_requirement,
};
use super::{format_method_name, object_method_name, param};
use crate::SwiftCodegen;
use crate::items::inout::requirement_place;
use crate::items::objects::ERROR_SOURCE;
use crate::items::objects::callables::callable_requirement;
use crate::items::objects::layout::layout_requirement;
use crate::items::objects::shape::{
    Inherited, ObjectMethod, ObjectShape, fixing, inherited_object, opened_object,
};
use crate::paths;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Statement, Type as SwiftType,
};

/// What no crossed conformer meets yet: a method with bounds of its own on a member the conformer
/// crosses, whose requirement takes the witnesses of those bounds at the side's types while the
/// original's takes them at its own, which only proofs at the original's types, which the call that
/// crosses the object is not handed, would give.
const UNCROSSED: &str = "a trait object handed to or given back by generic code that takes a closure it names as a function, where a method of its trait with bounds of its own names that closure";

/// The stored original object of a crossed conformer, which its memberwise initializer takes
/// first.
pub(crate) const ORIGINAL: &str = "original";

/// What crosses a trait object of a trait of the crate's: the conformer the module declares of
/// it, generic at the side's then the original's type of each member, and made with the original
/// and a closure for each of `crossings` in their order.
pub(crate) struct CrossedObject {
    /// The conformer's type, without the types it is generic at.
    pub(crate) path: Vec<String>,
    pub(crate) crossings: Vec<Crossing>,
}

/// A closure a crossed conformer is made with, under `label`: what crosses a value of `declared`,
/// written of each member of the object as a parameter of the member's name.
pub(crate) struct Crossing {
    pub(crate) label: String,
    pub(crate) declared: Type,
    pub(crate) way: CrossingWay,
}

/// Which way a crossed conformer's closure crosses a value, and whether it may call what it
/// crosses.
#[derive(Clone, Copy)]
pub(crate) enum CrossingWay {
    /// What a method takes, toward the original's side.
    Taken,
    /// What a method gives, toward the side the conformer is of.
    Given,
    /// A place handed `inout` or an item handed back, toward the original's side.
    PlacedIn,
    /// A place handed `inout` as the call ends, or an item given, toward the conformer's side.
    PlacedBack,
}

/// The object of `shape`'s trait whose members are each a parameter of the member's name.
fn placeholders(shape: &ObjectShape<'_>) -> TraitObject {
    opened_object(shape.symbol, &shape.associated, |_, associated| {
        Type::Parameter(GenericParamId {
            index: 0,
            name: associated.name.clone(),
            is_self: false,
        })
    })
}

/// The generic parameter of a crossed conformer that stands for the original's type of the
/// member `name`.
fn original_name(name: &str) -> String {
    format!("Original_{name}")
}

/// A crossed conformer being declared: its stored closures and its requirements, the names of
/// those already met, and what renames a type of the side's members to the original's.
struct Declared {
    crossings: Vec<Crossing>,
    stored: Vec<Declaration>,
    functions: Vec<Declaration>,
    seen: BTreeSet<String>,
    renames: Vec<(String, String)>,
    span: SpanId,
}

impl Declared {
    /// The stored closure `label` that crosses a value of `declared` from `taken` to `given`.
    fn store(
        &mut self,
        label: &str,
        declared: Type,
        way: CrossingWay,
        sides: (SwiftType, SwiftType),
    ) {
        let (taken, given) = sides;
        let throws = match way {
            CrossingWay::Taken | CrossingWay::Given => Some(Box::new(panic_type())),
            CrossingWay::PlacedIn | CrossingWay::PlacedBack => None,
        };
        self.stored.push(Declaration::Stored {
            name: label.to_owned(),
            ty: SwiftType::Function {
                params: vec![taken],
                throws,
                output: Box::new(given),
            },
        });
        self.crossings.push(Crossing {
            label: label.to_owned(),
            declared,
            way,
        });
    }
}

fn original() -> Expression {
    Expression::SelfValue.member(ORIGINAL)
}

fn stored(label: &str) -> Expression {
    Expression::SelfValue.member(label)
}

impl<'ir> SwiftCodegen<'ir> {
    /// What crosses a trait object of the trait `symbol`, its conformer declared in the module
    /// the first time.
    pub(crate) fn crossed_object(&self, symbol: SymbolId, span: SpanId) -> Option<CrossedObject> {
        let shape = self.object_shape_at(symbol, Some(span))?;
        let mut declared = Declared {
            crossings: Vec::new(),
            stored: Vec::new(),
            functions: Vec::new(),
            seen: BTreeSet::new(),
            renames: shape
                .associated
                .iter()
                .map(|associated| (associated.name.clone(), original_name(&associated.name)))
                .collect(),
            span,
        };
        // The conformer is declared apart from the code being generated, whose own parameters
        // a member's placeholder may share an identity with.
        let scope = (
            self.erased.take(),
            self.renamed.take(),
            self.try_fold.take(),
        );
        let members = self.crossed_members(&shape, &placeholders(&shape), &mut declared);
        let (erased, renamed, try_fold) = scope;
        self.erased.replace(erased);
        self.renamed.replace(renamed);
        self.try_fold.replace(try_fold);
        members?;
        for requirement in [drop_requirement(), layout_requirement()] {
            if declared.seen.insert(requirement.name.clone()) {
                declared
                    .functions
                    .push(Declaration::Function(forwarded(requirement)));
            }
        }
        let crossings = std::mem::take(&mut declared.crossings);
        let known = self
            .crossed_objects
            .borrow()
            .iter()
            .position(|(held, _)| *held == symbol);
        let index = match known {
            Some(index) => index,
            None => {
                let index = self.crossed_objects.borrow().len();
                let declaration = self.crossed_declaration(&shape, declared, index)?;
                self.crossed_objects
                    .borrow_mut()
                    .push((symbol, declaration));
                index
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(crossed_object_name(index));
        Some(CrossedObject { path, crossings })
    }

    /// The requirements of `shape`'s protocol, at `opened`, and of its supertraits', each once.
    fn crossed_members(
        &self,
        shape: &ObjectShape<'ir>,
        opened: &TraitObject,
        declared: &mut Declared,
    ) -> Option<()> {
        let span = declared.span;
        let trait_name = self.symbol_name(shape.symbol)?;
        for method in &shape.methods {
            let requirement = object_method_name(&trait_name, &method.name);
            if !declared.seen.insert(requirement.clone()) {
                continue;
            }
            let function = if method.bounded {
                let trait_item = self.context.index.trait_item(shape.symbol)?;
                let bounded =
                    self.bounded_object_requirement(method, trait_item, &trait_name, span)?;
                self.crossed_as_is(bounded, declared)?
            } else {
                self.crossed_method(shape, method, opened, requirement, declared)?
            };
            declared.functions.push(Declaration::Function(function));
        }
        for callable in &shape.callables {
            let requirement = callable_requirement(&trait_name, &callable.witness);
            if declared.seen.insert(requirement.clone()) {
                let function =
                    self.crossed_callable(shape, callable, opened, requirement, declared)?;
                declared.functions.push(Declaration::Function(function));
            }
        }
        for formatted in &shape.formats {
            if declared
                .seen
                .insert(format_method_name(*formatted).to_owned())
            {
                declared
                    .functions
                    .push(Declaration::Function(forwarded(format_requirement(
                        *formatted,
                    ))));
            }
        }
        for supertrait in &shape.supertraits {
            match supertrait.inherited {
                Inherited::User(symbol) => {
                    let inherited = self.object_shape_at(symbol, Some(span))?;
                    let trait_item = self.context.index.trait_item(shape.symbol)?;
                    let inherited_opened = inherited_object(
                        shape,
                        opened,
                        &inherited,
                        &supertrait.trait_ref,
                        &trait_item.generics.projections,
                        self.context
                            .index
                            .trait_item(symbol)
                            .map_or(&[][..], |inherited_trait| {
                                &inherited_trait.generics.projections
                            }),
                    );
                    self.crossed_members(&inherited, &inherited_opened, declared)?;
                }
                Inherited::Any => {
                    if declared.seen.insert("dynAny".to_owned()) {
                        declared
                            .functions
                            .push(Declaration::Function(forwarded(any_requirement())));
                    }
                }
                Inherited::Iterator => self.crossed_iterator_members(shape, opened, declared)?,
                Inherited::Error => {
                    if declared.seen.insert(ERROR_SOURCE.to_owned()) {
                        declared
                            .functions
                            .push(Declaration::Function(forwarded(error_source_requirement())));
                    }
                }
                Inherited::Standard(standard) => {
                    let viewed = self.viewed_requirement_declaration(
                        shape, supertrait, standard, opened, span,
                    )?;
                    if declared.seen.insert(viewed.name.clone()) {
                        let object = self.standard_supertrait_object(shape, supertrait, opened);
                        let function = self.crossed_viewed(viewed, object, declared);
                        declared.functions.push(Declaration::Function(function));
                    }
                }
                // A held supertrait's methods take the value by value, which no object is called
                // by, so its protocol requires nothing of the conformer.
                Inherited::Held => {}
            }
        }
        Some(())
    }

    /// The requirement `requirement` of `method`, at `opened`: the original's method called with
    /// each value it takes that names a member crossed, and what it gives crossed.
    fn crossed_method(
        &self,
        shape: &ObjectShape<'ir>,
        method: &ObjectMethod<'_>,
        opened: &TraitObject,
        requirement: String,
        declared: &mut Declared,
    ) -> Option<SwiftFunction> {
        let signature = self.vtable_signature(method, shape, opened, Some(declared.span))?;
        let (generics, mut params) = counted_receiver(method.receiver);
        let mut arguments: Vec<Expression> = params
            .iter()
            .map(|counted| Expression::name(&counted.name))
            .collect();
        let mut body = Vec::new();
        for ((position, declared_position), (ty, inout)) in
            (0_usize..).zip(1_usize..).zip(signature.params)
        {
            let name = format!("param{position}");
            let held = ty.renamed(&declared.renames);
            // What the method declares at this position; the location a tracked one is handed
            // after what it takes names no member.
            let fixed = method.method.params.get(declared_position).map(|taken| {
                let passed = requirement_place(method.method, declared_position).unwrap_or(taken);
                fixing(passed, shape.symbol, &shape.associated, opened)
            });
            let mut parameter = param(&name, ty.clone());
            parameter.inout = inout;
            params.push(parameter);
            let argument = match fixed {
                Some(fixed) if held != ty && inout => {
                    let inner = format!("inner{position}");
                    let into = format!("{requirement}_in{position}");
                    let back = format!("{requirement}_back{position}");
                    declared.store(
                        &into,
                        fixed.clone(),
                        CrossingWay::PlacedIn,
                        (ty.clone(), held.clone()),
                    );
                    declared.store(&back, fixed, CrossingWay::PlacedBack, (held, ty));
                    body.push(Statement::Var {
                        name: inner.clone(),
                        ty: None,
                        value: Some(stored(&into).call(vec![Expression::name(&name)])),
                    });
                    body.push(Statement::Defer(vec![Statement::Assign {
                        target: Expression::name(&name),
                        value: stored(&back).call(vec![Expression::name(&inner)]),
                    }]));
                    Expression::InOut(Box::new(Expression::name(&inner)))
                }
                Some(fixed) if held != ty => {
                    let label = format!("{requirement}_param{position}");
                    declared.store(&label, fixed, CrossingWay::Taken, (ty, held));
                    stored(&label).call(vec![Expression::name(&name)]).tried()
                }
                Some(_) | None if inout => Expression::InOut(Box::new(Expression::name(&name))),
                Some(_) | None => Expression::name(&name),
            };
            arguments.push(argument);
        }
        let called = original().member(&requirement).call(arguments).tried();
        let held = signature.output.renamed(&declared.renames);
        let given = if held == signature.output {
            called
        } else {
            let label = format!("{requirement}_output");
            let fixed = fixing(
                &method.method.output,
                shape.symbol,
                &shape.associated,
                opened,
            );
            declared.store(
                &label,
                fixed,
                CrossingWay::Given,
                (held, signature.output.clone()),
            );
            stored(&label).call(vec![called]).tried()
        };
        body.push(Statement::Return(Some(given)));
        Some(SwiftFunction {
            name: requirement,
            is_static: false,
            generics,
            params,
            throws: Some(panics()),
            output: signature.output,
            requirements: Vec::new(),
            body: Some(body),
        })
    }

    fn crossed_declaration(
        &self,
        shape: &ObjectShape<'ir>,
        declared: Declared,
        index: usize,
    ) -> Option<Declaration> {
        let (mut protocol, protocol_name) =
            self.object_protocol_name(shape.symbol, Some(declared.span))?;
        protocol.push(protocol_name);
        let originals = shape
            .associated
            .iter()
            .map(|associated| original_name(&associated.name));
        let generics: Vec<Generic> = shape
            .associated
            .iter()
            .map(|associated| associated.name.clone())
            .chain(originals.clone())
            .map(|name| Generic {
                name,
                conforms: None,
            })
            .collect();
        let mut members = vec![Declaration::Stored {
            name: ORIGINAL.to_owned(),
            ty: SwiftType::Existential(Box::new(SwiftType::Named {
                path: protocol.clone(),
                arguments: originals.map(|name| SwiftType::named(&name, &[])).collect(),
            })),
        }];
        members.extend(declared.stored);
        members.extend(declared.functions);
        Some(Declaration::GenericStruct {
            name: crossed_object_name(index),
            generics,
            conforms: vec![SwiftType::Named {
                path: protocol,
                arguments: Vec::new(),
            }],
            requirements: Vec::new(),
            members,
        })
    }

    /// The crossed conformers the module declares.
    pub(crate) fn crossed_object_declarations(&self) -> Vec<Declaration> {
        self.crossed_objects
            .take()
            .into_iter()
            .map(|(_, declaration)| declaration)
            .collect()
    }
}

fn crossed_object_name(index: usize) -> String {
    format!("_CrossedObject{index}")
}
