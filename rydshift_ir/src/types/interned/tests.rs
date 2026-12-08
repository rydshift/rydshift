use super::{Ty, Tys};
use crate::shared::sharing;
use crate::types::{IntType, Type};

fn pair() -> Type {
    Type::Tuple(Tys::new(vec![
        Type::Int(IntType::U8),
        Type::Slice(Ty::new(Type::Bool)),
    ]))
}

#[test]
fn equal_types_made_apart_are_one_node() {
    let (Type::Tuple(first), Type::Tuple(second)) = (pair(), pair()) else {
        unreachable!("a pair is a tuple");
    };
    assert_eq!(first.place(), second.place());
    assert_eq!(Ty::new(pair()).place(), Ty::new(pair()).place());
    assert_ne!(Ty::new(pair()).place(), Ty::new(Type::Bool).place());
}

#[test]
fn a_type_hashes_alike_however_it_was_made() {
    assert_eq!(super::hash_of(&pair()), super::hash_of(&pair()));
    assert_eq!(
        super::hash_of(&Ty::new(pair())),
        super::hash_of(&Ty::new(pair()))
    );
}

#[test]
fn a_type_held_twice_is_written_once_and_read_back_as_its_node() -> Result<(), serde_json::Error> {
    let twice = Type::Tuple(Tys::new(vec![
        pair(),
        Type::Reference {
            mutable: false,
            pointee: Ty::new(pair()),
        },
    ]));
    let (text, read) = sharing(|| {
        let text = serde_json::to_string(&twice)?;
        let read: Type = serde_json::from_str(&text)?;
        Ok::<_, serde_json::Error>((text, read))
    })?;
    assert_eq!(text.matches("\"Bool\"").count(), 1, "{text}");
    assert!(text.contains("\"Seen\""), "{text}");
    assert_eq!(read, twice);
    Ok(())
}

#[test]
fn a_type_written_outside_sharing_is_whole_and_read_anywhere() -> Result<(), serde_json::Error> {
    let twice = Type::Tuple(Tys::new(vec![pair(), pair()]));
    let text = serde_json::to_string(&twice)?;
    assert!(!text.contains("Seen"), "{text}");
    let read: Type = sharing(|| serde_json::from_str(&text))?;
    assert_eq!(read, twice);
    Ok(())
}
