//! Constants generic code computes of its const parameters and its types: a `const fn` of the
//! crate's, one that branches, binds and matches, an integer's methods, a type's size, arithmetic
//! over them, and one handed on to generic code of its own.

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
}
