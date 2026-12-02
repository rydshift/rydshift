//! The constants of the standard library that are values of its types.

parsed_items! {
    /// A constant of the standard library that is a value of one of its types.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum StdConstant {
        DurationZero = "core::time::Duration::ZERO",
        DurationMax = "core::time::Duration::MAX",
        DurationSecond = "core::time::Duration::SECOND",
        DurationMillisecond = "core::time::Duration::MILLISECOND",
        DurationMicrosecond = "core::time::Duration::MICROSECOND",
        DurationNanosecond = "core::time::Duration::NANOSECOND",
        UnixEpoch = "std::time::SystemTime::UNIX_EPOCH" | "std::time::UNIX_EPOCH",
        OnceInit = "std::sync::once::ONCE_INIT",
        ExitSuccess = "std::process::ExitCode::SUCCESS",
        ExitFailure = "std::process::ExitCode::FAILURE",
        Ipv4Localhost = "core::net::ip_addr::Ipv4Addr::LOCALHOST",
        Ipv6Localhost = "core::net::ip_addr::Ipv6Addr::LOCALHOST",
        Ipv4Unspecified = "core::net::ip_addr::Ipv4Addr::UNSPECIFIED",
        Ipv4Broadcast = "core::net::ip_addr::Ipv4Addr::BROADCAST",
        Ipv6Unspecified = "core::net::ip_addr::Ipv6Addr::UNSPECIFIED",
    }
}
