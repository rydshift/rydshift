//! Proofs serialized shared (`crate::shared`).

use serde::de::Error as _;
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::super::{Proof, ProofNode};
use crate::shared::{Writing, read_seen, read_whole, writing, wrote};

/// A proof as written: whole, or as the number of the same proof written before. A proof is
/// numbered once it is written whole, after the proofs it holds, which are read first too.
#[derive(Serialize)]
enum Written<'proof> {
    Proof(&'proof ProofNode),
    Seen(u32),
}

#[derive(Deserialize)]
enum Read {
    Proof(Box<ProofNode>),
    Seen(u32),
}

impl Serialize for Proof {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let place = self.place();
        match writing(|written| &written.proofs, place) {
            Writing::Seen(number) => Written::Seen(number).serialize(serializer),
            Writing::First => {
                let done = Written::Proof(self).serialize(serializer)?;
                wrote(|written| &mut written.proofs, place).map_err(S::Error::custom)?;
                Ok(done)
            }
            Writing::Unshared => Written::Proof(self).serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Proof {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Read::deserialize(deserializer)? {
            Read::Proof(node) => {
                let proof = Proof::new(*node);
                read_whole(|read| &mut read.proofs, &proof);
                Ok(proof)
            }
            Read::Seen(number) => read_seen(|read| &read.proofs, number).map_err(D::Error::custom),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{Proof, TraitId};
    use crate::generics::TraitRef;
    use crate::shared::sharing;
    use crate::std_item::StdTrait;
    use crate::types::Type;

    fn clone_of(ty: Type) -> Proof {
        Proof::standard(
            TraitRef::of_types(TraitId::Std(StdTrait::Clone), ty, Vec::new()),
            Vec::new(),
        )
    }

    #[test]
    fn a_proof_held_twice_is_written_once_and_read_back_shared() -> Result<(), serde_json::Error> {
        let inner = clone_of(Type::Bool);
        let outer = Proof::standard(
            TraitRef::of_types(TraitId::Std(StdTrait::Clone), Type::Unit, Vec::new()),
            vec![inner.clone(), inner],
        );
        let (text, read) = sharing(|| {
            let text = serde_json::to_string(&outer)?;
            let read: Proof = serde_json::from_str(&text)?;
            Ok::<_, serde_json::Error>((text, read))
        })?;
        assert_eq!(text.matches("\"Proof\"").count(), 2, "{text}");
        assert!(text.contains("{\"Seen\":0}"), "{text}");
        assert_eq!(read.nested.len(), 2);
        assert_eq!(
            read.nested.first().map(Proof::place),
            read.nested.get(1).map(Proof::place)
        );
        Ok(())
    }

    #[test]
    fn a_proof_written_outside_sharing_is_whole_and_read_anywhere() -> Result<(), serde_json::Error>
    {
        let inner = clone_of(Type::Bool);
        let outer = Proof::standard(
            TraitRef::of_types(TraitId::Std(StdTrait::Clone), Type::Unit, Vec::new()),
            vec![inner.clone(), inner],
        );
        let text = serde_json::to_string(&outer)?;
        assert!(!text.contains("Seen"), "{text}");
        let read: Proof = serde_json::from_str(&text)?;
        assert_eq!(read.nested.len(), 2);
        Ok(())
    }

    #[test]
    fn a_shared_number_read_outside_sharing_is_an_error() {
        let read: Result<Proof, _> = serde_json::from_str("{\"Seen\":0}");
        assert!(read.is_err());
    }
}
