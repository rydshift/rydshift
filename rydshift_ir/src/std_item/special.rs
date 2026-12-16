//! Compiler-handled standard calls that do not reach a back end.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum SpecialCall {
    ClosureCall,
    FormatArguments,
    /// `ToOwned::clone_into`, written as the calls the impl it reaches makes.
    CloneInto,
}

impl SpecialCall {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::ops::function::Fn::call"
            | "core::ops::function::FnMut::call_mut"
            | "core::ops::function::FnOnce::call_once"
            | "core::ops::async_function::AsyncFn::async_call"
            | "core::ops::async_function::AsyncFnMut::async_call_mut"
            | "core::ops::async_function::AsyncFnOnce::async_call_once" => Self::ClosureCall,
            "core::fmt::Arguments::new" => Self::FormatArguments,
            "alloc::borrow::ToOwned::clone_into" => Self::CloneInto,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::SpecialCall;

    #[test]
    fn parses_calls_handled_by_resolution() {
        assert_eq!(
            SpecialCall::parse("core::fmt::Arguments::new"),
            Some(SpecialCall::FormatArguments)
        );
        assert_eq!(
            SpecialCall::parse("core::ops::function::FnOnce::call_once"),
            Some(SpecialCall::ClosureCall)
        );
        assert_eq!(
            SpecialCall::parse("alloc::borrow::ToOwned::clone_into"),
            Some(SpecialCall::CloneInto)
        );
        assert_eq!(SpecialCall::parse("core::fmt::format"), None);
    }
}
