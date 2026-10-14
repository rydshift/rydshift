//! Compiler hints with observable runtime behavior.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HintFunction {
    /// `black_box` and `convert::identity`: the argument itself.
    BlackBox,
}

impl HintFunction {
    pub fn parse(path: &str) -> Option<Self> {
        match path {
            "core::hint::black_box" | "core::convert::identity" => Some(Self::BlackBox),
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
    }
}
