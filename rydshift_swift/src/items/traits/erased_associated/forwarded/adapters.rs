//! The witnesses a forwarding enum's requirement hands the impl's where its where-clause fixes what
//! a witness it is handed gives by the protocol's associated types: the enum's associated types
//! are not the opened witness's, so each such witness is handed as an adapter, an enum generic at
//! the witness handed and at the opened witness's types, that forwards to it what the impl's
//! asks, each value read back as the type the witness handed takes. A crossed conformer whose
//! methods adapt hands the original's the same of each witness its caller hands it, at the
//! original's members (`objects/declaration/crossed/bounded.rs`).

use rydshift_ir::call::TraitId;
use rydshift_ir::symbol::{SpanId, SymbolId};

use super::super::enums::ERASED;
use super::super::erased_result;
use super::super::erasures::erasure;
use super::{Beside, FORWARDED};
use crate::SwiftCodegen;
use crate::runtime::{MODULE, Runtime};
use crate::swift::{
    Declaration, Expression, Function, Generic, Relation, Requirement, Statement, Type as SwiftType,
};

/// The generic parameter of an adapter that is the witness it is handed.
const HANDED: &str = "Handed";

/// Where a requirement whose witnesses are adapted is written: `at_opened` writes a type of the
/// side the requirement is called at as the other side's, the opened witness's or the original
/// object's, and `traits` names the trait of each witness protocol the requirement is handed.
pub(super) struct Scope<'scope> {
    pub(super) at_opened: &'scope dyn Fn(&SwiftType) -> SwiftType,
    pub(super) traits: &'scope [(SwiftType, TraitId)],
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

/// What a clause fixes an associated type of a witness to: its name, and what it is at the opened
/// witness's types.
struct Fixed {
    name: String,
    opened: SwiftType,
}

/// The generic parameter of an adapter that is what the clauses fix its associated type `name`
/// to.
fn fixed_parameter(name: &str) -> String {
    format!("Fixed_{name}")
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
        SwiftType::Conforming => false,
    }
}

/// The witness generic parameter and associated type `left` names, where it is a member of one of
/// `function`'s generic parameters that conforms to a protocol.
fn witness_member<'clause>(
    left: &'clause SwiftType,
    function: &Function,
) -> Option<(&'clause str, &'clause str)> {
    let SwiftType::Member {
        base,
        name,
        arguments,
    } = left
    else {
        return None;
    };
    let SwiftType::Named {
        path,
        arguments: base_arguments,
    } = base.as_ref()
    else {
        return None;
    };
    let [generic] = path.as_slice() else {
        return None;
    };
    let conforming = function
        .generics
        .iter()
        .any(|declared| declared.name == *generic && declared.conforms.is_some());
    (arguments.is_empty() && base_arguments.is_empty() && conforming)
        .then_some((generic.as_str(), name.as_str()))
}

/// The glue generic, the witness generic and the member of it `clause` ties, where it says the
/// glue is of what one of `function`'s witnesses gives: `G.Value == W.Item`.
fn adapted_glue<'clause>(
    clause: &'clause Requirement,
    function: &Function,
) -> Option<(&'clause str, &'clause str, &'clause str)> {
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
    }
}

impl SwiftCodegen<'_> {
    /// What a crossed conformer's requirement `function`, of a method with bounds of its own whose
    /// witnesses are of `traits`, hands the original's in place of each witness its where-clause
    /// ties to a member of the object, of which `renames` writes each as the original's: an
    /// adapter of it at the original's members, each named after `prefix`.
    pub(crate) fn adapted_requirement(
        &self,
        function: &Function,
        prefix: &str,
        renames: &[(String, String)],
        traits: &[(SwiftType, TraitId)],
        place: SpanId,
    ) -> Option<Adapted> {
        let scope = Scope {
            at_opened: &|ty: &SwiftType| ty.renamed(renames),
            traits,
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
                return self.unsupported(
                    Some(place),
                    "a bound of an associated type generic over parameters of its own by a trait of the crate's with a method whose where-clause names the trait's associated types other than as what a witness it is handed gives, reached through a type parameter",
                );
            };
            let fixed = Fixed {
                name: name.to_owned(),
                opened: opened_right,
            };
            match by_witness.iter_mut().find(|(known, _)| known == generic) {
                Some((_, types)) => types.push(fixed),
                None => by_witness.push((generic.to_owned(), vec![fixed])),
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
            let opened = fixed
                .iter()
                .find(|fixed| fixed.name == member)
                .map(|fixed| fixed.opened.clone());
            glued.push((clause, glue.to_owned(), opened));
        }
        for (_, glue, opened) in &glued {
            if let Some(opened) = opened {
                by_witness.push((
                    glue.clone(),
                    vec![Fixed {
                        name: "Value".to_owned(),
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
            let adapted_elsewhere = by_witness.iter().any(|(generic, _)| {
                names_generic(&clause.right, generic)
                    || (names_generic(&clause.left, generic)
                        && witness_member(&clause.left, function)
                            .is_none_or(|(named, _)| named != generic))
            });
            if adapted_elsewhere {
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
            let handed = if conforms == Runtime::DropGlue.ty(Vec::new()) {
                // Glue is the runtime's of the value it reads back.
                let Some(value) = fixed.iter().find(|fixed| fixed.name == "Value") else {
                    self.error(
                        place,
                        "rydshift: glue a where-clause fixes other than its value",
                    );
                    return None;
                };
                Runtime::RecastGlue.ty(vec![witness, value.opened.clone()])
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
                let (declared, arguments) = match trait_id {
                    TraitId::Std(_) => {
                        self.standard_adapter(&name, &conforms, trait_id, &fixed, place)?
                    }
                    TraitId::User(symbol) => {
                        self.crate_adapter(&name, &conforms, symbol, &fixed, place, visiting)?
                    }
                };
                adapted.declared.extend(declared);
                let mut all = vec![witness];
                all.extend(arguments);
                SwiftType::Named {
                    path: vec![name],
                    arguments: all,
                }
            };
            adapted
                .handed
                .push((param.name.clone(), Expression::Metatype(handed)));
        }
        Some(adapted)
    }

    /// The adapter `name` of a witness of `conforms`, the protocol of `trait_id`, a trait of the
    /// standard library's: the runtime's erased witness of it, whose `erased` is the witness
    /// handed, each associated type `fixed` names what it gives and every other the handed
    /// witness's. Its arguments past the witness handed are what `fixed` gives.
    fn standard_adapter(
        &self,
        name: &str,
        conforms: &SwiftType,
        trait_id: TraitId,
        fixed: &[Fixed],
        place: SpanId,
    ) -> Option<(Vec<Declaration>, Vec<SwiftType>)> {
        let Some(shape) = erasure(trait_id) else {
            return self.unsupported(
                Some(place),
                &format!(
                    "a bound of an associated type generic over parameters of its own by a trait of the crate's with a method whose where-clause fixes what a witness of `{trait_id:?}` gives by the trait's associated types, reached through a type parameter"
                ),
            );
        };
        if let Some(unknown) = fixed
            .iter()
            .find(|fixed| fixed.name != "Value" && !shape.types.contains(&fixed.name.as_str()))
        {
            self.error(
                place,
                format!(
                    "rydshift: a where-clause fixes `{}`, which the erased witness of its trait does not declare",
                    unknown.name
                ),
            );
            return None;
        }
        let mut generics = vec![Generic {
            name: HANDED.to_owned(),
            conforms: Some(conforms.clone()),
        }];
        let mut members = Vec::new();
        let mut arguments = Vec::new();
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
            let mut member_arguments = vec![SwiftType::Conforming];
            member_arguments.extend(
                member
                    .types
                    .iter()
                    .map(|name| SwiftType::named(HANDED, &[member.name, name])),
            );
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
                name: name.to_owned(),
                generics,
                conforms: vec![self.erased_protocol(conforms, place)?],
                requirements: Vec::new(),
                members,
            }],
            arguments,
        ))
    }

    /// The adapter `name` of a witness of `conforms`, the protocol of the crate's trait `symbol`:
    /// an enum that conforms to it, forwarding each requirement to the witness handed, each
    /// associated type `fixed` names what it gives and every other the handed witness's, beside
    /// the enums of the witnesses its protocol names. Its arguments past the witness handed are what `fixed` gives.
    fn crate_adapter(
        &self,
        name: &str,
        conforms: &SwiftType,
        symbol: SymbolId,
        fixed: &[Fixed],
        place: SpanId,
        visiting: &mut Vec<SymbolId>,
    ) -> Option<(Vec<Declaration>, Vec<SwiftType>)> {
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
        let mut arguments = Vec::new();
        for fixed in fixed {
            let parameter = fixed_parameter(&fixed.name);
            generics.push(Generic {
                name: parameter.clone(),
                conforms: None,
            });
            named.push((fixed.name.clone(), SwiftType::named(&parameter, &[])));
            arguments.push(fixed.opened.clone());
        }
        let beside = Beside {
            name: name.to_owned(),
            generics,
            requirements: Vec::new(),
            unfixed: Some(SwiftType::named(HANDED, &[])),
        };
        visiting.push(symbol);
        let forwarding = self.forwarding(symbol, conforms, &named, &beside, place, visiting);
        visiting.pop();
        let forwarding = forwarding?;
        let mut members = forwarding.members;
        members.push(handed_member(FORWARDED, conforms));
        let mut declared = vec![Declaration::Witness {
            name: name.to_owned(),
            generics: beside.generics.clone(),
            conforms: vec![conforms.clone()],
            requirements: Vec::new(),
            members,
        }];
        declared.extend(forwarding.beside);
        Some((declared, arguments))
    }
}
