//! Rust's `Vec` capacities, run natively on cases the runtime replays
//! (`mirror/swift/Oracles/Vectors`). Each line is a case: the size and alignment of its elements,
//! the operations it ran, and the capacity after each. What a vector's capacity is follows from
//! the operations alone, by `RawVec`'s growth, which reads the elements' layout.

use std::io::{self, BufWriter, Write};

/// `count` items whose hint's lower bound is what is left of the first `lower`, and which is no
/// `TrustedLen`, as `extend_desugared` and `collect` read it.
fn hinted<T: Made>(count: usize, lower: usize) -> impl Iterator<Item = T> {
    let first = lower.min(count);
    (0..first)
        .chain((first..count).filter(|_| true))
        .map(|_| T::made())
}

/// A value of an element type, of which the cases make placeholders: `Default` stops at arrays
/// of 32, and elements of more than 1024 bytes grow one at a time.
trait Made: Clone {
    fn made() -> Self;
}

macro_rules! made {
    ($($element:ty => $value:expr),+ $(,)?) => {
        $(impl Made for $element {
            fn made() -> Self {
                $value
            }
        })+
    };
}

made! {
    u8 => 0,
    u16 => 0,
    u32 => 0,
    u64 => 0,
    i64 => 0,
    [u8; 2] => [0; 2],
    [u8; 3] => [0; 3],
    [u32; 2] => [0; 2],
    [u64; 200] => [0; 200],
    () => (),
}

/// A step of a case, as the replay reads it.
#[derive(Clone, Copy)]
enum Step {
    WithCapacity(usize),
    Push,
    Pop,
    Insert,
    Reserve(usize),
    ReserveExact(usize),
    ShrinkToFit,
    ShrinkTo(usize),
    Truncate(usize),
    Clear,
    ExtendTrusted(usize),
    ExtendFiltered(usize),
    ExtendHinted(usize, usize),
    SplitOff(usize),
    Append(usize),
    Resize(usize),
    Clone,
    CollectTrusted(usize),
    CollectFiltered(usize),
    CollectHinted(usize, usize),
    CollectBack(usize),
    FromElem(usize),
}

impl Step {
    fn written(self) -> String {
        match self {
            Step::WithCapacity(count) => format!("with:{count}"),
            Step::Push => String::from("push"),
            Step::Pop => String::from("pop"),
            Step::Insert => String::from("insert"),
            Step::Reserve(count) => format!("reserve:{count}"),
            Step::ReserveExact(count) => format!("exact:{count}"),
            Step::ShrinkToFit => String::from("fit"),
            Step::ShrinkTo(count) => format!("shrink:{count}"),
            Step::Truncate(count) => format!("truncate:{count}"),
            Step::Clear => String::from("clear"),
            Step::ExtendTrusted(count) => format!("extend:{count}"),
            Step::ExtendFiltered(count) => format!("filtered:{count}"),
            Step::ExtendHinted(count, lower) => format!("hinted:{count}:{lower}"),
            Step::SplitOff(at) => format!("split:{at}"),
            Step::Append(count) => format!("append:{count}"),
            Step::Resize(count) => format!("resize:{count}"),
            Step::Clone => String::from("clone"),
            Step::CollectTrusted(count) => format!("collect:{count}"),
            Step::CollectFiltered(count) => format!("collectfiltered:{count}"),
            Step::CollectHinted(count, lower) => format!("collecthinted:{count}:{lower}"),
            Step::CollectBack(advanced) => format!("back:{advanced}"),
            Step::FromElem(count) => format!("elem:{count}"),
        }
    }
}

/// Runs `steps` on a vector of `T`, from an empty one, and writes the capacity after each. A
/// split writes what is left and then what was split off.
fn run<T: Made>(steps: &[Step]) -> Vec<String> {
    let mut vector: Vec<T> = Vec::new();
    let mut caps = Vec::new();
    for step in steps {
        match *step {
            Step::WithCapacity(count) => vector = Vec::with_capacity(count),
            Step::Push => vector.push(T::made()),
            Step::Pop => drop(vector.pop()),
            Step::Insert => vector.insert(0, T::made()),
            Step::Reserve(count) => vector.reserve(count),
            Step::ReserveExact(count) => vector.reserve_exact(count),
            Step::ShrinkToFit => vector.shrink_to_fit(),
            Step::ShrinkTo(count) => vector.shrink_to(count),
            Step::Truncate(count) => vector.truncate(count),
            Step::Clear => vector.clear(),
            Step::ExtendTrusted(count) => vector.extend((0..count).map(|_| T::made())),
            Step::ExtendFiltered(count) => {
                vector.extend((0..count).filter(|_| true).map(|_| T::made()));
            }
            Step::ExtendHinted(left, lower) => {
                vector.extend(hinted::<T>(left, lower));
            }
            Step::SplitOff(at) => {
                let other = vector.split_off(at);
                caps.push(format!("{}/{}", vector.capacity(), other.capacity()));
                continue;
            }
            Step::Append(count) => {
                let mut other: Vec<T> = (0..count).map(|_| T::made()).collect();
                vector.append(&mut other);
            }
            Step::Resize(count) => vector.resize(count, T::made()),
            Step::Clone => vector = vector.clone(),
            Step::CollectTrusted(count) => vector = (0..count).map(|_| T::made()).collect(),
            Step::CollectFiltered(count) => {
                vector = (0..count).filter(|_| true).map(|_| T::made()).collect();
            }
            Step::CollectHinted(left, lower) => {
                vector = hinted::<T>(left, lower).collect();
            }
            Step::CollectBack(advanced) => {
                let mut iterator = vector.into_iter();
                for _ in 0..advanced {
                    drop(iterator.next());
                }
                vector = iterator.collect();
            }
            Step::FromElem(count) => vector = vec![T::made(); count],
        }
        caps.push(vector.capacity().to_string());
    }
    caps
}

fn write_case<T: Made>(out: &mut impl Write, steps: &[Step]) -> io::Result<()> {
    let written: Vec<String> = steps.iter().map(|step| step.written()).collect();
    writeln!(
        out,
        "{} {}|{}|{}",
        size_of::<T>(),
        align_of::<T>(),
        written.join(" "),
        run::<T>(steps).join(" ")
    )
}

/// Collects a vector of `Src` given up, after `advanced` of it, mapped to `Dst`, in place where
/// Rust collects it so: the capacities before and after.
fn write_mapped<Src: Made, Dst: Made>(
    out: &mut impl Write,
    capacity: usize,
    pushed: usize,
    advanced: usize,
) -> io::Result<()> {
    let mut source: Vec<Src> = Vec::with_capacity(capacity);
    source.extend((0..pushed).map(|_| Src::made()));
    let before = source.capacity();
    let mut iterator = source.into_iter();
    for _ in 0..advanced {
        drop(iterator.next());
    }
    let mapped: Vec<Dst> = iterator.map(|_| Dst::made()).collect();
    writeln!(
        out,
        "mapped {} {} {} {}|{capacity} {pushed} {advanced}|{before} {}",
        size_of::<Src>(),
        align_of::<Src>(),
        size_of::<Dst>(),
        align_of::<Dst>(),
        mapped.capacity()
    )
}

/// The cases each element type runs: growth from nothing and from a capacity, each way of
/// reserving and shrinking, each way of extending and collecting.
fn cases() -> Vec<Vec<Step>> {
    let mut cases: Vec<Vec<Step>> = vec![
        vec![Step::Push; 20],
        vec![
            Step::WithCapacity(3),
            Step::Push,
            Step::Push,
            Step::Push,
            Step::Push,
            Step::Push,
        ],
        vec![
            Step::Reserve(1),
            Step::Reserve(10),
            Step::Push,
            Step::Reserve(30),
            Step::ReserveExact(100),
        ],
        vec![
            Step::ReserveExact(1),
            Step::Push,
            Step::Push,
            Step::ReserveExact(5),
            Step::Push,
        ],
        vec![
            Step::ExtendTrusted(10),
            Step::ShrinkToFit,
            Step::Push,
            Step::ShrinkTo(15),
            Step::ShrinkTo(4),
            Step::Truncate(2),
            Step::ShrinkTo(0),
            Step::Clear,
            Step::ShrinkToFit,
        ],
        vec![
            Step::ExtendFiltered(1),
            Step::ExtendFiltered(9),
            Step::ExtendFiltered(40),
        ],
        vec![
            Step::ExtendHinted(3, 0),
            Step::ExtendHinted(20, 3),
            Step::ExtendHinted(50, 50),
        ],
        vec![
            Step::Insert,
            Step::Insert,
            Step::Insert,
            Step::Insert,
            Step::Insert,
            Step::Pop,
        ],
        vec![
            Step::ExtendTrusted(9),
            Step::SplitOff(4),
            Step::SplitOff(0),
            Step::Push,
        ],
        vec![
            Step::Push,
            Step::Append(3),
            Step::Append(10),
            Step::Append(0),
        ],
        vec![
            Step::Resize(3),
            Step::Resize(1),
            Step::Resize(9),
            Step::Resize(40),
        ],
        vec![
            Step::ExtendTrusted(5),
            Step::Reserve(20),
            Step::Clone,
            Step::Push,
        ],
        vec![Step::CollectTrusted(0), Step::CollectTrusted(7), Step::Push],
        vec![
            Step::CollectFiltered(0),
            Step::CollectFiltered(1),
            Step::CollectFiltered(6),
            Step::Push,
        ],
        vec![
            Step::CollectHinted(1, 0),
            Step::CollectHinted(7, 2),
            Step::CollectHinted(30, 30),
        ],
        vec![
            Step::WithCapacity(10),
            Step::ExtendTrusted(8),
            Step::CollectBack(0),
        ],
        vec![
            Step::WithCapacity(10),
            Step::ExtendTrusted(8),
            Step::CollectBack(3),
        ],
        vec![
            Step::WithCapacity(20),
            Step::ExtendTrusted(8),
            Step::CollectBack(3),
        ],
        vec![
            Step::WithCapacity(20),
            Step::ExtendTrusted(3),
            Step::CollectBack(3),
        ],
        vec![Step::FromElem(0), Step::FromElem(5), Step::Push],
    ];
    cases.push(
        (0..12)
            .flat_map(|count| [Step::Reserve(count), Step::Push])
            .collect(),
    );
    cases
}

fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    for case in cases() {
        write_case::<u8>(&mut out, &case)?;
        write_case::<u16>(&mut out, &case)?;
        write_case::<[u8; 3]>(&mut out, &case)?;
        write_case::<u64>(&mut out, &case)?;
        write_case::<[u64; 200]>(&mut out, &case)?;
        write_case::<()>(&mut out, &case)?;
    }
    for (capacity, pushed, advanced) in [(10, 8, 0), (10, 8, 6), (7, 7, 2), (0, 0, 0), (3, 1, 0)] {
        write_mapped::<u64, i64>(&mut out, capacity, pushed, advanced)?;
        write_mapped::<u64, u32>(&mut out, capacity, pushed, advanced)?;
        write_mapped::<[u8; 3], u8>(&mut out, capacity, pushed, advanced)?;
        write_mapped::<[u32; 2], u32>(&mut out, capacity, pushed, advanced)?;
        write_mapped::<u32, [u32; 2]>(&mut out, capacity, pushed, advanced)?;
        write_mapped::<u16, ()>(&mut out, capacity, pushed, advanced)?;
        write_mapped::<[u8; 2], [u8; 3]>(&mut out, capacity, pushed, advanced)?;
    }
    out.flush()
}
