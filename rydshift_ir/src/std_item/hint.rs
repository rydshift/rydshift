//! Compiler hints with observable runtime behavior.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum HintFunction {
    /// `black_box` and `convert::identity`: the argument itself.
    BlackBox,
    /// `spin_loop`: a target-specific processor hint with no semantic effect.
    SpinLoop,
}

impl HintFunction {
    pub fn parse(path: &str) -> Option<Self> {
        match path {
            "core::hint::black_box" | "core::convert::identity" => Some(Self::BlackBox),
            "core::hint::spin_loop" => Some(Self::SpinLoop),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::HintFunction;

    #[test]
    fn parses_hint_functions() {
        assert_eq!(
            HintFunction::parse("core::hint::black_box"),
            Some(HintFunction::BlackBox)
        );
        assert_eq!(
            HintFunction::parse("core::hint::spin_loop"),
            Some(HintFunction::SpinLoop)
        );
    }
}
