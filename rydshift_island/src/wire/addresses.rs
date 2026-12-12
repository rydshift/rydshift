//! The addresses of `net`: an IP address as the integer of its bits, a socket address as its IP
//! address, its port and what a version 6 one has beside them, and either of two versions as the
//! number of its variant, then its address.

use crate::__rydshift_extern_std::net::{
    IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6,
};
use crate::__rydshift_extern_std::vec::Vec;

use super::{Decode, Encode, Input, Malformed, TooLong, decode_variant, encode_variant};

impl Encode for Ipv4Addr {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        u32::from(*self).encode(output)
    }
}

impl Decode for Ipv4Addr {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        u32::decode(input).map(Ipv4Addr::from)
    }
}

impl Encode for Ipv6Addr {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        u128::from(*self).encode(output)
    }
}

impl Decode for Ipv6Addr {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        u128::decode(input).map(Ipv6Addr::from)
    }
}

impl Encode for SocketAddrV4 {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.ip().encode(output)?;
        self.port().encode(output)
    }
}

impl Decode for SocketAddrV4 {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let address = Ipv4Addr::decode(input)?;
        Ok(SocketAddrV4::new(address, u16::decode(input)?))
    }
}

impl Encode for SocketAddrV6 {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.ip().encode(output)?;
        self.port().encode(output)?;
        self.flowinfo().encode(output)?;
        self.scope_id().encode(output)
    }
}

impl Decode for SocketAddrV6 {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let address = Ipv6Addr::decode(input)?;
        let port = u16::decode(input)?;
        let flow = u32::decode(input)?;
        Ok(SocketAddrV6::new(address, port, flow, u32::decode(input)?))
    }
}

macro_rules! of_either_version {
    ($($either:ident $fourth:ident $sixth:ident)*) => {$(
        impl Encode for $either {
            fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                match self {
                    $either::V4(address) => {
                        encode_variant(0, output)?;
                        address.encode(output)
                    }
                    $either::V6(address) => {
                        encode_variant(1, output)?;
                        address.encode(output)
                    }
                }
            }
        }

        impl Decode for $either {
            fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
                match decode_variant(input)? {
                    0 => $fourth::decode(input).map($either::V4),
                    1 => $sixth::decode(input).map($either::V6),
                    index => Err(Malformed::Variant(index)),
                }
            }
        }
    )*};
}

of_either_version! {
    IpAddr Ipv4Addr Ipv6Addr
    SocketAddr SocketAddrV4 SocketAddrV6
}
