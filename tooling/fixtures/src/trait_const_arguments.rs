//! Traits named at constants: one generic over a constant implemented at two, each its own trait,
//! through generic code bound by both and through code generic over the constant; a projection
//! whose trait takes a constant, of a supertrait too; and an associated type generic over a
//! constant of its own, taken by default and written, read through generic code at constants it
//! names and at one it is handed.
use std::fmt::Debug;

trait Packs<const N: usize> {
    type Packed: Debug;

    fn pack(&self) -> Self::Packed;

    fn width(&self) -> usize {
        N
    }
}

struct Byte(u8);

impl Packs<4> for Byte {
    type Packed = [u8; 4];

    fn pack(&self) -> [u8; 4] {
        [self.0; 4]
    }
}

impl Packs<2> for Byte {
    type Packed = (u8, u8);

    fn pack(&self) -> (u8, u8) {
        (self.0, self.0.wrapping_add(1))
    }

    fn width(&self) -> usize {
        20
    }
}

/// Both impls through one function: `Packs<4>` and `Packs<2>` are two traits, and their
/// associated types two types.
fn both<T: Packs<4> + Packs<2>>(value: &T) -> String {
    let four: <T as Packs<4>>::Packed = <T as Packs<4>>::pack(value);
    let two: <T as Packs<2>>::Packed = <T as Packs<2>>::pack(value);
    format!(
        "{four:?} {two:?} {} {}",
        <T as Packs<4>>::width(value),
        <T as Packs<2>>::width(value)
    )
}

fn packed<const N: usize, T: Packs<N>>(value: &T) -> T::Packed {
    value.pack()
}

trait Unpacks<const N: usize>: Packs<N> {
    fn unpack(packed: &Self::Packed) -> u32;
}

impl Unpacks<4> for Byte {
    fn unpack(packed: &[u8; 4]) -> u32 {
        u32::from_le_bytes(*packed)
    }
}

impl Unpacks<2> for Byte {
    fn unpack(packed: &(u8, u8)) -> u32 {
        u32::from(packed.0) * 256 + u32::from(packed.1)
    }
}

fn round_trip<const N: usize, T: Unpacks<N>>(value: &T) -> u32 {
    T::unpack(&value.pack())
}

trait Store {
    type Buffer<const N: usize>: Debug = [u8; N];

    fn buffer<const N: usize>(&self) -> Self::Buffer<N>;
}

struct Bytes(u8);

struct Words(u16);

impl Store for Bytes {
    fn buffer<const N: usize>(&self) -> [u8; N] {
        std::array::from_fn(|index| self.0.wrapping_add(u8::try_from(index).unwrap_or(u8::MAX)))
    }
}

impl Store for Words {
    type Buffer<const N: usize> = Vec<u16>;

    fn buffer<const N: usize>(&self) -> Vec<u16> {
        vec![self.0; N]
    }
}

/// A type that writes the constant it is at, and says it as it drops.
struct Numbered<const N: usize>(u32);

impl<const N: usize> Debug for Numbered<N> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} of {N}", self.0)
    }
}

impl<const N: usize> Drop for Numbered<N> {
    fn drop(&mut self) {
        println!("dropped {} of {N}", self.0);
    }
}

struct Numbers(u32);

impl Store for Numbers {
    type Buffer<const N: usize> = Numbered<N>;

    fn buffer<const N: usize>(&self) -> Numbered<N> {
        Numbered(self.0)
    }
}

fn buffers<S: Store>(store: &S) -> String {
    let short = store.buffer::<2>();
    let long = store.buffer::<3>();
    format!("{short:?} {long:?}")
}

fn buffer_at<const N: usize, S: Store>(store: &S) -> String {
    format!("{:?}", store.buffer::<N>())
}

pub fn main() {
    let byte = Byte(7);
    println!("{}", both(&byte));
    let four: [u8; 4] = packed::<4, Byte>(&byte);
    let two: (u8, u8) = packed::<2, Byte>(&byte);
    println!("{four:?} {two:?}");
    println!(
        "{} {}",
        round_trip::<4, Byte>(&Byte(1)),
        round_trip::<2, Byte>(&Byte(1))
    );
    println!("{} {}", buffers(&Bytes(250)), buffers(&Words(9)));
    println!(
        "{} {}",
        buffers(&Numbers(6)),
        buffer_at::<5, _>(&Numbers(8))
    );
    println!(
        "{} {}",
        buffer_at::<1, Bytes>(&Bytes(3)),
        buffer_at::<4, Words>(&Words(5))
    );
}
