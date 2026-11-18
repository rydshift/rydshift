//! The runtime's `Try`, `FromResidual` and `Residual` witnesses and the standard library's impls
//! of them (`result/TryWitnesses.swift`).

/// A declaration of the runtime's of `Try`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Tries {
    TryWitness,
    FromResidualWitness,
    ResidualWitness,
    TryOption,
    TryResult,
    TryPollResult,
    TryPollOptionResult,
    FromResidualOption,
    FromResidualResult,
    FromResidualPollResult,
    FromResidualPollOptionResult,
    ResidualOption,
    ResidualResult,
    FromIteratorAs,
    ResidualAs,
}

impl Tries {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::TryWitness => "TryWitness",
            Self::FromResidualWitness => "FromResidualWitness",
            Self::ResidualWitness => "ResidualWitness",
            Self::TryOption => "TryOption",
            Self::TryResult => "TryResult",
            Self::TryPollResult => "TryPollResult",
            Self::TryPollOptionResult => "TryPollOptionResult",
            Self::FromResidualOption => "FromResidualOption",
            Self::FromResidualResult => "FromResidualResult",
            Self::FromResidualPollResult => "FromResidualPollResult",
            Self::FromResidualPollOptionResult => "FromResidualPollOptionResult",
            Self::ResidualOption => "ResidualOption",
            Self::ResidualResult => "ResidualResult",
            Self::FromIteratorAs => "FromIteratorAs",
            Self::ResidualAs => "ResidualAs",
        }
    }
}
