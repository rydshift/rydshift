//! Errors of `core::io` and `alloc::io`.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum IoFunction {
    New,
    Other,
    Kind,
    GetRef,
    IntoInner,
}

impl IoFunction {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "alloc::io::error::new"
            | "alloc::io::error::Error::new"
            | "core::io::error::Error::new"
            | "alloc::io::error::<impl std::io::Error>::new" => Self::New,
            "alloc::io::error::other"
            | "alloc::io::error::Error::other"
            | "core::io::error::Error::other"
            | "alloc::io::error::<impl std::io::Error>::other" => Self::Other,
            "core::io::error::Error::kind" => Self::Kind,
            "core::io::error::Error::get_ref" => Self::GetRef,
            "alloc::io::error::into_inner"
            | "alloc::io::error::Error::into_inner"
            | "core::io::error::Error::into_inner"
            | "alloc::io::error::<impl std::io::Error>::into_inner" => Self::IntoInner,
            _ => return None,
        })
    }
}
