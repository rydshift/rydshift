//! The witnesses of `core::net`'s impls between types: each `From` between the addresses, their
//! bits, their arrays and their sockets, and an `IpAddr` compared with one version's address.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::net_conversions::{IpInto, NetComparison, NetConversion};
use rydshift_ir::types::Type;

use super::super::{Witnessed, runtime_type};
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// The runtime's witness of the `From` that makes an `IpAddr` by `into`.
fn ip_into(into: IpInto) -> SwiftType {
    let ip = |name: &str| runtime_type(Runtime::IpAddr, Vec::new()).member(name, Vec::new());
    match into {
        IpInto::Same => runtime_type(Runtime::Reflexive, vec![Runtime::IpAddr.ty(Vec::new())]),
        IpInto::V4 => ip("FromIpv4"),
        IpInto::V6 => ip("FromIpv6"),
        IpInto::Octets4 => ip("FromOctets4"),
        IpInto::Octets16 => ip("FromOctets16"),
        IpInto::Segments => ip("FromSegments"),
    }
}

/// The witness of the `From` of `core::net`'s that makes a `target` of a `source`, where one is.
pub(super) fn net_from(source: &Type, target: &Type) -> Option<SwiftType> {
    let member =
        |runtime: Runtime, name: &str| runtime_type(runtime, Vec::new()).member(name, Vec::new());
    Some(match NetConversion::of(source, target)? {
        NetConversion::Ip(into) => ip_into(into),
        NetConversion::V4FromBits => member(Runtime::Ipv4Addr, "FromBits"),
        NetConversion::V4ToBits => member(Runtime::Ipv4Addr, "ToBits"),
        NetConversion::V4FromOctets => member(Runtime::Ipv4Addr, "FromOctets"),
        NetConversion::V6FromBits => member(Runtime::Ipv6Addr, "FromBits"),
        NetConversion::V6ToBits => member(Runtime::Ipv6Addr, "ToBits"),
        NetConversion::V6FromOctets => member(Runtime::Ipv6Addr, "FromOctets"),
        NetConversion::V6FromSegments => member(Runtime::Ipv6Addr, "FromSegments"),
        NetConversion::SocketFromV4 => member(Runtime::SocketAddr, "FromV4"),
        NetConversion::SocketFromV6 => member(Runtime::SocketAddr, "FromV6"),
        NetConversion::SocketFromPair(into) => {
            runtime_type(Runtime::SocketAddr, Vec::new()).member("FromPair", vec![ip_into(into)])
        }
    })
}

/// The witness of an `IpAddr`'s `PartialEq` or `PartialOrd` with one version's address, or of
/// that address's with an `IpAddr`, where `proof` selects one.
pub(in crate::witnesses) fn net_comparison(
    witnessed: Witnessed,
    proof: &Proof,
) -> Option<SwiftType> {
    let comparison = NetComparison::of(
        proof.trait_ref.self_ty.peel_references(),
        proof.trait_ref.arguments.first()?.peel_references(),
    )?;
    let (runtime, against) = match comparison {
        NetComparison::IpWithV4 => (Runtime::IpAddr, "Ipv4"),
        NetComparison::IpWithV6 => (Runtime::IpAddr, "Ipv6"),
        NetComparison::V4WithIp => (Runtime::Ipv4Addr, "Ip"),
        NetComparison::V6WithIp => (Runtime::Ipv6Addr, "Ip"),
    };
    let trait_name = if witnessed == Witnessed::PartialEq {
        "PartialEq"
    } else if witnessed == Witnessed::PartialOrd {
        "PartialOrd"
    } else {
        return None;
    };
    Some(runtime_type(runtime, Vec::new()).member(&format!("{trait_name}{against}"), Vec::new()))
}
