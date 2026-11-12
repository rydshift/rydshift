//! Covers: fixtures::net_addresses.
//! The addresses of `std::net`: made, asked what they are, written padded, parsed, converted,
//! compared, ordered, hashed into sets and changed through their setters.

use std::collections::{BTreeSet, HashSet};
use std::net::{
    AddrParseError, IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6,
};
use std::str::FromStr;

fn v4() {
    let home = Ipv4Addr::new(127, 0, 0, 1);
    println!("{home} {home:?} {:>20}| {:<18}| {:^19}|", home, home, home);
    println!("{:?}", home.octets());
    println!(
        "{} {} {} {} {} {} {}",
        home.is_loopback(),
        home.is_private(),
        home.is_link_local(),
        home.is_unspecified(),
        home.is_broadcast(),
        home.is_documentation(),
        home.is_multicast()
    );
    for text in [
        "10.1.2.3",
        "172.16.0.1",
        "192.168.1.1",
        "169.254.0.5",
        "0.0.0.0",
        "255.255.255.255",
        "224.0.0.1",
        "203.0.113.7",
        "1.2.3",
        "1.2.3.4.5",
        "01.2.3.4",
        "256.1.1.1",
        "",
        "a.b.c.d",
    ] {
        match text.parse::<Ipv4Addr>() {
            Ok(address) => println!(
                "{text:?} -> {address} private {} multicast {}",
                address.is_private(),
                address.is_multicast()
            ),
            Err(error) => println!("{text:?} -> {error} / {error:?}"),
        }
    }
    let bits = home.to_bits();
    println!("{bits} {} {}", Ipv4Addr::from_bits(bits), u32::from(home));
    println!(
        "{} {}",
        Ipv4Addr::from([10, 0, 0, 9]),
        Ipv4Addr::from(0x0a00_0001_u32)
    );
    println!(
        "{} {} {}",
        Ipv4Addr::LOCALHOST,
        Ipv4Addr::UNSPECIFIED,
        Ipv4Addr::BROADCAST
    );
    println!("{} {}", home.to_ipv6_compatible(), home.to_ipv6_mapped());
    let mut sorted: Vec<Ipv4Addr> = vec![
        Ipv4Addr::new(10, 0, 0, 2),
        Ipv4Addr::new(9, 255, 0, 0),
        home,
    ];
    sorted.sort();
    println!("{sorted:?} {}", home < Ipv4Addr::BROADCAST);
    let set: HashSet<Ipv4Addr> = sorted.iter().copied().collect();
    println!("{}", set.contains(&home));
}

fn v6() {
    let samples = [
        Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 0),
        Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 1),
        Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1),
        Ipv6Addr::new(0x2001, 0xdb8, 0, 1, 0, 0, 0, 1),
        Ipv6Addr::new(0x2001, 0xdb8, 1, 0, 0, 1, 0, 0),
        Ipv6Addr::new(0, 0, 0, 0, 0, 0xffff, 0xc0a8, 0x0101),
        Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0xc0a8, 0x0101),
        Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0, 1),
        Ipv6Addr::new(1, 2, 3, 4, 5, 6, 7, 8),
        Ipv6Addr::new(1, 0, 3, 4, 5, 6, 7, 8),
    ];
    for address in samples {
        println!(
            "{address} {address:?} [{:>45}] {:?} {:?} {} {} {} {:?} {:?} {}",
            address,
            address.segments(),
            address.octets(),
            address.is_loopback(),
            address.is_unspecified(),
            address.is_multicast(),
            address.to_ipv4(),
            address.to_ipv4_mapped(),
            address.to_canonical()
        );
    }
    for text in [
        "::",
        "::1",
        "2001:db8::1",
        "::ffff:192.168.1.1",
        "1:2:3:4:5:6:7:8",
        "1::2::3",
        "12345::",
        "::g",
        "1:2:3:4:5:6:7:8:9",
        "fe80::1%eth0",
        "::1.2.3.4",
        ":::",
    ] {
        match Ipv6Addr::from_str(text) {
            Ok(address) => println!("{text:?} -> {address}"),
            Err(error) => println!("{text:?} -> {error} / {error:?}"),
        }
    }
    let bits = Ipv6Addr::LOCALHOST.to_bits();
    println!(
        "{bits} {} {}",
        Ipv6Addr::from_bits(bits),
        u128::from(Ipv6Addr::UNSPECIFIED)
    );
    println!("{}", Ipv6Addr::from([0x2001u16, 0xdb8, 0, 0, 0, 0, 0, 2]));
    println!(
        "{}",
        Ipv6Addr::from([0u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 1, 2, 3, 4])
    );
    let tree: BTreeSet<Ipv6Addr> = samples.iter().copied().collect();
    println!("{tree:?}");
}

fn either() {
    let addresses = [
        IpAddr::V4(Ipv4Addr::new(192, 168, 0, 1)),
        IpAddr::V6(Ipv6Addr::LOCALHOST),
        IpAddr::from(Ipv4Addr::LOCALHOST),
        IpAddr::from([1u8, 2, 3, 4]),
        IpAddr::from(Ipv6Addr::UNSPECIFIED),
    ];
    for address in addresses {
        println!(
            "{address} {address:?} {:>12}| {} {} {} {} {} {}",
            address,
            address.is_ipv4(),
            address.is_ipv6(),
            address.is_loopback(),
            address.is_unspecified(),
            address.is_multicast(),
            address.to_canonical()
        );
        match address {
            IpAddr::V4(inner) => println!("four {inner}"),
            IpAddr::V6(inner) => println!("six {inner}"),
        }
    }
    for text in ["1.2.3.4", "::1", "nope"] {
        let parsed: Result<IpAddr, AddrParseError> = text.parse();
        println!("{parsed:?}");
    }
    println!("{}", addresses[0] == Ipv4Addr::new(192, 168, 0, 1));
    println!("{}", Ipv6Addr::LOCALHOST == addresses[1]);
    let mut sorted = addresses.to_vec();
    sorted.sort();
    println!("{sorted:?}");
}

fn sockets() {
    let mut four = SocketAddrV4::new(Ipv4Addr::new(10, 0, 0, 1), 8080);
    println!(
        "{four} {four:?} {} {} [{:>20}]",
        four.ip(),
        four.port(),
        four
    );
    four.set_port(443);
    four.set_ip(Ipv4Addr::LOCALHOST);
    println!("{four}");
    let mut six = SocketAddrV6::new(Ipv6Addr::LOCALHOST, 53, 7, 0);
    println!(
        "{six} {six:?} {} {} {} {}",
        six.ip(),
        six.port(),
        six.flowinfo(),
        six.scope_id()
    );
    six.set_scope_id(4);
    six.set_flowinfo(9);
    println!("{six} {six:?}");
    let mut either = SocketAddr::from((Ipv4Addr::new(1, 1, 1, 1), 53));
    println!(
        "{either} {either:?} {} {} {} {}",
        either.ip(),
        either.port(),
        either.is_ipv4(),
        either.is_ipv6()
    );
    either.set_port(54);
    either.set_ip(IpAddr::V6(Ipv6Addr::LOCALHOST));
    println!("{either}");
    let made = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 1);
    println!("{made} {}", SocketAddr::V6(six));
    for text in [
        "127.0.0.1:80",
        "[::1]:443",
        "[::1%3]:443",
        "1.2.3.4",
        "[::1]",
        "1.2.3.4:99999",
        "[fe80::1]:0",
    ] {
        match text.parse::<SocketAddr>() {
            Ok(address) => println!("{text:?} -> {address}"),
            Err(error) => println!("{text:?} -> {error} / {error:?}"),
        }
    }
    println!("{:?}", "1.2.3.4:5".parse::<SocketAddrV4>());
    println!("{:?}", "[::2]:5".parse::<SocketAddrV6>());
    println!("{:?}", "1.2.3.4:5".parse::<SocketAddrV6>());
    let mut sorted = vec![made, either, SocketAddr::from(four)];
    sorted.sort();
    println!("{sorted:?}");
}

pub fn main() {
    v4();
    v6();
    either();
    sockets();
}
