//! Addresses of the internet and its sockets: what they hold, what they say of themselves, and
//! their text.

parsed_items! {
    /// A function of `core::net`, each a call of the runtime's handed the same operands.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum NetFunction {
        IpIsUnspecified = "core::net::ip_addr::IpAddr::is_unspecified",
        IpIsLoopback = "core::net::ip_addr::IpAddr::is_loopback",
        IpIsGlobal = "core::net::ip_addr::IpAddr::is_global",
        IpIsMulticast = "core::net::ip_addr::IpAddr::is_multicast",
        IpIsDocumentation = "core::net::ip_addr::IpAddr::is_documentation",
        IpIsBenchmarking = "core::net::ip_addr::IpAddr::is_benchmarking",
        IpIsIpv4 = "core::net::ip_addr::IpAddr::is_ipv4",
        IpIsIpv6 = "core::net::ip_addr::IpAddr::is_ipv6",
        IpToCanonical = "core::net::ip_addr::IpAddr::to_canonical",
        IpAsOctets = "core::net::ip_addr::IpAddr::as_octets",
        IpUnspecifiedFrom = "core::net::ip_addr::IpAddr::unspecified_from",
        IpParseAscii = "core::net::ip_addr::IpAddr::parse_ascii",
        V4New = "core::net::ip_addr::Ipv4Addr::new",
        V4ToBits = "core::net::ip_addr::Ipv4Addr::to_bits",
        V4FromBits = "core::net::ip_addr::Ipv4Addr::from_bits",
        V4Octets = "core::net::ip_addr::Ipv4Addr::octets",
        V4FromOctets = "core::net::ip_addr::Ipv4Addr::from_octets",
        V4AsOctets = "core::net::ip_addr::Ipv4Addr::as_octets",
        V4IsUnspecified = "core::net::ip_addr::Ipv4Addr::is_unspecified",
        V4IsLoopback = "core::net::ip_addr::Ipv4Addr::is_loopback",
        V4IsPrivate = "core::net::ip_addr::Ipv4Addr::is_private",
        V4IsLinkLocal = "core::net::ip_addr::Ipv4Addr::is_link_local",
        V4IsGlobal = "core::net::ip_addr::Ipv4Addr::is_global",
        V4IsShared = "core::net::ip_addr::Ipv4Addr::is_shared",
        V4IsBenchmarking = "core::net::ip_addr::Ipv4Addr::is_benchmarking",
        V4IsReserved = "core::net::ip_addr::Ipv4Addr::is_reserved",
        V4IsMulticast = "core::net::ip_addr::Ipv4Addr::is_multicast",
        V4IsBroadcast = "core::net::ip_addr::Ipv4Addr::is_broadcast",
        V4IsDocumentation = "core::net::ip_addr::Ipv4Addr::is_documentation",
        V4ToIpv6Compatible = "core::net::ip_addr::Ipv4Addr::to_ipv6_compatible",
        V4ToIpv6Mapped = "core::net::ip_addr::Ipv4Addr::to_ipv6_mapped",
        V4ParseAscii = "core::net::ip_addr::Ipv4Addr::parse_ascii",
        V6New = "core::net::ip_addr::Ipv6Addr::new",
        V6ToBits = "core::net::ip_addr::Ipv6Addr::to_bits",
        V6FromBits = "core::net::ip_addr::Ipv6Addr::from_bits",
        V6Segments = "core::net::ip_addr::Ipv6Addr::segments",
        V6FromSegments = "core::net::ip_addr::Ipv6Addr::from_segments",
        V6IsUnspecified = "core::net::ip_addr::Ipv6Addr::is_unspecified",
        V6IsLoopback = "core::net::ip_addr::Ipv6Addr::is_loopback",
        V6IsGlobal = "core::net::ip_addr::Ipv6Addr::is_global",
        V6IsUniqueLocal = "core::net::ip_addr::Ipv6Addr::is_unique_local",
        V6IsUnicast = "core::net::ip_addr::Ipv6Addr::is_unicast",
        V6IsUnicastLinkLocal = "core::net::ip_addr::Ipv6Addr::is_unicast_link_local",
        V6IsDocumentation = "core::net::ip_addr::Ipv6Addr::is_documentation",
        V6IsBenchmarking = "core::net::ip_addr::Ipv6Addr::is_benchmarking",
        V6IsUnicastGlobal = "core::net::ip_addr::Ipv6Addr::is_unicast_global",
        V6IsMulticast = "core::net::ip_addr::Ipv6Addr::is_multicast",
        V6MulticastScope = "core::net::ip_addr::Ipv6Addr::multicast_scope",
        V6IsIpv4Mapped = "core::net::ip_addr::Ipv6Addr::is_ipv4_mapped",
        V6ToIpv4Mapped = "core::net::ip_addr::Ipv6Addr::to_ipv4_mapped",
        V6ToIpv4 = "core::net::ip_addr::Ipv6Addr::to_ipv4",
        V6ToCanonical = "core::net::ip_addr::Ipv6Addr::to_canonical",
        V6Octets = "core::net::ip_addr::Ipv6Addr::octets",
        V6FromOctets = "core::net::ip_addr::Ipv6Addr::from_octets",
        V6AsOctets = "core::net::ip_addr::Ipv6Addr::as_octets",
        V6ParseAscii = "core::net::ip_addr::Ipv6Addr::parse_ascii",
        SocketNew = "core::net::socket_addr::SocketAddr::new",
        SocketIp = "core::net::socket_addr::SocketAddr::ip",
        SocketSetIp = "core::net::socket_addr::SocketAddr::set_ip",
        SocketPort = "core::net::socket_addr::SocketAddr::port",
        SocketSetPort = "core::net::socket_addr::SocketAddr::set_port",
        SocketIsIpv4 = "core::net::socket_addr::SocketAddr::is_ipv4",
        SocketIsIpv6 = "core::net::socket_addr::SocketAddr::is_ipv6",
        SocketUnspecifiedFrom = "core::net::socket_addr::SocketAddr::unspecified_from",
        SocketParseAscii = "core::net::socket_addr::SocketAddr::parse_ascii",
        SocketV4New = "core::net::socket_addr::SocketAddrV4::new",
        SocketV4Ip = "core::net::socket_addr::SocketAddrV4::ip",
        SocketV4SetIp = "core::net::socket_addr::SocketAddrV4::set_ip",
        SocketV4Port = "core::net::socket_addr::SocketAddrV4::port",
        SocketV4SetPort = "core::net::socket_addr::SocketAddrV4::set_port",
        SocketV4ParseAscii = "core::net::socket_addr::SocketAddrV4::parse_ascii",
        SocketV6New = "core::net::socket_addr::SocketAddrV6::new",
        SocketV6Ip = "core::net::socket_addr::SocketAddrV6::ip",
        SocketV6SetIp = "core::net::socket_addr::SocketAddrV6::set_ip",
        SocketV6Port = "core::net::socket_addr::SocketAddrV6::port",
        SocketV6SetPort = "core::net::socket_addr::SocketAddrV6::set_port",
        SocketV6Flowinfo = "core::net::socket_addr::SocketAddrV6::flowinfo",
        SocketV6SetFlowinfo = "core::net::socket_addr::SocketAddrV6::set_flowinfo",
        SocketV6ScopeId = "core::net::socket_addr::SocketAddrV6::scope_id",
        SocketV6SetScopeId = "core::net::socket_addr::SocketAddrV6::set_scope_id",
        SocketV6ParseAscii = "core::net::socket_addr::SocketAddrV6::parse_ascii",
    }
}

impl NetFunction {
    /// The name of the runtime's function: Rust's, in camel case, after the type it is of.
    pub const fn runtime_name(self) -> &'static str {
        match self {
            Self::IpIsUnspecified | Self::V4IsUnspecified | Self::V6IsUnspecified => {
                "isUnspecified"
            }
            Self::IpIsLoopback | Self::V4IsLoopback | Self::V6IsLoopback => "isLoopback",
            Self::IpIsGlobal | Self::V4IsGlobal | Self::V6IsGlobal => "isGlobal",
            Self::IpIsMulticast | Self::V4IsMulticast | Self::V6IsMulticast => "isMulticast",
            Self::IpIsDocumentation | Self::V4IsDocumentation | Self::V6IsDocumentation => {
                "isDocumentation"
            }
            Self::IpIsBenchmarking | Self::V4IsBenchmarking | Self::V6IsBenchmarking => {
                "isBenchmarking"
            }
            Self::IpIsIpv4 | Self::SocketIsIpv4 => "isIpv4",
            Self::IpIsIpv6 | Self::SocketIsIpv6 => "isIpv6",
            Self::IpToCanonical | Self::V6ToCanonical => "toCanonical",
            Self::IpAsOctets | Self::V4AsOctets | Self::V6AsOctets => "asOctets",
            Self::IpUnspecifiedFrom | Self::SocketUnspecifiedFrom => "unspecifiedFrom",
            Self::IpParseAscii
            | Self::V4ParseAscii
            | Self::V6ParseAscii
            | Self::SocketParseAscii
            | Self::SocketV4ParseAscii
            | Self::SocketV6ParseAscii => "parseAscii",
            Self::V4New | Self::V6New | Self::SocketNew | Self::SocketV4New | Self::SocketV6New => {
                "new"
            }
            Self::V4ToBits | Self::V6ToBits => "toBits",
            Self::V4FromBits | Self::V6FromBits => "fromBits",
            Self::V4Octets | Self::V6Octets => "octets",
            Self::V4FromOctets | Self::V6FromOctets => "fromOctets",
            Self::V4IsPrivate => "isPrivate",
            Self::V4IsLinkLocal => "isLinkLocal",
            Self::V4IsShared => "isShared",
            Self::V4IsReserved => "isReserved",
            Self::V4IsBroadcast => "isBroadcast",
            Self::V4ToIpv6Compatible => "toIpv6Compatible",
            Self::V4ToIpv6Mapped => "toIpv6Mapped",
            Self::V6Segments => "segments",
            Self::V6FromSegments => "fromSegments",
            Self::V6IsUniqueLocal => "isUniqueLocal",
            Self::V6IsUnicast => "isUnicast",
            Self::V6IsUnicastLinkLocal => "isUnicastLinkLocal",
            Self::V6IsUnicastGlobal => "isUnicastGlobal",
            Self::V6MulticastScope => "multicastScope",
            Self::V6IsIpv4Mapped => "isIpv4Mapped",
            Self::V6ToIpv4Mapped => "toIpv4Mapped",
            Self::V6ToIpv4 => "toIpv4",
            Self::SocketIp | Self::SocketV4Ip | Self::SocketV6Ip => "ip",
            Self::SocketSetIp | Self::SocketV4SetIp | Self::SocketV6SetIp => "setIp",
            Self::SocketPort | Self::SocketV4Port | Self::SocketV6Port => "port",
            Self::SocketSetPort | Self::SocketV4SetPort | Self::SocketV6SetPort => "setPort",
            Self::SocketV6Flowinfo => "flowinfo",
            Self::SocketV6SetFlowinfo => "setFlowinfo",
            Self::SocketV6ScopeId => "scopeId",
            Self::SocketV6SetScopeId => "setScopeId",
        }
    }

    /// The type whose function it is.
    pub const fn of(self) -> NetType {
        match self {
            Self::IpIsUnspecified
            | Self::IpIsLoopback
            | Self::IpIsGlobal
            | Self::IpIsMulticast
            | Self::IpIsDocumentation
            | Self::IpIsBenchmarking
            | Self::IpIsIpv4
            | Self::IpIsIpv6
            | Self::IpToCanonical
            | Self::IpAsOctets
            | Self::IpUnspecifiedFrom
            | Self::IpParseAscii => NetType::IpAddr,
            Self::V4New
            | Self::V4ToBits
            | Self::V4FromBits
            | Self::V4Octets
            | Self::V4FromOctets
            | Self::V4AsOctets
            | Self::V4IsUnspecified
            | Self::V4IsLoopback
            | Self::V4IsPrivate
            | Self::V4IsLinkLocal
            | Self::V4IsGlobal
            | Self::V4IsShared
            | Self::V4IsBenchmarking
            | Self::V4IsReserved
            | Self::V4IsMulticast
            | Self::V4IsBroadcast
            | Self::V4IsDocumentation
            | Self::V4ToIpv6Compatible
            | Self::V4ToIpv6Mapped
            | Self::V4ParseAscii => NetType::Ipv4Addr,
            Self::V6New
            | Self::V6ToBits
            | Self::V6FromBits
            | Self::V6Segments
            | Self::V6FromSegments
            | Self::V6IsUnspecified
            | Self::V6IsLoopback
            | Self::V6IsGlobal
            | Self::V6IsUniqueLocal
            | Self::V6IsUnicast
            | Self::V6IsUnicastLinkLocal
            | Self::V6IsDocumentation
            | Self::V6IsBenchmarking
            | Self::V6IsUnicastGlobal
            | Self::V6IsMulticast
            | Self::V6MulticastScope
            | Self::V6IsIpv4Mapped
            | Self::V6ToIpv4Mapped
            | Self::V6ToIpv4
            | Self::V6ToCanonical
            | Self::V6Octets
            | Self::V6FromOctets
            | Self::V6AsOctets
            | Self::V6ParseAscii => NetType::Ipv6Addr,
            Self::SocketNew
            | Self::SocketIp
            | Self::SocketSetIp
            | Self::SocketPort
            | Self::SocketSetPort
            | Self::SocketIsIpv4
            | Self::SocketIsIpv6
            | Self::SocketUnspecifiedFrom
            | Self::SocketParseAscii => NetType::SocketAddr,
            Self::SocketV4New
            | Self::SocketV4Ip
            | Self::SocketV4SetIp
            | Self::SocketV4Port
            | Self::SocketV4SetPort
            | Self::SocketV4ParseAscii => NetType::SocketAddrV4,
            Self::SocketV6New
            | Self::SocketV6Ip
            | Self::SocketV6SetIp
            | Self::SocketV6Port
            | Self::SocketV6SetPort
            | Self::SocketV6Flowinfo
            | Self::SocketV6SetFlowinfo
            | Self::SocketV6ScopeId
            | Self::SocketV6SetScopeId
            | Self::SocketV6ParseAscii => NetType::SocketAddrV6,
        }
    }

    /// Whether the function changes the address its first operand borrows mutably.
    pub const fn changes_receiver(self) -> bool {
        matches!(
            self,
            Self::SocketSetIp
                | Self::SocketSetPort
                | Self::SocketV4SetIp
                | Self::SocketV4SetPort
                | Self::SocketV6SetIp
                | Self::SocketV6SetPort
                | Self::SocketV6SetFlowinfo
                | Self::SocketV6SetScopeId
        )
    }
}

/// A type of `core::net`, whose runtime namespace holds its functions.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NetType {
    IpAddr,
    Ipv4Addr,
    Ipv6Addr,
    SocketAddr,
    SocketAddrV4,
    SocketAddrV6,
}
