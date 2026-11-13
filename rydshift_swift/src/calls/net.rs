//! The addresses of `core::net`: the runtime's structs and enums, made by their statics and asked
//! by their methods, and a socket address set through the `MutRef` that borrows it.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::net::{NetFunction, NetType};
use rydshift_ir::symbol::SpanId;

use super::library::called::{Called, Panics};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn net_call(
        &mut self,
        function: NetFunction,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let name = function.runtime_name();
        let called = if made(function) {
            Called::Made(net_runtime(function.of()), name)
        } else {
            Called::Method(name)
        };
        self.runtime_call(called, Panics::Never, arguments, span, out)
    }
}

/// Whether `function` is a static of its type's: one that makes an address of what it is handed.
const fn made(function: NetFunction) -> bool {
    match function {
        NetFunction::V4New
        | NetFunction::V6New
        | NetFunction::SocketNew
        | NetFunction::SocketV4New
        | NetFunction::SocketV6New
        | NetFunction::V4FromBits
        | NetFunction::V6FromBits
        | NetFunction::V4FromOctets
        | NetFunction::V6FromOctets
        | NetFunction::V6FromSegments
        | NetFunction::IpParseAscii
        | NetFunction::V4ParseAscii
        | NetFunction::V6ParseAscii
        | NetFunction::SocketParseAscii
        | NetFunction::SocketV4ParseAscii
        | NetFunction::SocketV6ParseAscii
        | NetFunction::IpUnspecifiedFrom
        | NetFunction::SocketUnspecifiedFrom => true,
        NetFunction::IpIsUnspecified
        | NetFunction::IpIsLoopback
        | NetFunction::IpIsGlobal
        | NetFunction::IpIsMulticast
        | NetFunction::IpIsDocumentation
        | NetFunction::IpIsBenchmarking
        | NetFunction::IpIsIpv4
        | NetFunction::IpIsIpv6
        | NetFunction::IpToCanonical
        | NetFunction::IpAsOctets
        | NetFunction::V4ToBits
        | NetFunction::V4Octets
        | NetFunction::V4AsOctets
        | NetFunction::V4IsUnspecified
        | NetFunction::V4IsLoopback
        | NetFunction::V4IsPrivate
        | NetFunction::V4IsLinkLocal
        | NetFunction::V4IsGlobal
        | NetFunction::V4IsShared
        | NetFunction::V4IsBenchmarking
        | NetFunction::V4IsReserved
        | NetFunction::V4IsMulticast
        | NetFunction::V4IsBroadcast
        | NetFunction::V4IsDocumentation
        | NetFunction::V4ToIpv6Compatible
        | NetFunction::V4ToIpv6Mapped
        | NetFunction::V6ToBits
        | NetFunction::V6Segments
        | NetFunction::V6IsUnspecified
        | NetFunction::V6IsLoopback
        | NetFunction::V6IsGlobal
        | NetFunction::V6IsUniqueLocal
        | NetFunction::V6IsUnicast
        | NetFunction::V6IsUnicastLinkLocal
        | NetFunction::V6IsDocumentation
        | NetFunction::V6IsBenchmarking
        | NetFunction::V6IsUnicastGlobal
        | NetFunction::V6IsMulticast
        | NetFunction::V6MulticastScope
        | NetFunction::V6IsIpv4Mapped
        | NetFunction::V6ToIpv4Mapped
        | NetFunction::V6ToIpv4
        | NetFunction::V6ToCanonical
        | NetFunction::V6Octets
        | NetFunction::V6AsOctets
        | NetFunction::SocketIp
        | NetFunction::SocketSetIp
        | NetFunction::SocketPort
        | NetFunction::SocketSetPort
        | NetFunction::SocketIsIpv4
        | NetFunction::SocketIsIpv6
        | NetFunction::SocketV4Ip
        | NetFunction::SocketV4SetIp
        | NetFunction::SocketV4Port
        | NetFunction::SocketV4SetPort
        | NetFunction::SocketV6Ip
        | NetFunction::SocketV6SetIp
        | NetFunction::SocketV6Port
        | NetFunction::SocketV6SetPort
        | NetFunction::SocketV6Flowinfo
        | NetFunction::SocketV6SetFlowinfo
        | NetFunction::SocketV6ScopeId
        | NetFunction::SocketV6SetScopeId => false,
    }
}

/// The runtime's type of `ty`.
pub(crate) const fn net_runtime(ty: NetType) -> Runtime {
    match ty {
        NetType::IpAddr => Runtime::IpAddr,
        NetType::Ipv4Addr => Runtime::Ipv4Addr,
        NetType::Ipv6Addr => Runtime::Ipv6Addr,
        NetType::SocketAddr => Runtime::SocketAddr,
        NetType::SocketAddrV4 => Runtime::SocketAddrV4,
        NetType::SocketAddrV6 => Runtime::SocketAddrV6,
    }
}

/// The runtime's type of an address of `core::net`, where `standard` is one.
pub(crate) fn net_runtime_of(standard: StdType) -> Option<Runtime> {
    [
        (StdType::IpAddr, Runtime::IpAddr),
        (StdType::Ipv4Addr, Runtime::Ipv4Addr),
        (StdType::Ipv6Addr, Runtime::Ipv6Addr),
        (StdType::SocketAddr, Runtime::SocketAddr),
        (StdType::SocketAddrV4, Runtime::SocketAddrV4),
        (StdType::SocketAddrV6, Runtime::SocketAddrV6),
    ]
    .into_iter()
    .find_map(|(named, runtime)| (named == standard).then_some(runtime))
}
