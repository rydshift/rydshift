//! Proofs serialized shared: within `sharing`, a proof a value holds in many places is written
//! the first time whole and each later time as the number it was written as, and read back as one
//! proof again. A proof written outside `sharing` is always written whole.

use std::cell::RefCell;
use std::collections::HashMap;

use serde::de::Error as _;
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::super::{Proof, ProofNode};

thread_local! {
    /// The number each proof written so far was written as, by its place.
    static WRITTEN: RefCell<Option<HashMap<usize, u32>>> = const { RefCell::new(None) };
    /// Each proof read so far, at the number it was written as.
    static READ: RefCell<Option<Vec<Proof>>> = const { RefCell::new(None) };
}

/// What `body` makes, with each proof it serializes or deserializes shared. A value written
/// within it is read back within it, as the numbers it holds are of proofs written before them.
pub fn sharing<Made>(body: impl FnOnce() -> Made) -> Made {
    let written = WRITTEN.with(|written| written.replace(Some(HashMap::new())));
    let read = READ.with(|read| read.replace(Some(Vec::new())));
    let made = body();
    WRITTEN.with(|outer| outer.replace(written));
    READ.with(|outer| outer.replace(read));
    made
}

/// What `body` makes, with each proof it serializes shared within `written`, which it goes on
/// filling, in place of the scope around it: a value written to a file of its own, a piece at a
/// time, inside the writing of another.
pub(crate) fn writing_within<Made>(
    written: &mut HashMap<usize, u32>,
    body: impl FnOnce() -> Made,
) -> Made {
    let outer = WRITTEN.with(|current| current.replace(Some(std::mem::take(written))));
    let made = body();
    if let Some(filled) = WRITTEN.with(|current| current.replace(outer)) {
        *written = filled;
    }
    made
}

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
        let seen = WRITTEN
            .with_borrow(|written| written.as_ref().map(|written| written.get(&place).copied()));
        match seen {
            Some(Some(number)) => Written::Seen(number).serialize(serializer),
            Some(None) => {
                let done = Written::Proof(self).serialize(serializer)?;
                WRITTEN.with_borrow_mut(|written| match written {
                    Some(written) => {
                        let number = u32::try_from(written.len())
                            .map_err(|_| S::Error::custom("more proofs than can be numbered"))?;
                        written.insert(place, number);
                        Ok(done)
                    }
                    None => Err(S::Error::custom(
                        "proofs stopped being shared while one was written",
                    )),
                })
            }
            None => Written::Proof(self).serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Proof {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Read::deserialize(deserializer)? {
            Read::Proof(node) => {
                let proof = Proof::new(*node);
                READ.with_borrow_mut(|read| {
                    if let Some(read) = read {
                        read.push(proof.clone());
                    }
                });
                Ok(proof)
            }
            Read::Seen(number) => READ.with_borrow(|read| {
                let read = read.as_ref().ok_or_else(|| {
                    D::Error::custom("a proof written shared is read outside `sharing`")
                })?;
                usize::try_from(number)
                    .ok()
                    .and_then(|number| read.get(number))
                    .cloned()
                    .ok_or_else(|| D::Error::custom(format!("no proof was written as {number}")))
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{Proof, TraitId};
    use super::sharing;
    use crate::generics::TraitRef;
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
