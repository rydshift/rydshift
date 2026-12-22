//! What the crate's functions and closures do with the places of the addressed references their
//! parameters are handed, and what a function does with those it calls a callable with. A reference of no place handed to a parameter whose place is never read, there or
//! wherever the function hands it on, is no pointer made of an unnamed place.

use std::collections::{BTreeMap, BTreeSet};

use crate::symbol::{LocalId, SpanId, SymbolId};
use crate::types::Type;

/// What is handed a reference: a parameter of one of the crate's functions or closures. One of a
/// function that is a callable stands for what that callable is called with.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Parameter {
    /// The parameter of `function` at `position`.
    Function { function: SymbolId, position: usize },
    /// The parameter `local` of a closure written in the body of `item`.
    Closure { item: SymbolId, local: LocalId },
}

/// Where a kept reference's place is read, or where it is handed on, at `span`: to `to`, a
/// parameter of the crate's, or anywhere else when `to` is none.
#[derive(Clone, PartialEq, Debug)]
pub struct Use {
    pub pointee: Type,
    pub span: SpanId,
    pub to: Option<Parameter>,
}

/// The parameters whose places may be read: those a function reads the place of or hands on
/// anywhere but to a parameter of the crate's, those handed on to one of these, and any parameter
/// of a function whose uses no generation recorded.
pub(super) fn placed(
    uses: &BTreeMap<Parameter, Vec<Use>>,
    read: impl Fn(&Type) -> bool,
    handed: impl Iterator<Item = Parameter>,
) -> BTreeSet<Parameter> {
    let mut placed: BTreeSet<Parameter> = handed.filter(|to| !uses.contains_key(to)).collect();
    for (parameter, its) in uses {
        let reads = its.iter().any(|used| match used.to {
            None => read(&used.pointee),
            Some(to) => !uses.contains_key(&to),
        });
        if reads {
            placed.insert(*parameter);
        }
    }
    // A parameter handed on to one whose place may be read may be read in turn.
    loop {
        let more: Vec<Parameter> = uses
            .iter()
            .filter(|(parameter, its)| {
                !placed.contains(parameter)
                    && its
                        .iter()
                        .any(|used| used.to.is_some_and(|to| placed.contains(&to)))
            })
            .map(|(parameter, _)| *parameter)
            .collect();
        if more.is_empty() {
            return placed;
        }
        placed.extend(more);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{Parameter, Use, placed};
    use crate::symbol::{CrateKey, SpanId, SymbolId};
    use crate::types::Type;

    fn parameter(index: usize) -> Parameter {
        Parameter::Function {
            function: SymbolId {
                krate: CrateKey(0),
                index,
            },
            position: 0,
        }
    }

    fn used(pointee: Type, to: Option<Parameter>) -> Use {
        Use {
            pointee,
            span: SpanId {
                krate: CrateKey(0),
                index: 0,
            },
            to,
        }
    }

    #[test]
    fn a_parameter_whose_place_is_never_read_needs_none() {
        let uses = BTreeMap::from([(parameter(0), Vec::new())]);
        assert!(placed(&uses, |_| true, std::iter::once(parameter(0))).is_empty());
    }

    #[test]
    fn a_parameter_read_at_a_type_the_crate_reads_needs_its_place() {
        let uses = BTreeMap::from([
            (parameter(0), vec![used(Type::Bool, None)]),
            (parameter(1), vec![used(Type::Char, None)]),
        ]);
        let found = placed(&uses, |read| *read == Type::Bool, std::iter::empty());
        assert_eq!(found.into_iter().collect::<Vec<_>>(), vec![parameter(0)]);
    }

    #[test]
    fn a_parameter_handed_on_to_one_that_reads_needs_its_place() {
        let uses = BTreeMap::from([
            (parameter(0), vec![used(Type::Bool, Some(parameter(1)))]),
            (parameter(1), vec![used(Type::Bool, Some(parameter(2)))]),
            (parameter(2), vec![used(Type::Bool, None)]),
        ]);
        assert_eq!(placed(&uses, |_| true, std::iter::empty()).len(), 3);
    }

    #[test]
    fn a_parameter_of_a_function_no_generation_recorded_needs_its_place() {
        let uses = BTreeMap::from([(parameter(0), vec![used(Type::Bool, Some(parameter(1)))])]);
        let found = placed(&uses, |_| false, std::iter::once(parameter(1)));
        assert!(found.contains(&parameter(0)) && found.contains(&parameter(1)));
    }
}
