//! The impls of `core::net` between types: each `From` between the addresses, their bits, their
//! arrays and their sockets, and an `IpAddr` compared with one version's address.

use super::StdType;
use crate::types::{ArrayLength, IntType, Type};

/// A value converted to or from an address.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum NetValue {
    Ip,
    V4,
    V6,
    Socket,
    SocketV4,
    SocketV6,
    Bits32,
    Bits128,
    Octets4,
    Octets16,
    Segments,
}

impl NetValue {
    fn of(ty: &Type) -> Option<Self> {
        if let Type::Std(standard, _) = ty {
            return [
                (StdType::IpAddr, Self::Ip),
                (StdType::Ipv4Addr, Self::V4),
                (StdType::Ipv6Addr, Self::V6),
                (StdType::SocketAddr, Self::Socket),
                (StdType::SocketAddrV4, Self::SocketV4),
                (StdType::SocketAddrV6, Self::SocketV6),
            ]
            .into_iter()
            .find_map(|(named, value)| (named == *standard).then_some(value));
        }
        if *ty == Type::Int(IntType::U32) {
            return Some(Self::Bits32);
        }
        if *ty == Type::Int(IntType::U128) {
            return Some(Self::Bits128);
        }
        let Type::Array {
            element,
            length: ArrayLength::Constant(length),
        } = ty
        else {
            return None;
        };
        [
            (IntType::U8, 4, Self::Octets4),
            (IntType::U8, 16, Self::Octets16),
            (IntType::U16, 8, Self::Segments),
        ]
        .into_iter()
        .find_map(|(int, count, value)| {
            (**element == Type::Int(int) && *length == count).then_some(value)
        })
    }
}

/// What an `IpAddr` is made of by its `Into`, as `SocketAddr::from((ip, port))` takes one.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IpInto {
    Same,
    V4,
    V6,
    Octets4,
    Octets16,
    Segments,
}

/// A `From` of `core::net`'s.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NetConversion {
    /// An `IpAddr` of what its `Into` makes one of.
    Ip(IpInto),
    V4FromBits,
    V4ToBits,
    V4FromOctets,
    V6FromBits,
    V6ToBits,
    V6FromOctets,
    V6FromSegments,
    SocketFromV4,
    SocketFromV6,
    /// A socket address of a pair of what makes an `IpAddr` and a port.
    SocketFromPair(IpInto),
}

impl NetConversion {
    /// The conversion of a value of `from` into a `to`, where one of `core::net`'s is.
    pub fn of(from: &Type, to: &Type) -> Option<Self> {
        let target = NetValue::of(to)?;
        if let (Type::Tuple(parts), NetValue::Socket) = (from, target)
            && let [ip, Type::Int(IntType::U16)] = parts.as_slice()
        {
            return Self::ip_into(NetValue::of(ip)?).map(Self::SocketFromPair);
        }
        let source = NetValue::of(from)?;
        if target == NetValue::Ip {
            return Self::ip_into(source).map(Self::Ip);
        }
        [
            (NetValue::Bits32, NetValue::V4, Self::V4FromBits),
            (NetValue::V4, NetValue::Bits32, Self::V4ToBits),
            (NetValue::Octets4, NetValue::V4, Self::V4FromOctets),
            (NetValue::Bits128, NetValue::V6, Self::V6FromBits),
            (NetValue::V6, NetValue::Bits128, Self::V6ToBits),
            (NetValue::Octets16, NetValue::V6, Self::V6FromOctets),
            (NetValue::Segments, NetValue::V6, Self::V6FromSegments),
            (NetValue::SocketV4, NetValue::Socket, Self::SocketFromV4),
            (NetValue::SocketV6, NetValue::Socket, Self::SocketFromV6),
        ]
        .into_iter()
        .find_map(|(made_from, made, conversion)| {
            (made_from == source && made == target).then_some(conversion)
        })
    }

    fn ip_into(source: NetValue) -> Option<IpInto> {
        [
            (NetValue::Ip, IpInto::Same),
            (NetValue::V4, IpInto::V4),
            (NetValue::V6, IpInto::V6),
            (NetValue::Octets4, IpInto::Octets4),
            (NetValue::Octets16, IpInto::Octets16),
            (NetValue::Segments, IpInto::Segments),
        ]
        .into_iter()
        .find_map(|(value, into)| (value == source).then_some(into))
    }
}

/// An `IpAddr` beside one version's address, in a `PartialEq` or a `PartialOrd`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NetComparison {
    IpWithV4,
    IpWithV6,
    V4WithIp,
    V6WithIp,
}

impl NetComparison {
    /// The comparison of a value of `own` with one of `other`, where `core::net` has one.
    pub fn of(own: &Type, other: &Type) -> Option<Self> {
        let pair = (NetValue::of(own)?, NetValue::of(other)?);
        [
            ((NetValue::Ip, NetValue::V4), Self::IpWithV4),
            ((NetValue::Ip, NetValue::V6), Self::IpWithV6),
            ((NetValue::V4, NetValue::Ip), Self::V4WithIp),
            ((NetValue::V6, NetValue::Ip), Self::V6WithIp),
        ]
        .into_iter()
        .find_map(|(compared, comparison)| (compared == pair).then_some(comparison))
    }
}
