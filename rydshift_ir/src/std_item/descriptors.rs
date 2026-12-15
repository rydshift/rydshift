//! The traits of `std::os::fd` a value that holds a file descriptor has, and `io::IsTerminal`: each
//! has one method, of the value or of the descriptor's number.

/// A trait whose one method gives the descriptor a value holds, makes a value of one, or asks
/// what it is.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum DescriptorTrait {
    /// `AsFd::as_fd`, which lends it.
    AsFd,
    /// `AsRawFd::as_raw_fd`, its number.
    AsRawFd,
    /// `FromRawFd::from_raw_fd`, a value that owns the descriptor of a number.
    FromRawFd,
    /// `IntoRawFd::into_raw_fd`, its number, the value consumed and the descriptor left open.
    IntoRawFd,
    /// `IsTerminal::is_terminal`, which only the standard library implements.
    IsTerminal,
}

impl DescriptorTrait {
    pub const ALL: [Self; 5] = [
        Self::AsFd,
        Self::AsRawFd,
        Self::FromRawFd,
        Self::IntoRawFd,
        Self::IsTerminal,
    ];

    /// Its definition path.
    pub const fn path(self) -> &'static str {
        match self {
            Self::AsFd => "std::os::fd::owned::AsFd",
            Self::AsRawFd => "std::os::fd::raw::AsRawFd",
            Self::FromRawFd => "std::os::fd::raw::FromRawFd",
            Self::IntoRawFd => "std::os::fd::raw::IntoRawFd",
            Self::IsTerminal => "std::io::stdio::IsTerminal",
        }
    }

    /// The name of its method in Rust.
    pub const fn method(self) -> &'static str {
        match self {
            Self::AsFd => "as_fd",
            Self::AsRawFd => "as_raw_fd",
            Self::FromRawFd => "from_raw_fd",
            Self::IntoRawFd => "into_raw_fd",
            Self::IsTerminal => "is_terminal",
        }
    }

    /// The name of its method in each back end's runtime.
    pub const fn runtime_method(self) -> &'static str {
        match self {
            Self::AsFd => "asFd",
            Self::AsRawFd => "asRawFd",
            Self::FromRawFd => "fromRawFd",
            Self::IntoRawFd => "intoRawFd",
            Self::IsTerminal => "isTerminal",
        }
    }

    /// Its name in each back end's runtime.
    pub const fn runtime_name(self) -> &'static str {
        match self {
            Self::AsFd => "AsFd",
            Self::AsRawFd => "AsRawFd",
            Self::FromRawFd => "FromRawFd",
            Self::IntoRawFd => "IntoRawFd",
            Self::IsTerminal => "IsTerminal",
        }
    }

    pub fn parse(path: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|descriptor| descriptor.path() == path)
    }

    /// The trait whose method `path` names.
    pub fn of_method(path: &str) -> Option<Self> {
        let (held, method) = path.rsplit_once("::")?;
        Self::parse(held).filter(|descriptor| descriptor.method() == method)
    }

    /// Whether its method takes the value itself, which an object of the trait has no call of.
    pub const fn consumes(self) -> bool {
        match self {
            Self::IntoRawFd | Self::FromRawFd => true,
            Self::AsFd | Self::AsRawFd | Self::IsTerminal => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DescriptorTrait;

    #[test]
    fn a_method_names_its_trait() {
        for descriptor in DescriptorTrait::ALL {
            assert_eq!(DescriptorTrait::parse(descriptor.path()), Some(descriptor));
            let method = format!("{}::{}", descriptor.path(), descriptor.method());
            assert_eq!(DescriptorTrait::of_method(&method), Some(descriptor));
        }
        assert_eq!(
            DescriptorTrait::of_method("std::os::fd::owned::AsFd::other"),
            None
        );
    }
}
