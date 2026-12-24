//! The recasters a forwarding enum's values cross by where a witness converts them
//! (`items/recasters.rs`): a type of the crate's that holds an object whose trait's methods have
//! bounds of their own is made by a function handed a recaster of each of its parameters beside
//! its closures, which the object's crossed conformer reads its members through, and an
//! associated type of a recasting adapter is made of the opened witness's by the adapter's own
//! recaster of it. A type of the crate's a member holds is made by a recaster of the type's,
//! declared beside the enum, generic at the recaster of each of its parameters, that calls the
//! type's function each way.

use rydshift_ir::adt::Adt;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use std::cell::RefCell;

use super::super::leaves::opened;
use super::{Adts, Recast, Within, same_named};
use crate::SwiftCodegen;
use crate::items::recast::{Crossing, Leaf};
use crate::items::recasters::{
    Members, Recasting, RuntimeRecaster, recast_sides, recaster, recaster_crossing,
};
use crate::swift::{
    Cast, Declaration, Expression, Function, Generic, Param, Relation, Requirement, Statement,
    Type as SwiftType,
};

/// The generic parameter of a type's function that is the recaster of its parameter at
/// `position`.
pub(super) fn recaster_generic(position: usize) -> String {
    format!("Recaster{position}")
}

/// The recaster of `through`, a recasting adapter's, whose `Target` `ty` is.
pub(crate) fn through_recaster<'through>(
    ty: &SwiftType,
    through: &'through [String],
) -> Option<&'through str> {
    let SwiftType::Named { path, arguments } = ty else {
        return None;
    };
    let [recaster, target] = path.as_slice() else {
        return None;
    };
    (arguments.is_empty() && target == "Target")
        .then(|| {
            through
                .iter()
                .find(|known| *known == recaster)
                .map(String::as_str)
        })
        .flatten()
}

/// `value`, of `from`, as `to`, where one of them is an associated type of a recasting adapter
/// that a recaster of `through` makes of the other, the opened witness's: made by it, the
/// opened witness's read back by Swift's cast as the type the adapter's witness gives.
pub(super) fn through_made(
    through: &[String],
    value: Expression,
    (from, to): (&SwiftType, &SwiftType),
    crossing: Crossing,
) -> Option<Expression> {
    let cast = |value: Expression, ty: SwiftType| {
        Expression::Forced(Box::new(Expression::Cast {
            value: Box::new(value),
            ty,
            cast: Cast::Down,
        }))
    };
    if let Some(recaster) = through_recaster(from, through) {
        let back = recaster_crossing(SwiftType::named(recaster, &[]), value, true, crossing);
        return Some(cast(back, to.clone()));
    }
    let recaster = through_recaster(to, through)?;
    let (held, _) = recast_sides(recaster);
    Some(recaster_crossing(
        SwiftType::named(recaster, &[]),
        cast(value, held),
        false,
        crossing,
    ))
}

/// The recaster of each of `recast`'s parameters its function is generic at, tied to what the
/// parameter is on either side, and handed as a metatype.
pub(super) fn recaster_params(
    recast: &Recast<'_>,
    generics: &mut Vec<Generic>,
    params: &mut Vec<Param>,
    requirements: &mut Vec<Requirement>,
) {
    for (position, (from, to)) in recast.from.iter().zip(&recast.to).enumerate() {
        let name = recaster_generic(position);
        let (held, target) = recast_sides(&name);
        generics.push(Generic {
            name: name.clone(),
            conforms: Some(RuntimeRecaster::Protocol.ty(Vec::new())),
        });
        requirements.push(Requirement {
            left: held,
            relation: Relation::Same,
            right: from.clone(),
        });
        requirements.push(Requirement {
            left: target,
            relation: Relation::Same,
            right: to.clone(),
        });
        params.push(Param {
            label: None,
            name: format!("recaster{position}"),
            ty: SwiftType::Metatype(Box::new(SwiftType::named(&name, &[]))),
            inout: false,
            escaping: false,
        });
    }
}

/// The recasters of a recasting adapter, of which an associated type of the adapter is what the
/// recaster makes, and the opened witness's what the recaster's `Held` is, as a witness its own
/// requirements are handed reads them.
pub(crate) struct Through<'through> {
    pub(crate) through: &'through [String],
}

impl Recasting for Through<'_> {
    fn known(&self, held: &SwiftType, target: &SwiftType, _: Leaf<'_>) -> Option<SwiftType> {
        let toward = |recaster: &str| SwiftType::named(recaster, &[]);
        if let Some(recaster) = through_recaster(held, self.through)
            && opened(target)
        {
            let (own, _) = recast_sides(recaster);
            return Some(RuntimeRecaster::Composed.ty(vec![
                RuntimeRecaster::Inverse.ty(vec![toward(recaster)]),
                RuntimeRecaster::Cast.ty(vec![own, target.clone()]),
            ]));
        }
        let recaster = through_recaster(target, self.through).filter(|_| opened(held))?;
        let (own, _) = recast_sides(recaster);
        Some(RuntimeRecaster::Composed.ty(vec![
            RuntimeRecaster::Cast.ty(vec![held.clone(), own]),
            toward(recaster),
        ]))
    }
}

/// A crossed conformer's recasters: of its members, and of a type of the crate's that holds one,
/// declared beside the conformer.
struct Conformed<'recasting, 'codegen, 'ir> {
    members: &'recasting Members<'recasting>,
    adts: &'recasting Adts<'codegen, 'ir>,
}

impl Recasting for Conformed<'_, '_, '_> {
    fn known(&self, held: &SwiftType, target: &SwiftType, leaf: Leaf<'_>) -> Option<SwiftType> {
        self.members
            .known(held, target, leaf)
            .or_else(|| self.adts.adt_recaster(held, target, leaf, self))
    }
}

impl SwiftCodegen<'_> {
    /// What `body` makes of the recasters of a crossed conformer's members, `members`, and of the
    /// types of the crate's that hold them, and the functions and recasters of those types,
    /// named after `prefix`, which the conformer declares beside itself.
    pub(crate) fn with_crate_recasters<T>(
        &self,
        prefix: &str,
        place: SpanId,
        members: &Members<'_>,
        body: impl FnOnce(&dyn Recasting) -> Option<T>,
    ) -> Option<(T, Vec<Declaration>)> {
        let adts = Adts {
            codegen: self,
            prefix: prefix.to_owned(),
            place,
            through: Vec::new(),
            declared: RefCell::new(Vec::new()),
            recasters: RefCell::new(Vec::new()),
            functions: RefCell::new(Vec::new()),
            laid: Vec::new(),
        };
        let made = body(&Conformed {
            members,
            adts: &adts,
        })?;
        Some((made, adts.functions.take()))
    }
}

impl Recasting for Adts<'_, '_> {
    fn known(&self, held: &SwiftType, target: &SwiftType, leaf: Leaf<'_>) -> Option<SwiftType> {
        self.adt_recaster(held, target, leaf, self)
    }
}

impl Recasting for Within<'_, '_, '_> {
    fn known(&self, held: &SwiftType, target: &SwiftType, leaf: Leaf<'_>) -> Option<SwiftType> {
        self.recasters
            .iter()
            .find_map(|(from, to, recaster)| {
                if from == held && to == target {
                    Some(recaster.clone())
                } else if from == target && to == held {
                    Some(RuntimeRecaster::Inverse.ty(vec![recaster.clone()]))
                } else {
                    None
                }
            })
            .or_else(|| self.adts.adt_recaster(held, target, leaf, self))
    }
}

/// The closure that makes a value by `recaster`, toward its target or `back`, crossing as
/// `crossing`.
fn recaster_closure(recaster: &SwiftType, back: bool, crossing: Crossing) -> Expression {
    let (held, target) = (
        recaster.clone().member("Held", Vec::new()),
        recaster.clone().member("Target", Vec::new()),
    );
    let (from, to) = if back { (target, held) } else { (held, target) };
    Expression::Closure {
        params: vec![("part".to_owned(), from)],
        throws: None,
        output: to,
        body: vec![Statement::Return(Some(recaster_crossing(
            recaster.clone(),
            Expression::name("part"),
            back,
            crossing,
        )))],
    }
}

impl Adts<'_, '_> {
    /// The recaster of a value of `held`, a type of the crate's, and one of `target`, the same
    /// type at other arguments, each argument's of which `recasting` names those of the leaves:
    /// the type's recaster, declared the first time.
    fn adt_recaster(
        &self,
        held: &SwiftType,
        target: &SwiftType,
        leaf: Leaf<'_>,
        recasting: &dyn Recasting,
    ) -> Option<SwiftType> {
        let (path, helds, targets) = same_named(held, target)?;
        let function = self.function(path, Crossing::Moved)?;
        let placing = self.function(path, Crossing::Placed)?;
        let arguments: Option<Vec<SwiftType>> = helds
            .iter()
            .zip(targets)
            .map(|(held, target)| recaster(held, target, leaf, recasting))
            .collect();
        let arguments = arguments?;
        let name = format!("{}_Recaster_{}", self.prefix, path.join("_"));
        let known = self.recasters.borrow().iter().any(|known| known == path);
        if !known {
            self.recasters.borrow_mut().push(path.to_vec());
            let parts: Vec<SwiftType> = (0..helds.len())
                .map(|position| SwiftType::named(&format!("Part{position}"), &[]))
                .collect();
            let at = |side: &str| SwiftType::Named {
                path: path.to_vec(),
                arguments: parts
                    .iter()
                    .map(|part| part.clone().member(side, Vec::new()))
                    .collect(),
            };
            // Each way, of a value moved and of one in a place, whose function takes back what
            // makes each part back, moved into the place.
            let made = |back: bool, crossing: Crossing| {
                let value = if back { "target" } else { "held" };
                let function = match crossing {
                    Crossing::Moved => &function,
                    Crossing::Placed => &placing,
                };
                let mut arguments = vec![Expression::name(value)];
                for part in &parts {
                    arguments.push(recaster_closure(part, back, crossing));
                    if function.backs {
                        arguments.push(recaster_closure(part, !back, Crossing::Moved));
                    }
                }
                if function.recasts {
                    for part in &parts {
                        arguments.push(Expression::Metatype(if back {
                            RuntimeRecaster::Inverse.ty(vec![part.clone()])
                        } else {
                            part.clone()
                        }));
                    }
                }
                let (from, to) = if back {
                    (at("Target"), at("Held"))
                } else {
                    (at("Held"), at("Target"))
                };
                let name = match (crossing, back) {
                    (Crossing::Moved, false) => "made",
                    (Crossing::Moved, true) => "back",
                    (Crossing::Placed, false) => "placed",
                    (Crossing::Placed, true) => "placedBack",
                };
                Declaration::Function(Function {
                    name: name.to_owned(),
                    is_static: true,
                    generics: Vec::new(),
                    params: vec![Param {
                        label: None,
                        name: value.to_owned(),
                        ty: from,
                        inout: false,
                        escaping: false,
                    }],
                    throws: None,
                    output: to,
                    requirements: Vec::new(),
                    body: Some(vec![Statement::Return(Some(
                        Expression::name(&function.name).call(arguments),
                    ))]),
                })
            };
            let members = vec![
                Declaration::TypeAlias {
                    name: "Held".to_owned(),
                    ty: at("Held"),
                },
                Declaration::TypeAlias {
                    name: "Target".to_owned(),
                    ty: at("Target"),
                },
                made(false, Crossing::Moved),
                made(true, Crossing::Moved),
                made(false, Crossing::Placed),
                made(true, Crossing::Placed),
            ];
            self.functions.borrow_mut().push(Declaration::Witness {
                name: name.clone(),
                generics: (0..helds.len())
                    .map(|position| Generic {
                        name: format!("Part{position}"),
                        conforms: Some(RuntimeRecaster::Protocol.ty(Vec::new())),
                    })
                    .collect(),
                conforms: vec![RuntimeRecaster::Protocol.ty(Vec::new())],
                requirements: Vec::new(),
                members,
            });
        }
        Some(SwiftType::Named {
            path: vec![name],
            arguments,
        })
    }

    /// Whether a value of `adt` keeps its destructor, or holds one of a type of the crate's that
    /// does, which a made value runs over a view that makes what it reads back, or holds a view
    /// that makes it back itself, or a callable or a trait object generic over its parameters,
    /// which is handed values of the other side's to make back.
    pub(super) fn keeps_within(&self, adt: &Adt, visiting: &mut Vec<SymbolId>) -> bool {
        if self.codegen.kept_destructor_impl(adt).is_some() {
            return true;
        }
        if adt
            .fields()
            .iter()
            .flat_map(|shape| &shape.variants)
            .flat_map(|variant| &variant.fields)
            .any(|field| field.ty.mentions_parameters() && handed_values(&field.ty))
        {
            return true;
        }
        // A cell, a lock or a heap in it is a view made of what makes its value either way.
        let shape = adt.fields();
        if shape
            .iter()
            .flat_map(|shape| &shape.variants)
            .flat_map(|variant| &variant.fields)
            .any(|field| {
                self.codegen
                    .holding_projections(&adt.projections, || {
                        self.codegen.swift_type(&field.ty, None)
                    })
                    .is_some_and(|written| crate::items::recast::holds_two_way_view(&written))
            })
        {
            return true;
        }
        if visiting.contains(&adt.symbol) {
            return false;
        }
        visiting.push(adt.symbol);
        let held = RefCell::new(Vec::new());
        for field in adt
            .fields()
            .iter()
            .flat_map(|shape| &shape.variants)
            .flat_map(|variant| &variant.fields)
        {
            field.ty.replaced(&|part| {
                if let Type::Adt(symbol, _, _) = part {
                    held.borrow_mut().push(*symbol);
                }
                None
            });
        }
        let index = &self.codegen.context.index;
        let found = held
            .take()
            .into_iter()
            .filter_map(|symbol| index.adt(symbol))
            .any(|inner| self.keeps_within(inner, visiting));
        visiting.pop();
        found
    }

    /// Whether a value of `adt` holds an object of a trait of the crate's whose methods have
    /// bounds of their own, or holds one of a type of the crate's that does, whose crossed
    /// conformer reads its members through recasters.
    pub(super) fn holds_bounded(&self, adt: &Adt, visiting: &mut Vec<SymbolId>) -> bool {
        if visiting.contains(&adt.symbol) {
            return false;
        }
        visiting.push(adt.symbol);
        let held = RefCell::new(Vec::new());
        let bounded = RefCell::new(false);
        for field in adt
            .fields()
            .iter()
            .flat_map(|shape| &shape.variants)
            .flat_map(|variant| &variant.fields)
        {
            field.ty.replaced(&|part| {
                if let Type::Adt(symbol, _, _) = part {
                    held.borrow_mut().push(*symbol);
                }
                if let Type::TraitObject(object) = part
                    && self.codegen.object_bounded(object.trait_id)
                {
                    bounded.replace(true);
                }
                None
            });
        }
        let index = &self.codegen.context.index;
        let found = bounded.take()
            || held
                .take()
                .into_iter()
                .filter_map(|symbol| index.adt(symbol))
                .any(|inner| self.holds_bounded(inner, visiting));
        visiting.pop();
        found
    }
}

/// Whether `ty` holds a callable that takes values or a trait object, which is handed them.
fn handed_values(ty: &Type) -> bool {
    let found = std::cell::Cell::new(false);
    ty.replaced(&|part| {
        if matches!(part, Type::TraitObject(_))
            || matches!(part, Type::Function { params, .. } if !params.is_empty())
        {
            found.set(true);
        }
        None
    });
    found.get()
}
