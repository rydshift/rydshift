//! Operations on places from `core::mem`.

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MemFunction {
    Swap,
    Replace,
    Take,
    Drop,
}

impl MemFunction {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::mem::swap" => Self::Swap,
            "core::mem::replace" => Self::Replace,
            "core::mem::take" => Self::Take,
            "core::mem::drop" => Self::Drop,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::MemFunction;

    #[test]
    fn parses_memory_functions() {
        assert_eq!(
            MemFunction::parse("core::mem::swap"),
            Some(MemFunction::Swap)
        );
        assert_eq!(MemFunction::parse("core::mem::unknown"), None);
    }
}
