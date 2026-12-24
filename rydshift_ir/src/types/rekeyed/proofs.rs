//! A proof a constant's expression holds, as another build numbers the items it names. What a
//! site of the publishing build hands (`LayoutSite`) indexes that build's own tables, which no
//! other build numbers alike, so a proof that holds one is not named again.

use std::collections::BTreeMap;

use super::{Map, Unmapped, constant, object, symbol, trait_id, trait_ref, types};
use crate::body::{LaidElements, MethodProofs, ObjectProofs};
use crate::call::supertraits::SupertraitStep;
use crate::call::{ConstArgument, Proof, ProofNode, ProofSource};
use crate::coercion::ObjectCopy;
use crate::expression::Destructor;

/// What each proof already met became, by where its node is: a proof met again inside others is
/// the same proof, and naming it each time would grow with the power of how deep it nests.
type Done = BTreeMap<usize, Proof>;

/// Each of `proofs`, named again.
pub(super) fn all(map: Map<'_>, proofs: &[Proof]) -> Result<Vec<Proof>, Unmapped> {
    let mut done = Done::new();
    each(map, proofs, &mut done)
}

/// `proof`, named again.
pub(super) fn one(map: Map<'_>, proof: &Proof) -> Result<Proof, Unmapped> {
    rekeyed(map, proof, &mut Done::new())
}

/// What a value keeps for its destructor: the layouts the impl's record hands `Drop::drop` are a
/// site's, so it is never named again.
pub(super) fn destructor(destructor: &Destructor) -> Result<Destructor, Unmapped> {
    Err(Unmapped::Site(destructor.layouts))
}

fn each(map: Map<'_>, proofs: &[Proof], done: &mut Done) -> Result<Vec<Proof>, Unmapped> {
    proofs
        .iter()
        .map(|proof| rekeyed(map, proof, done))
        .collect()
}

fn constants(map: Map<'_>, constants: &[ConstArgument]) -> Result<Vec<ConstArgument>, Unmapped> {
    constants.iter().map(|value| constant(map, value)).collect()
}

fn steps(map: Map<'_>, steps: &[SupertraitStep]) -> Result<Vec<SupertraitStep>, Unmapped> {
    steps
        .iter()
        .map(|step| {
            Ok(SupertraitStep {
                trait_id: trait_id(map, step.trait_id)?,
                place: step.place,
            })
        })
        .collect()
}

fn source(map: Map<'_>, source: &ProofSource, done: &mut Done) -> Result<ProofSource, Unmapped> {
    Ok(match source {
        ProofSource::Local(item) => ProofSource::Local(symbol(map, *item)?),
        ProofSource::Standard
        | ProofSource::Builtin
        | ProofSource::Platform
        | ProofSource::TypeName(_)
        | ProofSource::TypeIdentity(_)
        | ProofSource::OpaqueZip => source.clone(),
        ProofSource::EnclosingBound { index, supertraits } => ProofSource::EnclosingBound {
            index: *index,
            supertraits: steps(map, supertraits)?,
        },
        ProofSource::AssociatedTypeBound {
            source: bound,
            associated,
            bound_index,
            supertraits,
            own,
            constants: given,
            layouts,
        } => {
            if let Some(site) = layouts {
                return Err(Unmapped::Site(*site));
            }
            ProofSource::AssociatedTypeBound {
                source: Box::new(rekeyed(map, bound, done)?),
                associated: super::associated(map, associated)?,
                bound_index: *bound_index,
                supertraits: steps(map, supertraits)?,
                own: own
                    .iter()
                    .map(|proof| {
                        proof
                            .as_ref()
                            .map(|proof| rekeyed(map, proof, done))
                            .transpose()
                    })
                    .collect::<Result<_, Unmapped>>()?,
                constants: constants(map, given)?,
                layouts: None,
            }
        }
        ProofSource::Vtable {
            supertraits,
            reached,
        } => ProofSource::Vtable {
            supertraits: steps(map, supertraits)?,
            reached: *reached,
        },
        ProofSource::HandedTypeName(site) | ProofSource::HandedTypeIdentity(site) => {
            return Err(Unmapped::Site(*site));
        }
    })
}

fn objects(
    map: Map<'_>,
    objects: &[ObjectProofs],
    done: &mut Done,
) -> Result<Vec<ObjectProofs>, Unmapped> {
    objects
        .iter()
        .map(|proofs| {
            let methods = proofs
                .methods
                .iter()
                .map(|method| {
                    Ok(MethodProofs {
                        method: symbol(map, method.method)?,
                        proofs: method
                            .proofs
                            .as_deref()
                            .map(|bounds| each(map, bounds, done))
                            .transpose()?,
                    })
                })
                .collect::<Result<Vec<MethodProofs>, Unmapped>>()?;
            Ok(ObjectProofs {
                object: object(map, &proofs.object)?,
                methods,
            })
        })
        .collect()
}

fn rekeyed(map: Map<'_>, proof: &Proof, done: &mut Done) -> Result<Proof, Unmapped> {
    if let Some(named) = done.get(&proof.place()) {
        return Ok(named.clone());
    }
    if let Some(site) = proof.layouts {
        return Err(Unmapped::Site(site));
    }
    let elements = match proof.elements.as_deref() {
        Some(LaidElements::Handed(handed)) => return Err(Unmapped::Site(handed.site)),
        Some(LaidElements::Known(layout)) => Some(Box::new(LaidElements::Known(*layout))),
        None => None,
    };
    let node: &ProofNode = proof;
    let named = Proof::new(ProofNode {
        trait_ref: trait_ref(map, &node.trait_ref)?,
        declared_trait_ref: node
            .declared_trait_ref
            .as_deref()
            .map(|declared| trait_ref(map, declared).map(Box::new))
            .transpose()?,
        source: source(map, &node.source, done)?,
        type_arguments: types(map, &node.type_arguments)?,
        const_arguments: constants(map, &node.const_arguments)?,
        nested: each(map, &node.nested, done)?.into_boxed_slice(),
        supertraits: each(map, &node.supertraits, done)?,
        members: each(map, &node.members, done)?,
        objects: objects(map, &node.objects, done)?,
        overflow: node.overflow,
        layouts: None,
        elements,
        eq: node.eq,
        asserted: node
            .asserted
            .as_deref()
            .map(|asserted| rekeyed(map, asserted, done).map(Box::new))
            .transpose()?,
        trusted: node.trusted,
        object_copy: node
            .object_copy
            .as_deref()
            .map(|copy| {
                Ok(Box::new(ObjectCopy {
                    proofs: each(map, &copy.proofs, done)?,
                }))
            })
            .transpose()?,
        recurrence: node.recurrence,
    });
    done.insert(proof.place(), named.clone());
    Ok(named)
}

#[cfg(test)]
mod tests {
    use super::{all, destructor};
    use crate::call::{Proof, ProofSource, TraitId};
    use crate::expression::Destructor;
    use crate::generics::TraitRef;
    use crate::layout::LayoutSite;
    use crate::std_item::StdTrait;
    use crate::symbol::{CrateKey, SymbolId};
    use crate::types::{Type, Tys, Unmapped};

    fn item(krate: u64, index: usize) -> SymbolId {
        SymbolId {
            krate: CrateKey(krate),
            index,
        }
    }

    fn local_clone(of: SymbolId, by: SymbolId) -> Proof {
        let mut proof = Proof::standard(
            TraitRef {
                trait_id: TraitId::Std(StdTrait::Clone),
                self_ty: Type::Adt(of, Tys::empty(), Box::default()),
                arguments: Vec::new(),
            },
            Vec::new(),
        );
        proof.source = ProofSource::Local(by);
        proof
    }

    #[test]
    fn a_proof_names_its_type_and_its_impl_again() {
        let published = local_clone(item(1, 3), item(1, 8));
        let named = all(&|item_of| Some(item(9, item_of.index)), &[published]);
        let Ok(named) = named else {
            panic!("the proof is not named again: {named:?}");
        };
        let Some(first) = named.first() else {
            panic!("no proof");
        };
        assert_eq!(
            first.trait_ref.self_ty,
            Type::Adt(item(9, 3), Tys::empty(), Box::default())
        );
        assert!(matches!(first.source, ProofSource::Local(impl_item) if impl_item == item(9, 8)));
    }

    #[test]
    fn a_proof_a_site_hands_is_not_named_again() {
        let site = LayoutSite {
            krate: CrateKey(1),
            index: 2,
        };
        let mut published = local_clone(item(1, 3), item(1, 8));
        published.layouts = Some(site);
        let refused: Result<Vec<Proof>, Unmapped> = all(&Some, &[published]);
        assert!(matches!(refused, Err(Unmapped::Site(found)) if found == site));
        let kept = Destructor {
            proofs: Vec::new(),
            layouts: site,
        };
        assert!(matches!(destructor(&kept), Err(Unmapped::Site(found)) if found == site));
    }
}
