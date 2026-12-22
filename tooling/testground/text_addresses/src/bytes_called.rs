//! Covers: fixtures_text_addresses::byte_closures.
//! Closures over references whose addresses the program reads, handed to island functions: the
//! island calls each with a value of its own, and gives back iterators that call them.

/// A raw pointer computation the translators set aside, which keeps the function that holds it on
/// the island: `wrapping_add` steps by bytes a reference in TypeScript has no address for.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

/// How many of `bytes` `wanted` holds of.
pub fn matching(bytes: &[u8], wanted: impl Fn(&u8) -> bool) -> usize {
    set_aside!();
    bytes.iter().filter(|byte| wanted(byte)).count()
}

/// What `bytes` add up to.
pub fn summed<Bytes: IntoIterator<Item = u8>>(bytes: Bytes) -> u32 {
    set_aside!();
    bytes.into_iter().map(u32::from).sum()
}

/// `bytes` but those `dropped` holds of, which the iterator calls as it is stepped.
pub fn without<Bytes, Dropped>(bytes: Bytes, dropped: Dropped) -> impl Iterator<Item = u8>
where
    Bytes: Iterator<Item = u8>,
    Dropped: Fn(&u8) -> bool,
{
    set_aside!();
    bytes.filter(move |byte| !dropped(byte))
}

/// What the island hands its own iterators to.
pub trait Sink {
    fn collect<Bytes: IntoIterator<Item = u8>>(&mut self, bytes: Bytes) -> usize;
}

/// `bytes` handed to `sink` as an iterator of the island's.
pub fn fed(sink: &mut impl Sink, bytes: &[u8]) -> usize {
    set_aside!();
    sink.collect(bytes.iter().map(|byte| byte / 2))
}

/// The even bytes it is handed, by closures over references to them.
struct Even(Vec<u8>);

impl Sink for Even {
    fn collect<Bytes: IntoIterator<Item = u8>>(&mut self, bytes: Bytes) -> usize {
        let (even, odd): (Vec<u8>, Vec<u8>) = bytes.into_iter().partition(|byte| byte % 2 == 0);
        self.0.extend(even);
        odd.len()
    }
}

/// What the bytes `bytes` lends add up to, where `wanted` holds of them.
fn total<'bytes>(bytes: impl Iterator<Item = &'bytes u8>, wanted: impl Fn(&u8) -> bool) -> u32 {
    bytes
        .filter(|byte| wanted(byte))
        .map(|byte| u32::from(*byte))
        .sum()
}

/// How far apart two of the program's bytes are.
fn apart(left: &u8, right: &u8) -> usize {
    std::ptr::from_ref(right).addr() - std::ptr::from_ref(left).addr()
}

pub fn main() {
    let bytes = vec![3u8, 14, 15, 92, 65];
    println!("apart {}", apart(&bytes[0], &bytes[3]));
    if let [first, .., last] = bytes.as_slice() {
        println!("ends {}", apart(first, last));
    }
    println!("matching {}", matching(&bytes, |byte| *byte > 14));
    println!("summed {}", summed(bytes.iter().copied()));
    let mut even = Even(Vec::new());
    println!("fed {} {:?}", fed(&mut even, &bytes), even.0);
    println!("total {}", total(bytes.iter(), |byte| *byte > 14));
    let odd = |byte: &u8| byte % 2 == 1;
    let kept: Vec<u8> = without(bytes.iter().copied(), odd).collect();
    println!(
        "without {kept:?} {}",
        bytes.iter().filter(|byte| odd(byte)).count()
    );
}
