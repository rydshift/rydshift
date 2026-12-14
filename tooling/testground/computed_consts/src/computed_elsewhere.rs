//! A constant computed of one item's type parameter, read by another item at a type of its own:
//! a type's size and alignment in a struct's field, read by functions that name the parameter
//! otherwise, hand it on wrapped, or fix it; one that names a trait's constant; and one beside a
//! const parameter.

use std::marker::PhantomData;

struct Bytes<Held>
where
    [(); size_of::<Held>()]:,
{
    bytes: [u8; size_of::<Held>()],
    held: PhantomData<Held>,
}

impl<Held> Bytes<Held>
where
    [(); size_of::<Held>()]:,
{
    fn filled(byte: u8) -> Self {
        Bytes {
            bytes: [byte; size_of::<Held>()],
            held: PhantomData,
        }
    }
}

fn first<Other>(value: &Bytes<Other>) -> Option<u8>
where
    [(); size_of::<Other>()]:,
{
    value.bytes.first().copied()
}

fn length<Beside, Other>(value: &Bytes<Other>, _beside: &Beside) -> usize
where
    [(); size_of::<Other>()]:,
{
    value.bytes.len()
}

fn made<Beside, Other>() -> Bytes<(Other, Beside)>
where
    [(); size_of::<(Other, Beside)>()]:,
{
    Bytes::filled(3)
}

trait Named {
    const LENGTH: usize;
}

impl Named for u16 {
    const LENGTH: usize = 5;
}

impl<Inner: Named> Named for Option<Inner> {
    const LENGTH: usize = Inner::LENGTH * 2;
}

struct Text<Kind: Named>
where
    [(); Kind::LENGTH + 1]:,
{
    letters: [char; Kind::LENGTH + 1],
}

fn lettered<Other: Named>(letter: char) -> Text<Other>
where
    [(); Other::LENGTH + 1]:,
{
    Text {
        letters: [letter; Other::LENGTH + 1],
    }
}

fn spelled<Beside: Copy, Other: Named>(text: &Text<Other>, _beside: Beside) -> String
where
    [(); Other::LENGTH + 1]:,
{
    text.letters.iter().collect()
}

struct Table<Cell, const ROWS: usize>
where
    [(); size_of::<Cell>() * ROWS]:,
{
    cells: [u8; size_of::<Cell>() * ROWS],
    held: PhantomData<Cell>,
}

fn tabled<const COUNT: usize, Other>() -> Table<Other, COUNT>
where
    [(); size_of::<Other>() * COUNT]:,
{
    Table {
        cells: [1; size_of::<Other>() * COUNT],
        held: PhantomData,
    }
}

fn covered<const COUNT: usize, Other>(table: &Table<Other, COUNT>) -> usize
where
    [(); size_of::<Other>() * COUNT]:,
{
    let _ = table.held;
    table.cells.iter().map(|cell| usize::from(*cell)).sum()
}

pub fn main() {
    let word = Bytes::<u32>::filled(9);
    println!("{:?} {}", first(&word), length(&word, &"beside"));
    let empty = Bytes::<()>::filled(9);
    println!("{:?} {}", first(&empty), length(&empty, &1_u8));
    let pair = made::<u8, u32>();
    println!("{} {:?}", length(&pair, &()), first(&pair));
    let _ = (word.held, empty.held, pair.held);
    println!("{}", spelled(&lettered::<u16>('a'), 1_u8));
    println!("{}", spelled(&lettered::<Option<u16>>('b'), 'c'));
    println!("{}", covered(&tabled::<3, u64>()));
}
