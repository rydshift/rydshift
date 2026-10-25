//! Functions of the runtime's `Poll` namespace.

/// A function of the runtime's `Poll` namespace.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PollMethod {
    Map,
    MapOk,
    MapErr,
    MapOkOption,
    MapErrOption,
    ResultError,
    ResultOutput,
    OptionResultError,
    OptionResultOutput,
    ReadyErr,
    ReadySomeErr,
}

impl PollMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Map => "map",
            Self::MapOk => "mapOk",
            Self::MapErr => "mapErr",
            Self::MapOkOption => "mapOkOption",
            Self::MapErrOption => "mapErrOption",
            Self::ResultError => "resultError",
            Self::ResultOutput => "resultOutput",
            Self::OptionResultError => "optionResultError",
            Self::OptionResultOutput => "optionResultOutput",
            Self::ReadyErr => "readyErr",
            Self::ReadySomeErr => "readySomeErr",
        }
    }
}
