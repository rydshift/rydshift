//! A vector's capacity, as `RawVec` grows it by the layout of its elements: from nothing, a
//! first allocation of 8, 4 or 1 element by their size, then doubling; reserved, exactly or not,
//! shrunk, boxed, split off, appended, resized and cloned; collected from an exact iterator, an inexact
//! one, a vector's own `into_iter` and an adapter of it in place; and each of those again in code
//! generic over the elements, which is handed their layout.

/// The capacity after each push of `count` values into a vector made empty.
fn pushed<T: Clone>(value: T, count: usize) -> Vec<usize> {
    let mut vector = Vec::new();
    let mut caps = Vec::new();
    for _ in 0..count {
        vector.push(value.clone());
        caps.push(vector.capacity());
    }
    caps
}

/// Reserving, exactly or not, then shrinking and clearing.
fn reserved<T: Clone>(value: T) -> Vec<usize> {
    let mut vector: Vec<T> = Vec::with_capacity(3);
    let mut caps = vec![vector.capacity()];
    vector.reserve(1);
    caps.push(vector.capacity());
    vector.push(value.clone());
    vector.reserve(10);
    caps.push(vector.capacity());
    vector.reserve_exact(40);
    caps.push(vector.capacity());
    vector.shrink_to(20);
    caps.push(vector.capacity());
    vector.shrink_to_fit();
    caps.push(vector.capacity());
    vector.insert(0, value);
    caps.push(vector.capacity());
    vector.clear();
    caps.push(vector.capacity());
    caps
}

/// Extending by an exact iterator and an inexact one, splitting off, appending, resizing,
/// cloning.
fn changed<T: Clone>(value: T) -> Vec<usize> {
    let mut vector: Vec<T> = Vec::new();
    let mut caps = Vec::new();
    vector.extend((0..5).map(|_| value.clone()));
    caps.push(vector.capacity());
    vector.extend((0..9).filter(|_| true).map(|_| value.clone()));
    caps.push(vector.capacity());
    let other = vector.split_off(10);
    caps.push(vector.capacity());
    caps.push(other.capacity());
    let mut appended = vec![value.clone(); 3];
    caps.push(appended.capacity());
    vector.append(&mut appended);
    caps.push(vector.capacity());
    vector.resize(40, value.clone());
    caps.push(vector.capacity());
    vector.truncate(2);
    caps.push(vector.clone().capacity());
    vector.extend_from_slice(&[value.clone(), value]);
    caps.push(vector.capacity());
    caps
}

/// Collecting from an exact iterator and an inexact one, and a vector given up whole, after a
/// little of it, and after most of it.
fn collected<T: Clone>(value: T) -> Vec<usize> {
    let exact: Vec<T> = (0..7).map(|_| value.clone()).collect();
    let inexact: Vec<T> = (0..6).filter(|_| true).map(|_| value.clone()).collect();
    let mut caps = vec![exact.capacity(), inexact.capacity()];
    for advanced in [0, 2, 5] {
        let mut source: Vec<T> = Vec::with_capacity(12);
        source.extend((0..8).map(|_| value.clone()));
        let mut given = source.into_iter();
        for _ in 0..advanced {
            given.next();
        }
        let kept: Vec<T> = given.collect();
        caps.push(kept.capacity());
    }
    caps
}

/// A vector of `u64` mapped in place to one of half as large, and filtered in place.
fn in_place() -> Vec<usize> {
    let wide: Vec<u64> = Vec::with_capacity(10);
    let halves: Vec<u32> = wide.into_iter().map(|_| 0u32).collect();
    let mut caps = vec![halves.capacity()];
    let mut values: Vec<u64> = Vec::with_capacity(10);
    values.extend(0..6);
    let kept: Vec<u64> = values.into_iter().filter(|value| value % 2 == 0).collect();
    caps.push(kept.capacity());
    let paired: Vec<(u32, u32)> = (0..3u64)
        .collect::<Vec<u64>>()
        .into_iter()
        .map(|_| (0u32, 0u32))
        .collect();
    caps.push(paired.capacity());
    caps
}

/// What `Vec::new`, `vec!` and `Default` make.
fn made<T: Clone + Default>(value: T) -> Vec<usize> {
    let empty: Vec<T> = Vec::new();
    let listed = vec![value.clone(), value.clone(), value];
    let defaulted: Vec<T> = Vec::default();
    vec![empty.capacity(), listed.capacity(), defaulted.capacity()]
}

#[expect(
    clippy::vec_init_then_push,
    reason = "the capacity of a vector pushed to after it is made empty is what is printed"
)]
pub fn main() {
    println!("u8 {:?}", pushed(1u8, 18));
    println!("u16 {:?}", pushed(1u16, 10));
    println!("u64 {:?}", pushed(1u64, 10));
    println!("large {:?}", pushed([0u8; 2000], 5));
    println!("unit {:?}", pushed((), 3));
    println!("{:?} {:?}", reserved(1u8), reserved([0u16; 600]));
    println!("{:?} {:?}", changed(1u32), changed((1u8, 2u8, 3u8)));
    println!("{:?} {:?}", collected(7u8), collected(String::from("held")));
    println!("{:?}", in_place());
    println!("{:?} {:?}", made(0u8), made(0u64));
    let mut direct: Vec<u8> = Vec::new();
    direct.push(1);
    println!("{} {}", direct.capacity(), Vec::<()>::new().capacity());
    let mut roomy: Vec<u16> = Vec::with_capacity(10);
    roomy.push(1);
    println!("{}", roomy.into_boxed_slice().into_vec().capacity());
}

#[expect(
    clippy::reserve_after_initialization,
    reason = "a reserve of an empty vector past what can be laid out is what panics"
)]
pub fn panic_case_capacity_overflow() {
    let mut huge: Vec<u64> = Vec::new();
    huge.reserve(usize::MAX / 4);
}
