//! The witness of a bound by a trait of the crate's of a value generic code holds as `Any`: an enum
//! that conforms to the trait's protocol itself, each of whose requirements opens the impl's
//! witness its `_erasedImpl` gives and calls the impl's, each value read back as the type the
//! impl's takes and what it gives made the enum's. The enum declares each associated type of the
//! protocol as the bound fixes it and `Any` otherwise, and the impl's agrees with it on every one
//! of them, where `Any` holds a value of the impl's.

mod adapters;
pub(crate) mod adts;
mod functions;
mod leaves;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::item::AssociatedTypeDeclaration;
use rydshift_ir::symbol::{SpanId, SymbolId};

use std::cell::RefCell;

use crate::swift::apart::apart_from;
use adapters::Scope;
use adts::Adts;
use adts::recasting::{Through, through_recaster};
use functions::{forwarded_function, opening};
use leaves::{
    erased_siblings, opened_leaf, opened_members, opened_siblings, renamed_leaves, sibling_members,
};

use super::enums::ERASED;
use super::erasures::erasure;
use super::{erased_value, placed, placed_bound};
use crate::SwiftCodegen;
use crate::generics::own_bound;
use crate::items::names::shim_name;
use crate::items::recasters::Recasting;
use crate::runtime::MODULE;
use crate::swift::{Declaration, Generic, Requirement, Type as SwiftType};
use crate::witnesses::associated::{associated_bound_member, bound_member};

/// The member of a forwarding enum that names the impl's witness.
pub(super) const FORWARDED: &str = "_erasedImpl";

/// The parameter of the local function each requirement opens the impl's witness as.
pub(super) const OPENED: &str = "Opened";

/// The enum a forwarding witness is: its name and what it is generic at, which an enum beside it
/// that is the witness of a supertrait or of a bound of an associated type its protocol names is
/// generic at too.
pub(super) struct Beside {
    pub(super) name: String,
    pub(super) generics: Vec<Generic>,
    pub(super) requirements: Vec<Requirement>,
    /// The witness whose associated types are the enum's where nothing fixes them, as an
    /// adapter's are the witness's it is handed: none where they are `Any`, holding the impl's.
    pub(super) unfixed: Option<SwiftType>,
    /// The recasters the enum is generic at, of a recasting adapter, each of whose `Target` is an
    /// associated type of the enum, which it makes of the opened witness's.
    pub(super) through: Vec<String>,
}

impl Beside {
    /// The enum at its own generic parameters.
    fn ty(&self) -> SwiftType {
        SwiftType::Named {
            path: vec![self.name.clone()],
            arguments: self
                .generics
                .iter()
                .map(|generic| SwiftType::named(&generic.name, &[]))
                .collect(),
        }
    }

    /// The enum of the same parameters named `name`.
    fn sibling(&self, name: String) -> Beside {
        Beside {
            name,
            generics: self.generics.clone(),
            requirements: self.requirements.clone(),
            unfixed: None,
            through: self.through.clone(),
        }
    }
}

/// What a forwarding witness declares, and the enums beside it that are the witnesses its
/// protocol names.
pub(super) struct Forwarding {
    pub(super) members: Vec<Declaration>,
    pub(super) beside: Vec<Declaration>,
}

impl SwiftCodegen<'_> {
    /// What the forwarding enum `beside` of `bound`, a bound by a trait of the crate's of
    /// `declaration`, whose protocol is `protocol`, declares: its associated types and each
    /// requirement, forwarded, beside the enums of the witnesses its protocol names.
    pub(super) fn forwarded_members(
        &self,
        declaration: &AssociatedTypeDeclaration,
        bound: &TraitRef,
        protocol: &SwiftType,
        beside: &Beside,
        place: SpanId,
    ) -> Option<Forwarding> {
        let TraitId::User(symbol) = bound.trait_id else {
            self.error(
                place,
                "rydshift: a forwarding enum of a bound by a trait of the standard library's",
            );
            return None;
        };
        let own_params = &declaration.own_params;
        let bound = placed_bound(bound, own_params);
        let projections: Vec<ProjectionEquality> = declaration
            .projections
            .iter()
            .map(|equality| ProjectionEquality {
                projection: placed(&equality.projection, own_params),
                value: placed(&equality.value, own_params),
            })
            .collect();
        let required =
            self.bound_requirements(&SwiftType::Conforming, &bound, &projections, place)?;
        // A value of the type itself is one generic code holds as `Any`.
        let mut fixed = vec![("Value".to_owned(), erased_value())];
        for requirement in required {
            if let SwiftType::Member { base, name, .. } = &requirement.left
                && **base == SwiftType::Conforming
                && name != "Value"
            {
                fixed.push((name.clone(), requirement.right));
            }
        }
        self.forwarding(symbol, protocol, &fixed, beside, place, &mut vec![symbol])
    }

    /// What the forwarding enum `beside` of the crate's trait `symbol`, whose protocol is
    /// `protocol`, declares where `fixed` gives some of its associated types, the rest `Any`.
    fn forwarding(
        &self,
        symbol: SymbolId,
        protocol: &SwiftType,
        fixed: &[(String, SwiftType)],
        beside: &Beside,
        place: SpanId,
        visiting: &mut Vec<SymbolId>,
    ) -> Option<Forwarding> {
        let Some((trait_item, own)) = self
            .context
            .index
            .trait_item(symbol)
            .and_then(|trait_item| Some((trait_item, own_bound(trait_item)?)))
        else {
            self.error(
                place,
                "rydshift: a bound by a trait the crate does not have",
            );
            return None;
        };
        let requirements = self.trait_scoped(trait_item, own, || {
            self.protocol_requirements(trait_item, own, place)
        })?;
        // The trait each witness the protocol names is of: a supertrait's, and a bound of an
        // associated type's.
        let mut witnessed: Vec<(String, TraitId)> = trait_item
            .generics
            .bounds
            .iter()
            .enumerate()
            .filter(|(position, _)| *position != own)
            .map(|(position, bound)| (bound_member(position), bound.trait_id))
            .collect();
        for declaration in &trait_item.associated_types {
            let Some(name) = self.associated_name(&declaration.id) else {
                continue;
            };
            witnessed.extend(
                declaration
                    .bounds
                    .iter()
                    .enumerate()
                    .map(|(position, bound)| {
                        (associated_bound_member(&name, position), bound.trait_id)
                    }),
            );
        }
        let mut names = Vec::new();
        let mut aliases = Vec::new();
        for requirement in &requirements {
            if let Declaration::AssociatedType {
                name,
                conforms: None,
                ..
            } = requirement
            {
                let ty = fixed
                    .iter()
                    .find(|(known, _)| known == name)
                    .map(|(_, ty)| ty.clone())
                    .or_else(|| {
                        beside
                            .unfixed
                            .clone()
                            .map(|witness| witness.member(name, Vec::new()))
                    })
                    .unwrap_or_else(erased_value);
                names.push(name.clone());
                aliases.push((name.clone(), ty));
            }
        }
        let expanded = |ty: &SwiftType| {
            renamed_leaves(ty, &names, &|name: &str| {
                aliases
                    .iter()
                    .find(|(alias, _)| alias == name)
                    .map_or_else(erased_value, |(_, ty)| ty.clone())
            })
        };
        let mut members: Vec<Declaration> = aliases
            .iter()
            .map(|(name, ty)| Declaration::TypeAlias {
                name: name.clone(),
                ty: ty.clone(),
            })
            .collect();
        let mut enums = Vec::new();
        // What each witness enum beside it declares its associated types as.
        let mut sibling_aliases: Vec<(String, Vec<(String, SwiftType)>)> = Vec::new();
        for requirement in &requirements {
            let Declaration::AssociatedType {
                name,
                conforms: Some(member_protocol),
                requirements: clauses,
                ..
            } = requirement
            else {
                continue;
            };
            // What the protocol asks of the witness's associated types, in the enum's terms.
            let base = SwiftType::named(name, &[]);
            let member_fixed: Vec<(String, SwiftType)> = clauses
                .iter()
                .filter_map(|clause| match &clause.left {
                    SwiftType::Member { base: of, name, .. } if **of == base => {
                        Some((name.clone(), expanded(&clause.right)))
                    }
                    SwiftType::Named { .. }
                    | SwiftType::Member { .. }
                    | SwiftType::Tuple(_)
                    | SwiftType::Metatype(_)
                    | SwiftType::Function { .. }
                    | SwiftType::Conforming
                    | SwiftType::Any
                    | SwiftType::Existential(_)
                    | SwiftType::Opaque(_) => None,
                })
                .collect();
            let member_beside = beside.sibling(format!("{}_{name}", beside.name));
            let trait_id = witnessed
                .iter()
                .find(|(known, _)| known == name)
                .map(|(_, trait_id)| *trait_id);
            let (conforms, mut declared, opened_as) = match (trait_id, trait_id.and_then(erasure)) {
                (Some(trait_id), Some(shape)) => {
                    // What the protocol fixes of the witness, by its path from it.
                    let fixed_at = |path: &[&str]| {
                        let wanted = path
                            .iter()
                            .fold(base.clone(), |ty, name| ty.member(name, Vec::new()));
                        clauses
                            .iter()
                            .find(|clause| clause.left == wanted)
                            .map(|clause| expanded(&clause.right))
                    };
                    if let Some(unmet) = shape.unmet(fixed_at) {
                        return self.unsupported(
                            Some(place),
                            &format!(
                                "a bound of an associated type generic over parameters of its own by a trait of the crate's whose protocol names a witness of `{trait_id:?}` {unmet}, reached through a type parameter"
                            ),
                        );
                    }
                    let found = |path: &[&str]| fixed_at(path).unwrap_or_else(erased_value);
                    let mut declared = vec![Declaration::TypeAlias {
                        name: "Value".to_owned(),
                        ty: found(&["Value"]),
                    }];
                    for name in shape.types {
                        declared.push(Declaration::TypeAlias {
                            name: (*name).to_owned(),
                            ty: found(&[name]),
                        });
                    }
                    for member in shape.members {
                        let mut arguments = vec![SwiftType::Conforming];
                        arguments
                            .extend(member.types.iter().map(|name| found(&[member.name, name])));
                        declared.push(Declaration::TypeAlias {
                            name: member.name.to_owned(),
                            ty: SwiftType::Named {
                                path: vec![MODULE.to_owned(), member.runtime.to_owned()],
                                arguments,
                            },
                        });
                    }
                    (
                        self.erased_protocol(member_protocol, place)?,
                        declared,
                        ERASED,
                    )
                }
                (Some(TraitId::User(inner)), None) if !visiting.contains(&inner) => {
                    visiting.push(inner);
                    let nested = self.forwarding(
                        inner,
                        member_protocol,
                        &member_fixed,
                        &member_beside,
                        place,
                        visiting,
                    );
                    visiting.pop();
                    let nested = nested?;
                    enums.extend(nested.beside);
                    (member_protocol.clone(), nested.members, FORWARDED)
                }
                (Some(_) | None, _) => {
                    return self.unsupported(
                        Some(place),
                        "a bound of an associated type generic over parameters of its own by a trait of the crate's whose protocol names the witness of a trait no erased witness forwards to, or of the trait itself again, reached through a type parameter",
                    );
                }
            };
            sibling_aliases.push((
                name.clone(),
                declared
                    .iter()
                    .filter_map(|declaration| {
                        if let Declaration::TypeAlias { name, ty } = declaration {
                            Some((name.clone(), ty.clone()))
                        } else {
                            None
                        }
                    })
                    .collect(),
            ));
            declared.push(opening(opened_as, protocol, beside, name, member_protocol));
            members.push(Declaration::TypeAlias {
                name: name.clone(),
                ty: member_beside.ty(),
            });
            enums.push(Declaration::Witness {
                name: member_beside.name.clone(),
                generics: member_beside.generics.clone(),
                conforms: vec![conforms],
                requirements: member_beside.requirements.clone(),
                members: declared,
            });
        }
        // What a witness beside it gives is what the opened impl's witness of the same gives.
        let siblings: Vec<String> = sibling_aliases
            .iter()
            .map(|(sibling, _)| sibling.clone())
            .collect();
        let at_opened = |ty: &SwiftType| {
            opened_siblings(
                &opened_members(&renamed_leaves(ty, &names, &|name: &str| {
                    SwiftType::named(OPENED, &[name])
                })),
                &siblings,
            )
        };
        // The trait of each witness protocol the trait's methods are handed, which a where-clause
        // of one may fix by the protocol's associated types.
        let mut traits = Vec::new();
        for method in &trait_item.methods {
            for bound in &method.generics.bounds {
                if self.witnessed(bound) {
                    traits.push((
                        self.witness_protocol(bound.trait_id, place)?,
                        bound.trait_id,
                    ));
                }
            }
        }
        // An associated type a recaster of the enum's makes is no leaf Swift casts.
        let leaf = |from: &SwiftType, to: &SwiftType| {
            opened_leaf(from, to)
                && through_recaster(from, &beside.through).is_none()
                && through_recaster(to, &beside.through).is_none()
        };
        // A recasting adapter's own adapters read each value through its recasters too.
        let through = Through {
            through: &beside.through,
        };
        let recasting: Option<&dyn Recasting> = if beside.through.is_empty() {
            None
        } else {
            Some(&through)
        };
        // A type a witness beside it gives is what that witness declares it as, a value of which
        // the opened impl's casts as a value of the enum's own associated types; one it declares
        // `Any`, at any depth, is `Any`, which holds a value uncast.
        let side = |ty: &SwiftType| {
            erased_siblings(
                &sibling_members(&expanded(ty), &sibling_aliases),
                &sibling_aliases,
            )
        };
        let scope = Scope {
            at_opened: &at_opened,
            at_side: &expanded,
            leaf: &leaf,
            traits: &traits,
            recasting,
            place,
        };
        // A struct or an enum of the crate's a requirement takes or gives is made again of its
        // fields recast.
        let adts = Adts {
            codegen: self,
            prefix: beside.name.clone(),
            place,
            through: beside.through.clone(),
            declared: RefCell::new(Vec::new()),
            recasters: RefCell::new(Vec::new()),
            functions: RefCell::new(Vec::new()),
            laid: Vec::new(),
        };
        for (index, requirement) in requirements.iter().enumerate() {
            let Declaration::Function(function) = requirement else {
                continue;
            };
            // Its own generics are named apart from the enum's, which they would shadow.
            let function = &apart_from(function, &beside.generics);
            // The method the requirement is, or the shim of a method's that hands no location;
            // none for one the protocol declares of its own, as a generic associated type's glue
            // or witness, whose values cross as they are moved.
            let method = trait_item.methods.iter().find(|method| {
                self.symbol_name(method.symbol)
                    .is_some_and(|name| name == function.name || shim_name(&name) == function.name)
            });
            // A requirement whose own where-clause fixes what a witness it is handed gives by the
            // protocol's associated types hands the impl's an adapter of it at the opened
            // witness's.
            let prefix = format!("{}_{index}", beside.name);
            let adapted = self.adapted_witnesses(function, &prefix, &scope, visiting)?;
            enums.extend(adapted.declared);
            let Some(forwarded) = forwarded_function(
                (function, method),
                protocol,
                &side,
                &at_opened,
                &adapted.handed,
                (&leaf, &adts),
            ) else {
                return self.unsupported(
                    Some(place),
                    "a bound of an associated type generic over parameters of its own by a trait of the crate's with a method that takes or gives a value of the trait's associated types inside a type no value of which is made again as the other side holds it, reached through a type parameter",
                );
            };
            members.push(Declaration::Function(forwarded));
        }
        enums.extend(adts.functions.take());
        Some(Forwarding {
            members,
            beside: enums,
        })
    }
}
