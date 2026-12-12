//! A duration and the addresses of `net`, which cross to an island and back as the integers they
//! are made of: each by itself and borrowed, in options, sequences, results and the fields of a
//! struct, lent back beside a borrow, and as the keys of ordered and hashed collections.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6};
use std::time::Duration;

/// A value read back through a raw pointer, which is what sets a function aside.
macro_rules! through_memory {
    ($value:expr) => {{
        let held = $value;
        let pointer = &raw const held;
        // SAFETY: the pointer is to a local that is alive.
        unsafe { pointer.read() }
    }};
}

pub struct Visit {
    pub from: SocketAddr,
    pub lasted: Duration,
    pub name: String,
}

fn doubled(pause: Duration) -> Option<Duration> {
    through_memory!(pause).checked_mul(2)
}

fn longest(pauses: &[Duration]) -> Duration {
    through_memory!(pauses)
        .iter()
        .copied()
        .max()
        .unwrap_or(Duration::ZERO)
}

fn between(earlier: &Duration, later: &Duration) -> Result<Duration, Duration> {
    let earlier = *through_memory!(earlier);
    later.checked_sub(earlier).ok_or(earlier - *later)
}

fn next_short(address: Ipv4Addr) -> Ipv4Addr {
    Ipv4Addr::from(u32::from(through_memory!(address)).wrapping_add(1))
}

fn next_long(address: Ipv6Addr) -> Ipv6Addr {
    Ipv6Addr::from(u128::from(through_memory!(address)).wrapping_add(1))
}

fn mapped(address: IpAddr) -> IpAddr {
    match through_memory!(address) {
        IpAddr::V4(short) => IpAddr::V6(short.to_ipv6_mapped()),
        IpAddr::V6(long) => long.to_canonical(),
    }
}

fn next_port(address: SocketAddrV4) -> SocketAddrV4 {
    let address = through_memory!(address);
    SocketAddrV4::new(*address.ip(), address.port().wrapping_add(1))
}

fn rescoped(address: &SocketAddrV6) -> SocketAddrV6 {
    let address = through_memory!(address);
    SocketAddrV6::new(
        *address.ip(),
        address.port(),
        address.scope_id(),
        address.flowinfo(),
    )
}

fn at_each_port(address: IpAddr, ports: &[u16]) -> Vec<SocketAddr> {
    through_memory!(ports)
        .iter()
        .map(|port| SocketAddr::new(address, *port))
        .collect()
}

fn prolonged(visit: Visit) -> Visit {
    let lasted = through_memory!(visit.lasted);
    Visit {
        lasted: lasted + Duration::from_nanos(1),
        ..visit
    }
}

fn named(visit: &Visit) -> (&str, Duration, IpAddr) {
    let lasted = through_memory!(visit.lasted);
    (&visit.name, lasted, visit.from.ip())
}

fn by_address(visits: Vec<(IpAddr, Duration)>) -> BTreeMap<IpAddr, Duration> {
    let mut total = BTreeMap::new();
    let visits: &[(IpAddr, Duration)] = through_memory!(visits.as_slice());
    for (address, lasted) in visits {
        *total.entry(*address).or_insert(Duration::ZERO) += *lasted;
    }
    total
}

fn distinct(pauses: BTreeSet<Duration>) -> usize {
    through_memory!(pauses.len())
}

fn ports(listening: HashMap<SocketAddr, u8>) -> HashMap<SocketAddr, u16> {
    let wider = through_memory!(256_u16);
    listening
        .into_iter()
        .map(|(address, weight)| (address, u16::from(weight) + wider))
        .collect()
}

pub fn main() {
    let pause = Duration::new(3, 250_000_001);
    println!(
        "{:?} {:?} {:?}",
        doubled(pause),
        doubled(Duration::MAX),
        longest(&[pause, Duration::from_micros(7), Duration::ZERO])
    );
    println!(
        "{:?} {:?}",
        between(&Duration::from_millis(5), &pause),
        between(&pause, &Duration::from_millis(5))
    );
    let short = Ipv4Addr::new(10, 0, 0, 1);
    let long = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1);
    println!(
        "{} {} {} {}",
        next_short(short),
        next_short(Ipv4Addr::BROADCAST),
        next_long(long),
        next_long(Ipv6Addr::from(u128::MAX))
    );
    println!(
        "{} {} {}",
        mapped(IpAddr::V4(short)),
        mapped(mapped(IpAddr::V4(short))),
        mapped(IpAddr::V6(long))
    );
    println!(
        "{} {}",
        next_port(SocketAddrV4::new(short, u16::MAX)),
        rescoped(&SocketAddrV6::new(long, 443, 7, u32::MAX))
    );
    println!("{:?}", at_each_port(IpAddr::V6(long), &[0, 80, u16::MAX]));
    let visit = prolonged(Visit {
        from: SocketAddr::new(IpAddr::V4(short), 8080),
        lasted: Duration::new(3, 999_999_999),
        name: String::from("evening"),
    });
    println!("{} {:?} {}", visit.from, visit.lasted, visit.name);
    println!("{:?}", named(&visit));
    println!(
        "{:?}",
        by_address(vec![
            (IpAddr::V6(long), pause),
            (IpAddr::V4(short), pause),
            (IpAddr::V6(long), Duration::from_secs(1)),
        ])
    );
    println!(
        "{}",
        distinct(BTreeSet::from([pause, Duration::ZERO, pause]))
    );
    let mut listening: Vec<(SocketAddr, u16)> = ports(HashMap::from([
        (SocketAddr::new(IpAddr::V4(short), 22), 1),
        (SocketAddr::new(IpAddr::V6(long), 22), 2),
    ]))
    .into_iter()
    .collect();
    listening.sort();
    println!("{listening:?}");
}
