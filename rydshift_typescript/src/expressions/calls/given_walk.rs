//! How a value that holds pinned `Cow`s is walked: which way each `Cow` is made at its leaf, and,
//! inside the function a struct or an enum that holds itself is made by, what makes each of its
//! own type parameters, which way, and the functions of those whose functions are in scope.

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::symbol::{SpanId, SymbolId};

/// How generic code reaches what the caller hands it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Reach {
    /// No other code reaches it until the call ends: what the call owns, or is lent by `&mut`.
    Exclusive,
    /// Other code may read it while the call runs: behind a shared reference or a pointer.
    Shared,
}

/// Which way a pinned `Cow` is made where the walk meets one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Leaf {
    /// What generic code gave, made the caller's in itself, or the caller's `Cow` a shell it was
    /// handed was made of (`Cow.plainGivenIn`).
    Given,
    /// What the caller hands, a shell of its own placed where its slice lies (`Cow.handedShell`),
    /// and what holds it placed in place where it is reached exclusively, or copied.
    Handed(Reach),
    /// What generic code lends a method of the caller's by `&mut`, made the caller's in itself.
    Plain,
    /// What such a method gives back, placed in itself again (`Cow.placedRowIn`).
    Placed,
}

impl Leaf {
    /// What names the function that makes a type parameter's value this way, inside a struct's or
    /// an enum's function.
    pub(super) const fn suffix(self) -> &'static str {
        match self {
            Leaf::Given => "given",
            Leaf::Handed(Reach::Exclusive) => "lent",
            Leaf::Handed(Reach::Shared) => "shared",
            Leaf::Plain => "plain",
            Leaf::Placed => "placed",
        }
    }

    /// Each way a struct's or an enum's function makes values, where the walk knows the operand
    /// of the call whose rows place them: the ways that place one only there.
    pub(super) fn ways(site: Option<(SpanId, usize)>) -> Vec<Leaf> {
        match site {
            Some(_) => vec![
                Leaf::Given,
                Leaf::Handed(Reach::Exclusive),
                Leaf::Handed(Reach::Shared),
                Leaf::Plain,
                Leaf::Placed,
            ],
            None => vec![Leaf::Given, Leaf::Plain],
        }
    }
}

/// The function a struct or an enum that holds itself is made by, in scope inside itself.
#[derive(Clone)]
pub(super) struct AdtFunction {
    pub(super) symbol: SymbolId,
    pub(super) name: String,
    /// Whether it takes what makes each of the type's type parameters, in order: it takes none of
    /// one it holds where no conversion is written of, which is the same on either side.
    pub(super) takes: Vec<bool>,
    /// The ways it takes what makes each, in order, for each parameter it takes.
    pub(super) ways: Vec<Leaf>,
}

/// A type parameter of the struct or enum a function makes, inside that function.
#[derive(Clone)]
pub(super) struct MadeParam {
    pub(super) id: GenericParamId,
    /// What names what makes a value of it, where the function takes that.
    pub(super) made: Option<String>,
    /// What the function is generic at for it as generic code holds it, and as the caller does.
    pub(super) kept: GenericParamId,
    pub(super) plain: GenericParamId,
}

/// The walk of a value, at the struct and enum functions in scope.
#[derive(Clone, Copy)]
pub(super) struct Walk<'w> {
    pub(super) leaf: Leaf,
    /// Inside a struct's or an enum's function, each parameter of the type it makes.
    pub(super) params: &'w [MadeParam],
    /// The ways that function takes what makes each.
    pub(super) ways: &'w [Leaf],
    /// The structs and enums whose functions are in scope.
    pub(super) functions: &'w [AdtFunction],
    /// What holds what makes each value a `&mut` lends the caller's again (`Cow.lentMut`).
    pub(super) lending: &'w str,
    /// The call and the operand whose rows place a `Cow`'s slice, where the walk knows them.
    pub(super) site: Option<(SpanId, usize)>,
}

impl Walk<'static> {
    /// A walk at no function, whose leaves are made `leaf`.
    pub(super) const fn at(leaf: Leaf) -> Self {
        Walk {
            leaf,
            params: &[],
            ways: &[],
            functions: &[],
            lending: "",
            site: None,
        }
    }
}

impl<'w> Walk<'w> {
    /// What makes `param` this walk's way inside the function the walk is in, where it is one of
    /// its parameters and the function takes what makes it so.
    pub(super) fn made(&self, param: &GenericParamId) -> Option<String> {
        let own = self.params.iter().find(|own| own.id == *param)?;
        let name = own.made.as_ref()?;
        self.ways
            .contains(&self.leaf)
            .then(|| format!("{name}_{}", self.leaf.suffix()))
    }

    /// The function of the struct or enum `symbol`, where one is in scope.
    pub(super) fn function(&self, symbol: SymbolId) -> Option<&'w AdtFunction> {
        self.functions
            .iter()
            .find(|function| function.symbol == symbol)
    }

    /// The same walk, its leaves made `leaf`.
    pub(super) const fn with(self, leaf: Leaf) -> Self {
        Walk { leaf, ..self }
    }

    /// The same walk, reaching what it meets `reach`, where it is what the caller hands.
    pub(super) const fn reaching(self, reach: Reach) -> Self {
        match self.leaf {
            Leaf::Handed(_) => self.with(Leaf::Handed(reach)),
            Leaf::Given | Leaf::Plain | Leaf::Placed => self,
        }
    }
}
