//! `IpAddr` matched by its variants, its payload bound, and asked its version.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

fn version(address: IpAddr) -> u8 {
    match address {
        IpAddr::V4(_) => 4,
        IpAddr::V6(_) => 6,
    }
}

fn four_of(address: IpAddr) -> Option<Ipv4Addr> {
    if let IpAddr::V4(four) = address {
        Some(four)
    } else {
        None
    }
}

pub fn main() {
    let four = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let six = IpAddr::V6(Ipv6Addr::LOCALHOST);
    println!("{} {}", version(four), version(six));
    println!("{} {}", four.is_ipv4(), four.is_ipv6());
    println!("{} {}", six.is_ipv4(), six.is_ipv6());
    println!("{} {}", four_of(four).is_some(), four_of(six).is_some());
    println!("{}", matches!(six, IpAddr::V6(_)));
}
