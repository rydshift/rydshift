//! Compiler-handled standard calls that do not reach a back end.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpecialCall {
    ClosureCall,
    FormatArguments,
    Layout,
    Transmute,
}

impl SpecialCall {
    pub fn parse(path: &str) -> Option<Self> {
        if path.contains("::transmute") {
            return Some(Self::Transmute);
        }
        Some(match path {
            "core::ops::function::Fn::call"
            | "core::ops::function::FnMut::call_mut"
            | "core::ops::function::FnOnce::call_once" => Self::ClosureCall,
            "core::fmt::Arguments::new" => Self::FormatArguments,
            "core::mem::size_of"
            | "core::mem::size_of_val"
            | "core::mem::align_of"
            | "core::mem::align_of_val"
            | "core::intrinsics::size_of"
            | "core::intrinsics::align_of" => Self::Layout,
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
            SpecialCall::parse("core::intrinsics::transmute"),
            Some(SpecialCall::Transmute)
        );
        assert_eq!(SpecialCall::parse("core::fmt::format"), None);
    }
}
