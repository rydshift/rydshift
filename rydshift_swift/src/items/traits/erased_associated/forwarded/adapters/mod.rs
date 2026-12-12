//! The witnesses a forwarding enum's requirement hands the impl's where its where-clause fixes what
//! a witness it is handed gives by the protocol's associated types: the enum's associated types
//! are not the opened witness's, so each such witness is handed as an adapter, an enum generic at
//! the witness handed and at the opened witness's types, that forwards to it what the impl's
//! asks, each value read back as the type the witness handed takes. A crossed conformer whose
//! methods adapt hands the original's the same of each witness its caller hands it, at the
//! original's members (`objects/declaration/crossed/bounded.rs`), and where Swift's cast makes
//! no value of the one the other, a recasting adapter, which reads each value through the
//! recaster of its type (`items/recasters.rs`).

mod kinds;

use rydshift_ir::call::TraitId;
use rydshift_ir::symbol::{SpanId, SymbolId};

use super::super::erased_result;
use super::super::erasures::erasure;
use crate::SwiftCodegen;
use crate::items::recast::{Leaf, cast};
use crate::items::recasters::{Recasting, RuntimeRecaster, recaster};
use crate::runtime::Runtime;
use crate::swift::{
    Declaration, Expression, Function, Generic, Relation, Requirement, Statement, Type as SwiftType,
};

/// The generic parameter of an adapter that is the witness it is handed.
const HANDED: &str = "Handed";

/// Where a requirement whose witnesses are adapted is written: `at_opened` writes a type of the
/// side the requirement is called at as the other side's, the opened witness's or the original
/// object's, and `traits` names the trait of each witness protocol the requirement is handed.
/// Where the adapters read each value through a recaster, `recasting` names those of the leaves.
pub(super) struct Scope<'scope> {
    pub(super) at_opened: &'scope dyn Fn(&SwiftType) -> SwiftType,
    /// A type of the requirement as the side it is called at holds it.
    pub(super) at_side: &'scope dyn Fn(&SwiftType) -> SwiftType,
    /// The leaves of a type one side holds that Swift casts the other's.
    pub(super) leaf: Leaf<'scope>,
    pub(super) traits: &'scope [(SwiftType, TraitId)],
    pub(super) recasting: Option<&'scope dyn Recasting>,
    pub(super) place: SpanId,
}

/// What a requirement hands the impl's in place of the witnesses its where-clause fixes by the
/// protocol's associated types, by the name of the parameter each is handed as, and the adapters
/// declared for them.
#[derive(Default)]
pub(crate) struct Adapted {
    pub(crate) handed: Vec<(String, Expression)>,
    pub(crate) declared: Vec<Declaration>,
}

/// What a clause fixes an associated type of a witness to: its name, and what it is on the side
/// the requirement is called at and at the opened witness's types.
struct Fixed {
    name: String,
    side: SwiftType,
    opened: SwiftType,
}

impl Fixed {
    /// The recaster of what the clause fixes, from the side's type to the opened witness's, of
    /// which `recasting` names the recasters of the leaves and Swift casts each of `leaf`.
    fn recaster(&self, recasting: &dyn Recasting, leaf: Leaf<'_>) -> Option<SwiftType> {
        recaster(&self.side, &self.opened, leaf, recasting)
    }
}

/// The adapter of a witness being declared: its name, the protocol it conforms to, the witness
/// handed, and what the requirement's clauses fix of the witness.
struct Adapter<'fixed> {
    name: String,
    conforms: SwiftType,
    witness: SwiftType,
    fixed: &'fixed [Fixed],
}

/// The generic parameter of an adapter that is what the clauses fix its associated type `name`
/// to, or one of a witness of a supertrait by its path, `Bound0.Item`.
fn fixed_parameter(name: &str) -> String {
    format!("Fixed_{}", name.replace('.', "_"))
}

/// Whether `ty` names `generic`, a generic parameter, anywhere.
fn names_generic(ty: &SwiftType, generic: &str) -> bool {
    match ty {
        SwiftType::Named { path, arguments } => {
            path.first().is_some_and(|root| root == generic)
                || arguments.iter().any(|part| names_generic(part, generic))
        }
        SwiftType::Member {
            base, arguments, ..
        } => {
            names_generic(base, generic)
                || arguments.iter().any(|part| names_generic(part, generic))
        }
        SwiftType::Tuple(parts) | SwiftType::Opaque(parts) => {
            parts.iter().any(|part| names_generic(part, generic))
        }
        SwiftType::Metatype(inner) | SwiftType::Existential(inner) => names_generic(inner, generic),
        SwiftType::Function { params, output, .. } => {
            params.iter().any(|part| names_generic(part, generic)) || names_generic(output, generic)
        }
        SwiftType::Conforming | SwiftType::Any => false,
    }
}

/// The witness generic parameter and associated type `left` names, where it is a member of one of
/// `function`'s generic parameters that conforms to a protocol: the associated type by its path
/// from the witness, `Item`, or `Bound0.Item` of one of a witness of a supertrait it names.
fn witness_member<'clause>(
    left: &'clause SwiftType,
    function: &Function,
) -> Option<(&'clause str, String)> {
    let SwiftType::Member {
        base,
        name,
        arguments,
    } = left
    else {
        return None;
    };
    if !arguments.is_empty() {
        return None;
    }
    match base.as_ref() {
        SwiftType::Named {
            path,
            arguments: base_arguments,
        } => {
            let [generic] = path.as_slice() else {
                return None;
            };
            let conforming = function
                .generics
                .iter()
                .any(|declared| declared.name == *generic && declared.conforms.is_some());
            (base_arguments.is_empty() && conforming).then(|| (generic.as_str(), name.clone()))
        }
        SwiftType::Member { .. } => {
            let (generic, member) = witness_member(base, function)?;
            Some((generic, format!("{member}.{name}")))
        }
        SwiftType::Tuple(_)
        | SwiftType::Metatype(_)
        | SwiftType::Function { .. }
        | SwiftType::Conforming
        | SwiftType::Any
        | SwiftType::Existential(_)
        | SwiftType::Opaque(_) => None,
    }
}

/// The glue generic, the witness generic and the member of it `clause` ties, where it says the
/// glue is of what one of `function`'s witnesses gives: `G.Value == W.Item`.
fn adapted_glue<'clause>(
    clause: &'clause Requirement,
    function: &Function,
) -> Option<(&'clause str, &'clause str, String)> {
    let (glue, value) = witness_member(&clause.left, function)?;
    let (witness, member) = witness_member(&clause.right, function)?;
    let is_glue = function.generics.iter().any(|declared| {
        declared.name == glue && declared.conforms == Some(Runtime::DropGlue.ty(Vec::new()))
    });
    (matches!(clause.relation, Relation::Same) && value == "Value" && is_glue && glue != witness)
        .then_some((glue, witness, member))
}

/// The member `name` of an adapter that gives the witness it is handed, of `protocol`.
fn handed_member(name: &str, protocol: &SwiftType) -> Declaration {
    Declaration::StaticComputed {
        name: name.to_owned(),
        ty: erased_result(protocol.clone()),
        get: vec![Statement::Return(Some(Expression::Metatype(
            SwiftType::named(HANDED, &[]),
        )))],
        set: None,
    }
}

impl SwiftCodegen<'_> {
    /// What a crossed conformer's requirement `function`, of a method with bounds of its own whose
    /// witnesses are of `traits`, hands the original's in place of each witness its where-clause
    /// ties to a member of the object, of which `renames` writes each as the original's: an
    /// adapter of it at the original's members, each named after `prefix`, which reads each value
    /// through the recaster of its type where `recasting` names those of the leaves.
    pub(crate) fn adapted_requirement(
        &self,
        function: &Function,
        prefix: &str,
        renames: &[(String, String)],
        traits: &[(SwiftType, TraitId)],
        recasting: Option<&dyn Recasting>,
        place: SpanId,
    ) -> Option<Adapted> {
        let scope = Scope {
            at_opened: &|ty: &SwiftType| ty.renamed(renames),
            at_side: &SwiftType::clone,
            leaf: &|_, _| false,
            traits,
            recasting,
            place,
        };
        self.adapted_witnesses(function, prefix, &scope, &mut Vec::new())
    }

    /// What the requirement `function`, of the enum whose adapters are named after `prefix`,
    /// hands the impl's in place of each witness its where-clause fixes by the protocol's
    /// associated types.
    pub(super) fn adapted_witnesses(
        &self,
        function: &Function,
        prefix: &str,
        scope: &Scope<'_>,
        visiting: &mut Vec<SymbolId>,
    ) -> Option<Adapted> {
        let place = scope.place;
        let mut by_witness: Vec<(String, Vec<Fixed>)> = Vec::new();
        for clause in &function.requirements {
            let opened_left = (scope.at_opened)(&clause.left);
            let opened_right = (scope.at_opened)(&clause.right);
            if opened_left == clause.left && opened_right == clause.right {
                continue;
            }
            let Some((generic, name)) = witness_member(&clause.left, function).filter(|_| {
                matches!(clause.relation, Relation::Same) && opened_left == clause.left
            }) else {
                return self.unnamed_member(place);
            };
            let fixed = Fixed {
                name,
                side: (scope.at_side)(&clause.right),
                opened: opened_right,
            };
            match by_witness.iter_mut().find(|(known, _)| known == generic) {
                Some((_, types)) => types.push(fixed),
                None => by_witness.push((generic.to_owned(), vec![fixed])),
            }
        }
        // A witness a clause ties a member of to one an adapted witness's clause fixes is adapted
        // at the same: `Tally: Sum<<P as IntoIterator>::Item>` adapts `Sum` with `IntoIterator`.
        loop {
            let mut tied = Vec::new();
            for clause in &function.requirements {
                if !matches!(clause.relation, Relation::Same) {
                    continue;
                }
                for (one, other) in [(&clause.left, &clause.right), (&clause.right, &clause.left)] {
                    let (Some((generic, name)), Some((adapted, member))) = (
                        witness_member(one, function),
                        witness_member(other, function),
                    ) else {
                        continue;
                    };
                    if by_witness.iter().any(|(known, _)| known == generic) {
                        continue;
                    }
                    let fixed = by_witness
                        .iter()
                        .find(|(known, _)| known == adapted)
                        .and_then(|(_, fixed)| fixed.iter().find(|fixed| fixed.name == member));
                    if let Some(fixed) = fixed {
                        tied.push((
                            generic.to_owned(),
                            Fixed {
                                name,
                                side: fixed.side.clone(),
                                opened: fixed.opened.clone(),
                            },
                        ));
                    }
                }
            }
            if tied.is_empty() {
                break;
            }
            for (generic, fixed) in tied {
                match by_witness.iter_mut().find(|(known, _)| *known == generic) {
                    Some((_, types)) if types.iter().all(|known| known.name != fixed.name) => {
                        types.push(fixed);
                    }
                    Some(_) => {}
                    None => by_witness.push((generic, vec![fixed])),
                }
            }
        }
        // Glue of what an adapted witness gives is the adapter's glue of the same: the glue handed
        // where the adapter gives what the witness does, and read back at what a clause fixes.
        let mut glued = Vec::new();
        for clause in &function.requirements {
            let Some((glue, witness, member)) = adapted_glue(clause, function) else {
                continue;
            };
            let Some((_, fixed)) = by_witness.iter().find(|(known, _)| known == witness) else {
                continue;
            };
            if by_witness.iter().any(|(known, _)| known == glue) {
                continue;
            }
            let sides = fixed
                .iter()
                .find(|fixed| fixed.name == *member)
                .map(|fixed| (fixed.side.clone(), fixed.opened.clone()));
            glued.push((clause, glue.to_owned(), sides));
        }
        for (_, glue, sides) in &glued {
            if let Some((side, opened)) = sides {
                by_witness.push((
                    glue.clone(),
                    vec![Fixed {
                        name: "Value".to_owned(),
                        side: side.clone(),
                        opened: opened.clone(),
                    }],
                ));
            }
        }
        // A witness adapted is handed as the adapter, which no other clause can name in its place.
        for clause in &function.requirements {
            if glued
                .iter()
                .any(|(known, _, _)| std::ptr::eq(*known, clause))
            {
                continue;
            }
            // A clause tying what adapters recast to each other holds of the adapters, each made
            // of what it adapts, which the clause ties, as one naming what an adapter passes on as
            // the handed witness gives it does; one tying what an adapter recasts to what a witness
            // handed as it is gives cannot.
            // The witnesses of supertraits the erased witness of `generic`'s trait names, which
            // its adapter makes of the handed witness's, as it does every type it fixes.
            let witness_members = |generic: &str| -> Vec<&'static str> {
                function
                    .generics
                    .iter()
                    .find(|declared| declared.name == generic)
                    .and_then(|declared| declared.conforms.as_ref())
                    .and_then(|conforms| {
                        scope
                            .traits
                            .iter()
                            .find(|(protocol, _)| protocol == conforms)
                    })
                    .and_then(|(_, trait_id)| erasure(*trait_id))
                    .map_or_else(Vec::new, |shape| {
                        shape.members.iter().map(|member| member.name).collect()
                    })
            };
            let recast = |side: &SwiftType| match witness_member(side, function) {
                Some((generic, member)) => by_witness.iter().any(|(known, fixed)| {
                    known == generic
                        && (witness_members(generic).contains(&member.as_str())
                            || fixed.iter().any(|fixed| {
                                fixed.name == member
                                    || fixed
                                        .name
                                        .strip_prefix(member.as_str())
                                        .is_some_and(|rest| rest.starts_with('.'))
                            }))
                }),
                None => by_witness
                    .iter()
                    .any(|(known, _)| names_generic(side, known)),
            };
            let witnessed = |side: &SwiftType| {
                function.generics.iter().any(|generic: &Generic| {
                    generic.conforms.is_some() && names_generic(side, &generic.name)
                })
            };
            let mixed =
                (recast(&clause.left) && witnessed(&clause.right) && !recast(&clause.right))
                    || (recast(&clause.right) && witnessed(&clause.left) && !recast(&clause.left));
            if mixed {
                return self.unsupported(
                    Some(place),
                    "a bound of an associated type generic over parameters of its own by a trait of the crate's with a method whose where-clause ties a witness that gives the trait's associated types to another, reached through a type parameter",
                );
            }
        }
        let mut adapted = Adapted::default();
        for (generic, fixed) in by_witness {
            let Some(conforms) = function
                .generics
                .iter()
                .find(|declared| declared.name == generic)
                .and_then(|declared| declared.conforms.clone())
            else {
                continue;
            };
            let witness = SwiftType::named(&generic, &[]);
            let Some(param) = function
                .params
                .iter()
                .find(|param| param.ty == SwiftType::Metatype(Box::new(witness.clone())))
            else {
                self.error(
                    place,
                    "rydshift: a witness a requirement is generic at and not handed",
                );
                return None;
            };
            let name = format!("{prefix}_{generic}");
            // A witness each of whose fixed types Swift casts either way is adapted by the cast,
            // which every trait's erased witness forwards by.
            let castable = fixed.iter().all(|fixed| {
                cast(&fixed.side, &fixed.opened, scope.leaf)
                    && cast(&fixed.opened, &fixed.side, scope.leaf)
            });
            let cast_scope = Scope {
                at_opened: scope.at_opened,
                at_side: scope.at_side,
                leaf: scope.leaf,
                traits: scope.traits,
                recasting: None,
                place,
            };
            let scope = if castable { &cast_scope } else { scope };
            let handed = if conforms == Runtime::DropGlue.ty(Vec::new()) {
                // Glue is the runtime's of the value it reads back.
                let Some(value) = fixed.iter().find(|fixed| fixed.name == "Value") else {
                    self.error(
                        place,
                        "rydshift: glue a where-clause fixes other than its value",
                    );
                    return None;
                };
                match scope.recasting {
                    Some(recasting) => {
                        let Some(through) = value.recaster(recasting, scope.leaf) else {
                            return self.unrecast(place);
                        };
                        RuntimeRecaster::Glue.ty(vec![witness, through])
                    }
                    None => Runtime::RecastGlue.ty(vec![witness, value.opened.clone()]),
                }
            } else {
                let Some(trait_id) = scope
                    .traits
                    .iter()
                    .find(|(protocol, _)| *protocol == conforms)
                    .map(|(_, trait_id)| *trait_id)
                else {
                    self.error(
                        place,
                        "rydshift: a witness a requirement is handed of a protocol none of the trait's methods is",
                    );
                    return None;
                };
                let adapter = Adapter {
                    name,
                    conforms,
                    witness,
                    fixed: &fixed,
                };
                let (declared, handed) = match trait_id {
                    TraitId::Std(_) => self.standard_adapter(&adapter, trait_id, scope)?,
                    TraitId::User(symbol) => {
                        self.crate_adapter(&adapter, symbol, scope, visiting)?
                    }
                };
                adapted.declared.extend(declared);
                handed
            };
            adapted
                .handed
                .push((param.name.clone(), Expression::Metatype(handed)));
        }
        Some(adapted)
    }

    /// Where a clause names the trait's associated types other than as what a witness gives.
    fn unnamed_member<T>(&self, place: SpanId) -> Option<T> {
        self.unsupported(
            Some(place),
            "a bound of an associated type generic over parameters of its own by a trait of the crate's with a method whose where-clause names the trait's associated types other than as what a witness it is handed gives, reached through a type parameter",
        )
    }

    /// Where no recaster makes what a clause fixes of a witness one of the other side's.
    fn unrecast<T>(&self, place: SpanId) -> Option<T> {
        self.unsupported(
            Some(place),
            "a bound of an associated type generic over parameters of its own by a trait of the crate's with a method that takes or gives a trait object whose trait's methods have bounds of their own, whose where-clauses fix what a witness gives at a type no recaster makes again as the other side holds it, reached through a type parameter",
        )
    }
}
