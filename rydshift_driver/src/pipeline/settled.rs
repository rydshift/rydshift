//! What every crate of a program is generated deciding alike, which one crate's code may decide for
//! the others: what the build tells each, and what generating it found.

use rydshift_ir::capacity::StringCapacity;
use rydshift_ir::places::{Addressed, Asked};
use serde::{Deserialize, Serialize};

/// What the crates of a program are generated told, which the crates generated before found.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Told {
    pub string_capacity: StringCapacity,
    /// The types whose shared references keep where they lie.
    pub addressed: Addressed,
}

impl Told {
    /// What a program is told of which no crate is generated yet, but for `string_capacity`.
    pub fn first(string_capacity: StringCapacity) -> Told {
        Told {
            string_capacity,
            addressed: Addressed::default(),
        }
    }

    /// Whether crates told this, after they were told `before`, are told anything more: ones told
    /// nothing more come out as they were.
    pub fn adds_to(&self, before: &Told) -> bool {
        self.string_capacity != before.string_capacity
            || before.addressed.joined(&self.addressed) != before.addressed
    }

    /// This with what `found` says a crate of the program decides.
    #[must_use]
    pub fn with(&self, found: &Found) -> Told {
        Told {
            string_capacity: self.string_capacity.with(found.read_capacity),
            addressed: self.addressed.joined(&found.addressed),
        }
    }
}

/// What generating a crate found.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Found {
    /// What the crate was generated deciding of strings' capacity.
    pub string_capacity: StringCapacity,
    /// What the crate's code and the crates it links say of it, whatever the build told it.
    pub read_capacity: StringCapacity,
    /// The types whose shared references its code keeps the places of.
    pub addressed: Addressed,
    /// What generating it asked of those that is not among them.
    pub asked: Asked,
}

impl Found {
    /// Whether the crate comes out otherwise where the program decides `told`.
    pub fn differs(&self, told: &Told) -> bool {
        self.string_capacity != told.string_capacity
            || self.asked.meets(&self.addressed, &told.addressed)
    }
}

#[cfg(test)]
mod tests {
    use rydshift_ir::capacity::StringCapacity::{Observed, Unobserved};
    use rydshift_ir::generics::{GenericParamId, ParamOwner};
    use rydshift_ir::places::{Addressed, Asked};
    use rydshift_ir::symbol::{CrateKey, SymbolId};
    use rydshift_ir::types::Type;

    use super::{Found, Told};

    fn addressing(types: Vec<Type>) -> Addressed {
        Addressed::default()
            .grown(types, Vec::new())
            .unwrap_or_default()
    }

    /// What a crate found that addressed `kept` and asked of `asked`.
    fn found(kept: Vec<Type>, asked: Vec<Type>) -> Found {
        Found {
            string_capacity: Unobserved,
            read_capacity: Unobserved,
            asked: Asked::default().with_made((asked, false)),
            addressed: addressing(kept),
        }
    }

    #[test]
    fn a_crate_is_generated_again_only_for_what_it_asked() {
        let told = Told {
            string_capacity: Unobserved,
            addressed: addressing(vec![Type::Str, Type::Bool]),
        };
        assert!(!found(vec![Type::Str], vec![Type::Char]).differs(&told));
        assert!(found(vec![Type::Str], vec![Type::Bool]).differs(&told));
        assert!(!found(vec![Type::Str, Type::Bool], vec![Type::Bool]).differs(&told));
    }

    #[test]
    fn a_crate_that_makes_a_pointer_to_any_type_is_generated_again_for_any() {
        let mut generic = found(Vec::new(), Vec::new());
        generic.asked = Asked::default().with_made((Vec::new(), true));
        assert!(!generic.differs(&Told::first(Unobserved)));
        let told = Told {
            string_capacity: Unobserved,
            addressed: addressing(vec![Type::Char]),
        };
        assert!(generic.differs(&told));
    }

    #[test]
    fn a_type_only_another_crate_names_changes_nothing() {
        let parameter = Type::Parameter(GenericParamId {
            index: 0,
            name: "T".to_owned(),
            is_self: false,
            owner: ParamOwner::Item(SymbolId {
                krate: CrateKey(7),
                index: 1,
            }),
        });
        let told = Told {
            string_capacity: Unobserved,
            addressed: addressing(vec![parameter.clone()]),
        };
        let mut other = found(Vec::new(), vec![parameter]);
        assert!(!other.differs(&told));
        other.asked = Asked::default().with_made((Vec::new(), true));
        assert!(!other.differs(&told));
    }

    #[test]
    fn a_program_is_told_what_each_of_its_crates_found() {
        let mut library = found(vec![Type::Str], Vec::new());
        library.read_capacity = Observed;
        let told = Told::first(Unobserved)
            .with(&library)
            .with(&found(vec![Type::Bool], Vec::new()));
        assert_eq!(told.string_capacity, Observed);
        assert!(told.addressed.holds(&Type::Str) && told.addressed.holds(&Type::Bool));
        assert!(library.differs(&told));
        assert!(told.adds_to(&Told::first(Unobserved)) && !told.adds_to(&told));
    }
}
