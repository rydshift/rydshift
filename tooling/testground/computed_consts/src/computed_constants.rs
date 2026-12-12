//! Constants generic code computes of its const parameters and its types: a `const fn` of the
//! crate's, one that branches, binds and matches, an integer's methods, a type's size, arithmetic
//! over them, one handed on to generic code of its own, and one a destructor reads.

const fn dbl(value: usize) -> usize {
    value * 2
}

struct Counted<const N: usize>;

impl<const N: usize> Counted<N> {
    fn count(&self) -> usize {
        N
    }
}

fn doubled<const N: usize>() -> usize
where
    [(); dbl(N)]:,
{
    Counted::<{ dbl(N) }>.count()
}

const fn choose(value: usize) -> usize {
    if value > 2 { value } else { 2 }
}

fn chosen<const N: usize>() -> usize
where
    [(); choose(N)]:,
{
    Counted::<{ choose(N) }>.count()
}

const fn block(value: usize) -> usize {
    let twice = value * 2;
    twice + 1
}

fn blocked<const N: usize>() -> usize
where
    [(); block(N)]:,
{
    Counted::<{ block(N) }>.count()
}

fn powered<const N: usize>() -> usize
where
    [(); N.pow(2)]:,
    [(); N.saturating_sub(1)]:,
{
    Counted::<{ N.pow(2) }>.count() + Counted::<{ N.saturating_sub(1) }>.count()
}

const fn pick(value: usize) -> usize {
    match value {
        0 => 10,
        1 | 2 => 20,
        _ => value,
    }
}

fn matched<const N: usize>() -> usize
where
    [(); pick(N)]:,
{
    Counted::<{ pick(N) }>.count()
}

fn nested<const N: usize>() -> usize
where
    [(); dbl(N) + 1]:,
{
    Counted::<{ dbl(N) + 1 }>.count()
}

fn sized<T>() -> usize
where
    [(); std::mem::size_of::<T>()]:,
{
    Counted::<{ std::mem::size_of::<T>() }>.count()
}

fn buffer<const N: usize>() -> [u8; dbl(N)] {
    [7; dbl(N)]
}

fn outer<const M: usize>() -> usize
where
    [(); dbl(M)]:,
    [(); M + 1]:,
{
    doubled::<M>() + Counted::<{ M + 1 }>.count()
}

struct Dropped<const N: usize>;

impl<const N: usize> Drop for Dropped<N> {
    fn drop(&mut self) {
        println!("dropped at {N}");
    }
}

struct Holding<const M: usize>
where
    [(); M + 1]:,
{
    _held: Dropped<{ M + 1 }>,
}

fn dropping<const K: usize>()
where
    [(); dbl(K)]:,
    [(); K + 1]:,
{
    drop((Dropped::<{ dbl(K) }>, 1));
    drop(Holding::<K> { _held: Dropped });
}

/// The same source as `repeated_again`'s constant, of a parameter of its own.
fn repeated<const N: usize>() -> usize
where
    [(); N + 3]:,
{
    Counted::<{ N + 3 }>.count()
}

fn repeated_again<const M: u8, const N: usize>() -> usize
where
    [(); N + 3]:,
{
    Counted::<{ N + 3 }>.count() + usize::from(M)
}

/// A length another function computes, at this one's constant and at one it computes.
fn lengths<const K: usize>() -> usize
where
    [(); dbl(K)]:,
    [(); dbl(K + 1)]:,
{
    buffer::<K>().len() + buffer::<{ K + 1 }>().len()
}

/// Values of one type at two constants, each of whose fields computes one of them.
fn both<const K: usize, const L: usize>()
where
    [(); K + 1]:,
    [(); L + 1]:,
{
    drop((
        Holding::<K> { _held: Dropped },
        Holding::<L> { _held: Dropped },
    ));
}

pub fn main() {
    println!("{}", doubled::<3>());
    println!("{} {}", chosen::<1>(), chosen::<5>());
    println!("{}", blocked::<4>());
    println!("{}", powered::<3>());
    println!("{} {} {}", matched::<0>(), matched::<2>(), matched::<9>());
    println!("{} {}", sized::<u32>(), sized::<(u8, u64)>());
    println!("{:?}", buffer::<2>());
    println!("{}", nested::<4>());
    println!("{}", outer::<5>());
    dropping::<6>();
    println!("{} {}", repeated::<1>(), repeated_again::<2, 5>());
    println!("{}", lengths::<3>());
    both::<10, 20>();
}
