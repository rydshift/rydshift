//! The adapter of a witness of a trait of the standard library's, the runtime's erased witness of
//! it or, where the adapter reads each value through a recaster, its recasting witness
//! (`lang/erased/RecastingWitnesses.swift`, `RecastingIterators.swift`), and of one of the
//! crate's, an enum that forwards to it. What a clause fixes of the witness of a supertrait the
//! protocol names, the items of an iterator trait's impl of `Iterator`, is given as that member's
//! (`Erasure::held`).

use rydshift_ir::call::TraitId;
use rydshift_ir::symbol::SymbolId;

use super::super::super::enums::ERASED;
use super::super::super::erasures::erasure;
use super::super::{Beside, FORWARDED};
use super::{Adapter, Fixed, HANDED, Scope, fixed_parameter, handed_member};
use crate::SwiftCodegen;
use crate::items::recasters::{Recasting, RuntimeRecaster, recast_sides};
use crate::runtime::MODULE;
use crate::swift::{Declaration, Generic, Relation, Requirement, Type as SwiftType};
use crate::witnesses::associated::associated_bound_member;

/// The recasting witness of `conforms`, a witness protocol of the runtime's.
fn recasting_path(conforms: &SwiftType) -> Option<Vec<String>> {
    let SwiftType::Named { path, .. } = conforms else {
        return None;
    };
    let [module, protocol] = path.as_slice() else {
        return None;
    };
    let name = protocol.strip_suffix("Witness")?;
    (module == MODULE).then(|| vec![MODULE.to_owned(), format!("Recasting{name}")])
}

/// `witness`'s member at `path`, dotted from it: `Bound0.Item`.
fn member_path(witness: &SwiftType, path: &str) -> SwiftType {
    path.split('.')
        .fold(witness.clone(), |base, name| base.member(name, Vec::new()))
}

/// The generic parameter of a recasting adapter of a crate's trait that makes its associated type
/// `name` the one the witness handed gives.
fn through_name(name: &str) -> String {
    format!("Through_{name}")
}

/// The recaster of each of `fixed`, of which `recasting` names those of the leaves and Swift
/// casts each `scope` says.
fn recasters(
    fixed: &[Fixed],
    scope: &Scope<'_>,
    recasting: &dyn Recasting,
) -> Option<Vec<SwiftType>> {
    fixed
        .iter()
        .map(|fixed| fixed.recaster(recasting, scope.leaf))
        .collect()
}

impl SwiftCodegen<'_> {
    /// The adapter of a witness of `adapter.conforms`, the protocol of `trait_id`, a trait of the
    /// standard library's, and its type: the runtime's erased witness of it declared as
    /// `adapter.name`, whose `erased` is the witness handed, each associated type `adapter.fixed`
    /// names what it gives and every other the handed witness's; or, where `scope` reads each
    /// value through a recaster, the runtime's recasting witness of it.
    pub(super) fn standard_adapter(
        &self,
        adapter: &Adapter<'_>,
        trait_id: TraitId,
        scope: &Scope<'_>,
    ) -> Option<(Vec<Declaration>, SwiftType)> {
        let Adapter {
            name,
            conforms,
            witness,
            fixed,
        } = adapter;
        let place = scope.place;
        let Some(shape) = erasure(trait_id) else {
            return self.unsupported(
                Some(place),
                &format!(
                    "a bound of an associated type generic over parameters of its own by a trait of the crate's with a method whose where-clause fixes what a witness of `{trait_id:?}` gives by the trait's associated types, reached through a type parameter"
                ),
            );
        };
        // A clause fixes what a witness of a supertrait gives only where the bound holds it.
        if fixed
            .iter()
            .any(|fixed| fixed.name.contains('.') && !shape.held.contains(&fixed.name.as_str()))
        {
            return self.unnamed_member(place);
        }
        if let Some(unknown) = fixed.iter().find(|fixed| {
            fixed.name != "Value"
                && !shape.types.contains(&fixed.name.as_str())
                && !shape.held.contains(&fixed.name.as_str())
        }) {
            self.error(
                place,
                format!(
                    "rydshift: a where-clause fixes `{}`, which the erased witness of its trait does not declare",
                    unknown.name
                ),
            );
            return None;
        }
        if let Some(recasting) = scope.recasting {
            let (TraitId::Std(_), Some(path)) = (trait_id, recasting_path(conforms)) else {
                self.error(
                    place,
                    "rydshift: a recasting witness of a protocol that is none of the runtime's",
                );
                return None;
            };
            let mut arguments = vec![witness.clone()];
            for associated in std::iter::once("Value")
                .chain(shape.types.iter().copied())
                .chain(shape.held.iter().copied())
            {
                arguments.push(match fixed.iter().find(|fixed| fixed.name == associated) {
                    Some(fixed) => match fixed.recaster(recasting, scope.leaf) {
                        Some(made) => made,
                        None => return self.unrecast(place),
                    },
                    None => RuntimeRecaster::Same.ty(vec![member_path(witness, associated)]),
                });
            }
            return Some((Vec::new(), SwiftType::Named { path, arguments }));
        }
        let mut generics = vec![Generic {
            name: HANDED.to_owned(),
            conforms: Some(conforms.clone()),
        }];
        let mut members = Vec::new();
        let mut arguments = vec![witness.clone()];
        // What the clauses fix of a member's is a parameter of the adapter, which the member's
        // erased witness is generic at in place of the handed witness's.
        let mut held = Vec::new();
        for path in shape.held {
            if let Some(fixed) = fixed.iter().find(|fixed| fixed.name == *path) {
                let parameter = fixed_parameter(path);
                generics.push(Generic {
                    name: parameter.clone(),
                    conforms: None,
                });
                arguments.push(fixed.opened.clone());
                held.push((*path, SwiftType::named(&parameter, &[])));
            }
        }
        for associated in std::iter::once("Value").chain(shape.types.iter().copied()) {
            let ty = match fixed.iter().find(|fixed| fixed.name == associated) {
                Some(fixed) => {
                    let parameter = fixed_parameter(associated);
                    generics.push(Generic {
                        name: parameter.clone(),
                        conforms: None,
                    });
                    arguments.push(fixed.opened.clone());
                    SwiftType::named(&parameter, &[])
                }
                None => SwiftType::named(HANDED, &[associated]),
            };
            members.push(Declaration::TypeAlias {
                name: associated.to_owned(),
                ty,
            });
        }
        for member in shape.members {
            // The witness of a bound of a type the adapter leaves the handed witness's is the
            // handed witness's own, which steps that type.
            let unfixed = shape.types.iter().any(|associated| {
                !fixed.iter().any(|fixed| fixed.name == *associated)
                    && (0..shape.members.len()).any(|position| {
                        member.name == associated_bound_member(associated, position)
                    })
            });
            if unfixed {
                members.push(Declaration::TypeAlias {
                    name: member.name.to_owned(),
                    ty: SwiftType::named(HANDED, &[member.name]),
                });
                continue;
            }
            let mut member_arguments = vec![SwiftType::Conforming];
            member_arguments.extend(member.types.iter().map(|name| {
                let path = format!("{}.{name}", member.name);
                held.iter().find(|(held, _)| *held == path).map_or_else(
                    || SwiftType::named(HANDED, &[member.name, name]),
                    |(_, parameter)| parameter.clone(),
                )
            }));
            members.push(Declaration::TypeAlias {
                name: member.name.to_owned(),
                ty: SwiftType::Named {
                    path: vec![MODULE.to_owned(), member.runtime.to_owned()],
                    arguments: member_arguments,
                },
            });
        }
        members.push(handed_member(ERASED, conforms));
        Some((
            vec![Declaration::Witness {
                name: name.clone(),
                generics,
                conforms: vec![self.erased_protocol(conforms, place)?],
                requirements: Vec::new(),
                members,
            }],
            SwiftType::Named {
                path: vec![name.clone()],
                arguments,
            },
        ))
    }

    /// The adapter `adapter.name` of a witness of `adapter.conforms`, the protocol of the crate's
    /// trait `symbol`, and its type: an enum that conforms to it, forwarding each requirement to
    /// the witness handed, each associated type `adapter.fixed` names what it gives and every
    /// other the handed witness's, beside the enums of the witnesses its protocol names. Where
    /// `scope` reads each value through a recaster, the enum is generic at a recaster of each
    /// associated type fixed, which makes the witness's what the enum's is.
    pub(super) fn crate_adapter(
        &self,
        adapter: &Adapter<'_>,
        symbol: SymbolId,
        scope: &Scope<'_>,
        visiting: &mut Vec<SymbolId>,
    ) -> Option<(Vec<Declaration>, SwiftType)> {
        let Adapter {
            name,
            conforms,
            witness,
            fixed,
        } = adapter;
        let place = scope.place;
        if fixed.iter().any(|fixed| fixed.name.contains('.')) {
            return self.unnamed_member(place);
        }
        if visiting.contains(&symbol) {
            return self.unsupported(
                Some(place),
                "a bound of an associated type generic over parameters of its own by a trait of the crate's with a method whose where-clause fixes what a witness of the trait itself gives by its associated types, reached through a type parameter",
            );
        }
        let mut generics = vec![Generic {
            name: HANDED.to_owned(),
            conforms: Some(conforms.clone()),
        }];
        let mut named = Vec::new();
        let mut arguments = vec![witness.clone()];
        let mut requirements = Vec::new();
        let mut through = Vec::new();
        match scope.recasting {
            Some(recasting) => {
                let Some(made) = recasters(fixed, scope, recasting) else {
                    return self.unrecast(place);
                };
                arguments.extend(made);
                for fixed in fixed.iter() {
                    let parameter = through_name(&fixed.name);
                    let (held, target) = recast_sides(&parameter);
                    generics.push(Generic {
                        name: parameter.clone(),
                        conforms: Some(RuntimeRecaster::Protocol.ty(Vec::new())),
                    });
                    requirements.push(Requirement {
                        left: held,
                        relation: Relation::Same,
                        right: SwiftType::named(HANDED, &[&fixed.name]),
                    });
                    named.push((fixed.name.clone(), target));
                    through.push(parameter);
                }
            }
            None => {
                for fixed in fixed.iter() {
                    let parameter = fixed_parameter(&fixed.name);
                    generics.push(Generic {
                        name: parameter.clone(),
                        conforms: None,
                    });
                    named.push((fixed.name.clone(), SwiftType::named(&parameter, &[])));
                    arguments.push(fixed.opened.clone());
                }
            }
        }
        let beside = Beside {
            name: name.clone(),
            generics,
            requirements,
            unfixed: Some(SwiftType::named(HANDED, &[])),
            through,
        };
        visiting.push(symbol);
        let forwarding = self.forwarding(symbol, conforms, &named, &beside, place, visiting);
        visiting.pop();
        let forwarding = forwarding?;
        let mut members = forwarding.members;
        members.push(handed_member(FORWARDED, conforms));
        let mut declared = vec![Declaration::Witness {
            name: name.clone(),
            generics: beside.generics.clone(),
            conforms: vec![conforms.clone()],
            requirements: beside.requirements.clone(),
            members,
        }];
        declared.extend(forwarding.beside);
        Some((
            declared,
            SwiftType::Named {
                path: vec![name.clone()],
                arguments,
            },
        ))
    }
}
