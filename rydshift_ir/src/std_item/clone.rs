//! Clone operations.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum CloneFunction {
    Clone,
    /// `Clone::clone_from`: the target takes a copy of the source.
    CloneFrom,
    Default,
}

impl CloneFunction {
    pub fn parse(path: &str) -> Option<Self> {
        match path {
            "core::clone::Clone::clone" => Some(Self::Clone),
            "core::clone::Clone::clone_from" => Some(Self::CloneFrom),
            "core::default::Default::default" => Some(Self::Default),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CloneFunction;

    #[test]
    fn parses_clone_functions() {
        assert_eq!(
            CloneFunction::parse("core::clone::Clone::clone"),
            Some(CloneFunction::Clone)
        );
        assert_eq!(CloneFunction::parse("core::clone::Clone::unknown"), None);
    }
}
