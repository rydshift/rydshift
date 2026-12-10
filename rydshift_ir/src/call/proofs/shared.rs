//! Proofs serialized shared (`crate::shared`).

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::super::{Proof, ProofNode};
use crate::shared::{Entry, Kind, Value, read_shared, write_shared};

/// A proof as written whole.
#[derive(Serialize)]
enum Whole<'proof> {
    Proof(&'proof ProofNode),
    Seen(u32),
}

impl Serialize for Proof {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        write_shared(
            serializer,
            Kind::Proof,
            self.place(),
            || Value::Proof(self.clone()),
            &Entry::Proof(self),
            |serializer| Whole::Proof(self).serialize(serializer),
            |serializer, number| Whole::Seen(number).serialize(serializer),
        )
    }
}

impl<'de> Deserialize<'de> for Proof {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match read_shared(deserializer, Kind::Proof, |node: Box<ProofNode>| {
            Value::Proof(Proof::new(*node))
        })? {
            Value::Proof(proof) => Ok(proof),
            Value::Type(_) | Value::List(_) => Err(D::Error::custom("a type read as a proof")),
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
