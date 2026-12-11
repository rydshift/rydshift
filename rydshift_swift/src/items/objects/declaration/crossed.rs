//! The conformer a trait object of the crate's crosses a call to generic code as, where the two
//! sides hold a closure the object names otherwise: a struct of the object protocol generic at the
//! types the object fixes on the side it reaches and on the original's, which holds the original
//! object and a closure for each value a requirement takes or gives that names one of them, which
//! the call hands it (`generics/crossed/objects.rs`). Each requirement, its supertraits' of the
//! crate's and `Iterator`'s among them, calls the original's with what it takes crossed back and
//! crosses what it gives; a place handed `inout` is crossed back as the call ends, however it ends.
//! A method with bounds of its own is handed their witnesses at the original's members by slots
//! the conformer is generic at, or by adapters of those its caller hands it (`crossed/bounded.rs`).
//! The module declares one per trait it crosses an object of and set of methods vacant in that
//! object's vtable, one per trait whose methods adapt by Swift's cast, and one per trait whose
//! methods adapt by recasters.

mod bounded;
mod forwarded;
mod method;

use std::collections::BTreeSet;

use rydshift_ir::generics::{GenericParamId, ParamOwner, Placeholder, TraitRef};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use self::forwarded::forwarded;
use self::method::Met;
use super::support::{any_requirement, drop_requirement, error_requirements, format_requirement};
use super::{format_method_name, object_method_name};
use crate::SwiftCodegen;
use crate::items::objects::callables::callable_requirement;
use crate::items::objects::layout::layout_requirement;
use crate::items::objects::shape::{Inherited, ObjectShape, inherited_object, opened_object};
use crate::items::objects::viewed::ViewForm;
use crate::items::traits::erased_associated::erased_value;
use crate::paths;
use crate::runtime::Runtime;
use crate::runtime::thrown::panic_type;
use crate::swift::{Declaration, Expression, Generic, Requirement, Statement, Type as SwiftType};

/// What a crossed conformer is declared for: the trait, and how its methods with bounds of their
/// own are handed their witnesses at the original's members.
pub(crate) type CrossedKey = (SymbolId, Bounded);

/// How a crossed conformer hands the original's methods with bounds of their own the witnesses of
/// those bounds at the original's members.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Bounded {
    /// By the slots the conformer is generic at, which the crossing site writes from the proofs of
    /// the bounds at the object; the methods listed are vacant in the vtable of the objects it
    /// crosses, and unreachable.
    Slotted(Vec<SymbolId>),
    /// By an adapter of each witness the caller of the conformer's method hands it, which reads
    /// each value back as the original's members hold it (`forwarded/adapters/`): where one
    /// side holds a member as `Any` that holds the other's, as a forwarding enum holds the
    /// impl's, Swift casts each value, and a method is reachable wherever its caller proves its
    /// bounds.
    Adapted,
    /// As `Adapted`, where Swift's cast makes no value of one side's members one of the other's:
    /// the conformer is generic at a recaster of each member, which makes its type one of the
    /// original's (`items/recasters.rs`), and each adapter reads each value through it.
    Recast,
}

/// The stored original object of a crossed conformer, which its memberwise initializer takes
/// first.
pub(crate) const ORIGINAL: &str = "original";

/// The runtime's `CrossedConformer` requirement, which gives the original object.
const CROSSED_ORIGINAL: &str = "crossedOriginal";

/// What crosses a trait object of a trait of the crate's: the conformer the module declares of
/// it, generic at the side's then the original's type of each member, then at each of `slots` in
/// their order, and made with the original and a closure for each of `crossings` in theirs.
pub(crate) struct CrossedObject {
    /// The conformer's type, without the types it is generic at.
    pub(crate) path: Vec<String>,
    pub(crate) crossings: Vec<Crossing>,
    pub(crate) slots: Vec<Slot>,
    /// The generic each of `slots` is, and what ties them to the members, of the conformer's
    /// generics: each member by its name, and its original's by `original_name`.
    pub(crate) slot_generics: Vec<Generic>,
    pub(crate) slot_requirements: Vec<Requirement>,
    /// The name of each member of the object, in the order the conformer is generic at them.
    pub(crate) member_names: Vec<String>,
}

/// A type a crossed conformer is generic at for a method with bounds of its own, at the original's
/// members: what the crossing site writes from the proofs of the method's bounds at the object.
pub(crate) struct Slot {
    pub(crate) method: SymbolId,
    pub(crate) kind: SlotKind,
}

pub(crate) enum SlotKind {
    /// The witness of the method's own bound at `position`, which is `bound` written of each
    /// member of the object as a parameter of the member's name.
    Witness { position: usize, bound: TraitRef },
    /// The glue of what the method's own bounds give at `index`, of `projection`, written so.
    Glue { index: usize, projection: Type },
}

/// A closure a crossed conformer is made with, under `label`: what crosses a value of `declared`,
/// written of each member of the object as a parameter of the member's name, whose Swift type as
/// the side the conformer is of holds it is `side`, of each member by its name.
pub(crate) struct Crossing {
    pub(crate) label: String,
    pub(crate) declared: Type,
    pub(crate) way: CrossingWay,
    pub(crate) side: SwiftType,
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
    opened_object(
        shape.symbol,
        &shape.associated,
        &shape.parameters,
        |_, associated| {
            Type::Parameter(GenericParamId {
                index: 0,
                name: associated.name.clone(),
                is_self: false,
                owner: ParamOwner::Placeholder(Placeholder::ObjectMember),
            })
        },
    )
}

/// The generic parameter of a crossed conformer that stands for the original's type of the
/// member `name`.
pub(crate) fn original_name(name: &str) -> String {
    format!("Original_{name}")
}

/// A crossed conformer being declared: its stored closures and its requirements, the names of
/// those already met, what renames a type of the side's members to the original's, how the
/// methods with bounds of their own are handed their witnesses, and the slots of those, with what
/// ties them to the original's members.
struct Declared {
    crossings: Vec<Crossing>,
    stored: Vec<Declaration>,
    functions: Vec<Declaration>,
    seen: BTreeSet<String>,
    renames: Vec<(String, String)>,
    bounded: Bounded,
    slots: Vec<Slot>,
    slot_generics: Vec<Generic>,
    slot_requirements: Vec<Requirement>,
    /// The adapters the methods hand the original's, declared beside the conformer, and what
    /// their names begin with: the conformer of a trait whose methods adapt is its only one.
    adapters: Vec<Declaration>,
    adapter_prefix: String,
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
        // What crosses toward the original's side takes the side's type, and what crosses back
        // gives it.
        let side = match way {
            CrossingWay::Taken | CrossingWay::PlacedIn => taken.clone(),
            CrossingWay::Given | CrossingWay::PlacedBack => given.clone(),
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
            side,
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
    /// What crosses a trait object of the trait `symbol` whose methods with bounds of their own
    /// are handed their witnesses as `bounded` says, its conformer declared in the module the
    /// first time.
    pub(crate) fn crossed_object(
        &self,
        symbol: SymbolId,
        bounded: Bounded,
        span: SpanId,
    ) -> Option<CrossedObject> {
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
            bounded: bounded.clone(),
            slots: Vec::new(),
            slot_generics: Vec::new(),
            slot_requirements: Vec::new(),
            adapters: Vec::new(),
            adapter_prefix: bounded.adapter_prefix(symbol),
            span,
        };
        declared.recaster_generics(&shape);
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
        let slots = std::mem::take(&mut declared.slots);
        let slot_generics = declared.slot_generics.clone();
        let slot_requirements = declared.slot_requirements.clone();
        let key = (symbol, declared.bounded.clone());
        let known = self
            .crossed_objects
            .borrow()
            .iter()
            .position(|(held, _)| *held == key);
        let index = match known {
            Some(index) => index,
            None => {
                let index = self.crossed_objects.borrow().len();
                let mut declarations = std::mem::take(&mut declared.adapters);
                declarations.insert(0, self.crossed_declaration(&shape, declared, index)?);
                self.crossed_objects.borrow_mut().push((key, declarations));
                index
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(crossed_object_name(index));
        Some(CrossedObject {
            path,
            crossings,
            slots,
            slot_generics,
            slot_requirements,
            member_names: shape
                .associated
                .iter()
                .map(|associated| associated.name.clone())
                .collect(),
        })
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
            let met = Met {
                shape,
                method,
                opened,
                requirement: &requirement,
            };
            let function = if method.bounded {
                let trait_item = self.context.index.trait_item(shape.symbol)?;
                let bounded =
                    self.bounded_object_requirement(method, trait_item, &trait_name, span)?;
                self.crossed_bounded(&met, bounded, declared)?
            } else {
                self.crossed_method(&met, declared)?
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
                    for requirement in error_requirements() {
                        if declared.seen.insert(requirement.name.clone()) {
                            declared
                                .functions
                                .push(Declaration::Function(forwarded(requirement)));
                        }
                    }
                }
                // The view at the types the object fixes crosses the original's, and the one the
                // trait's protocol writes is the original's, as both sides write it alike.
                Inherited::Standard(standard) => {
                    let Some(viewed) = self.viewed_requirement_declaration(
                        shape,
                        supertrait,
                        standard,
                        opened,
                        ViewForm::Fixed,
                        span,
                    )?
                    else {
                        continue;
                    };
                    if !declared.seen.insert(viewed.name.clone()) {
                        continue;
                    }
                    let object = self.standard_supertrait_object(shape, supertrait, opened);
                    let function = self.crossed_viewed(viewed, object, declared);
                    declared.functions.push(Declaration::Function(function));
                    if let Some(erased) = self.viewed_requirement_declaration(
                        shape,
                        supertrait,
                        standard,
                        opened,
                        ViewForm::Erased,
                        span,
                    )? {
                        declared
                            .functions
                            .push(Declaration::Function(forwarded(erased)));
                    }
                }
                // A held supertrait's methods take the value by value, which no object is called
                // by, so its protocol requires nothing of the conformer.
                Inherited::Held => {}
                // The view of a supertrait the protocol does not refine is the original's.
                Inherited::Viewed(symbol) => {
                    let viewed =
                        self.viewed_user_requirement(shape, supertrait, symbol, opened, span)?;
                    if declared.seen.insert(viewed.name.clone()) {
                        declared
                            .functions
                            .push(Declaration::Function(forwarded(viewed)));
                    }
                }
            }
        }
        Some(())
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
            .chain(declared.slot_generics)
            .collect();
        let mut members = vec![Declaration::Stored {
            name: ORIGINAL.to_owned(),
            ty: SwiftType::Existential(Box::new(SwiftType::Named {
                path: protocol.clone(),
                arguments: originals.map(|name| SwiftType::named(&name, &[])).collect(),
            })),
        }];
        // Crossed back to the original's side, the conformer is the object it holds.
        members.push(Declaration::Computed {
            name: CROSSED_ORIGINAL.to_owned(),
            ty: erased_value(),
            get: vec![Statement::Return(Some(
                Expression::SelfValue.member(ORIGINAL),
            ))],
            set: None,
        });
        members.extend(declared.stored);
        members.extend(declared.functions);
        Some(Declaration::GenericStruct {
            name: crossed_object_name(index),
            generics,
            conforms: vec![
                SwiftType::Named {
                    path: protocol,
                    arguments: Vec::new(),
                },
                Runtime::CrossedConformer.ty(Vec::new()),
            ],
            requirements: declared.slot_requirements,
            members,
        })
    }

    /// The crossed conformers the module declares.
    pub(crate) fn crossed_object_declarations(&self) -> Vec<Declaration> {
        self.crossed_objects
            .take()
            .into_iter()
            .flat_map(|(_, declarations)| declarations)
            .collect()
    }
}

fn crossed_object_name(index: usize) -> String {
    format!("_CrossedObject{index}")
}
