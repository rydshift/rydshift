//! Rust's `VecDeque` layouts, run natively on cases the runtimes replay
//! (`tooling/oracles/std_oracle/deques.ts`, `mirror/swift/Oracles/Deques`). Each line is a case:
//! the size and alignment of its elements, the operations it ran, and after each the deque's
//! capacity and the lengths of the two slices `as_slices` gives. Where the ring wraps follows from
//! the operations alone, by `VecDeque`'s own moves and `RawVec`'s growth, which reads the elements'
//! layout.

use std::collections::VecDeque;
use std::io::{self, BufWriter, Write};

/// A value of an element type, of which the cases make placeholders.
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
    u32 => 0,
    [u8; 3] => [0; 3],
    [u64; 200] => [0; 200],
    () => (),
}

/// A step of a case, as the replays read it.
#[derive(Clone, Copy)]
enum Step {
    WithCapacity(usize),
    PushBack,
    PushFront,
    PopBack,
    PopFront,
    Insert(usize),
    Remove(usize),
    SwapRemoveBack(usize),
    SwapRemoveFront(usize),
    Reserve(usize),
    ReserveExact(usize),
    ShrinkToFit,
    ShrinkTo(usize),
    Truncate(usize),
    Clear,
    ExtendTrusted(usize),
    ExtendFiltered(usize),
    MakeContiguous,
    RotateLeft(usize),
    RotateRight(usize),
    SplitOff(usize),
    Append(usize),
    Resize(usize),
    RetainEven,
    Clone,
    Drain(usize, usize),
    FromVec(usize, usize),
    Collect(usize),
    CollectBack(usize),
}

impl Step {
    fn written(self) -> String {
        match self {
            Step::WithCapacity(count) => format!("with:{count}"),
            Step::PushBack => String::from("pushb"),
            Step::PushFront => String::from("pushf"),
            Step::PopBack => String::from("popb"),
            Step::PopFront => String::from("popf"),
            Step::Insert(index) => format!("insert:{index}"),
            Step::Remove(index) => format!("remove:{index}"),
            Step::SwapRemoveBack(index) => format!("swapb:{index}"),
            Step::SwapRemoveFront(index) => format!("swapf:{index}"),
            Step::Reserve(count) => format!("reserve:{count}"),
            Step::ReserveExact(count) => format!("exact:{count}"),
            Step::ShrinkToFit => String::from("fit"),
            Step::ShrinkTo(count) => format!("shrink:{count}"),
            Step::Truncate(count) => format!("truncate:{count}"),
            Step::Clear => String::from("clear"),
            Step::ExtendTrusted(count) => format!("extend:{count}"),
            Step::ExtendFiltered(count) => format!("filtered:{count}"),
            Step::MakeContiguous => String::from("contig"),
            Step::RotateLeft(count) => format!("rotl:{count}"),
            Step::RotateRight(count) => format!("rotr:{count}"),
            Step::SplitOff(at) => format!("split:{at}"),
            Step::Append(count) => format!("append:{count}"),
            Step::Resize(count) => format!("resize:{count}"),
            Step::RetainEven => String::from("retain"),
            Step::Clone => String::from("clone"),
            Step::Drain(start, end) => format!("drain:{start}:{end}"),
            Step::FromVec(capacity, length) => format!("fromvec:{capacity}:{length}"),
            Step::Collect(count) => format!("collect:{count}"),
            Step::CollectBack(advanced) => format!("back:{advanced}"),
        }
    }

    /// The length a deque of `length` elements has after the step, where the step is one a deque
    /// of that length takes without panicking.
    fn length_after(self, length: usize) -> Option<usize> {
        Some(match self {
            Step::WithCapacity(_) | Step::Clear => 0,
            Step::PushBack | Step::PushFront => length.checked_add(1)?,
            Step::PopBack | Step::PopFront => length.saturating_sub(1),
            Step::Insert(index) => {
                if index > length {
                    return None;
                }
                length.checked_add(1)?
            }
            Step::Remove(index) | Step::SwapRemoveBack(index) | Step::SwapRemoveFront(index) => {
                if index < length {
                    length.checked_sub(1)?
                } else {
                    length
                }
            }
            Step::Reserve(_)
            | Step::ReserveExact(_)
            | Step::ShrinkToFit
            | Step::ShrinkTo(_)
            | Step::MakeContiguous
            | Step::Clone => length,
            Step::Truncate(count) => length.min(count),
            Step::ExtendTrusted(count) | Step::ExtendFiltered(count) | Step::Append(count) => {
                length.checked_add(count)?
            }
            Step::RotateLeft(count) | Step::RotateRight(count) => {
                if count > length {
                    return None;
                }
                length
            }
            Step::SplitOff(at) => {
                if at > length {
                    return None;
                }
                at
            }
            Step::Resize(count) | Step::Collect(count) => count,
            Step::RetainEven => length.div_ceil(2),
            Step::Drain(start, end) => {
                if start > end || end > length {
                    return None;
                }
                length.checked_sub(end.checked_sub(start)?)?
            }
            Step::FromVec(capacity, count) => {
                if count > capacity {
                    return None;
                }
                count
            }
            Step::CollectBack(advanced) => length.saturating_sub(advanced),
        })
    }
}

/// The deque's capacity and the lengths of its two slices.
fn layout<T>(deque: &VecDeque<T>) -> String {
    let (front, back) = deque.as_slices();
    format!("{}/{}/{}", deque.capacity(), front.len(), back.len())
}

/// Runs `steps` on a deque of `T`, from an empty one, and writes its layout after each. A split
/// writes what is left and then what was split off.
fn run<T: Made>(steps: &[Step]) -> Vec<String> {
    let mut deque: VecDeque<T> = VecDeque::new();
    let mut layouts = Vec::new();
    for step in steps {
        match *step {
            Step::WithCapacity(count) => deque = VecDeque::with_capacity(count),
            Step::PushBack => deque.push_back(T::made()),
            Step::PushFront => deque.push_front(T::made()),
            Step::PopBack => drop(deque.pop_back()),
            Step::PopFront => drop(deque.pop_front()),
            Step::Insert(index) => deque.insert(index, T::made()),
            Step::Remove(index) => drop(deque.remove(index)),
            Step::SwapRemoveBack(index) => drop(deque.swap_remove_back(index)),
            Step::SwapRemoveFront(index) => drop(deque.swap_remove_front(index)),
            Step::Reserve(count) => deque.reserve(count),
            Step::ReserveExact(count) => deque.reserve_exact(count),
            Step::ShrinkToFit => deque.shrink_to_fit(),
            Step::ShrinkTo(count) => deque.shrink_to(count),
            Step::Truncate(count) => deque.truncate(count),
            Step::Clear => deque.clear(),
            Step::ExtendTrusted(count) => deque.extend((0..count).map(|_| T::made())),
            Step::ExtendFiltered(count) => {
                deque.extend((0..count).filter(|_| true).map(|_| T::made()));
            }
            Step::MakeContiguous => drop(deque.make_contiguous()),
            Step::RotateLeft(count) => deque.rotate_left(count),
            Step::RotateRight(count) => deque.rotate_right(count),
            Step::SplitOff(at) => {
                let other = deque.split_off(at);
                layouts.push(format!("{};{}", layout(&deque), layout(&other)));
                continue;
            }
            Step::Append(count) => {
                let mut other: VecDeque<T> = (0..count).map(|_| T::made()).collect();
                deque.append(&mut other);
            }
            Step::Resize(count) => deque.resize(count, T::made()),
            Step::RetainEven => {
                let mut position = 0_usize;
                deque.retain(|_| {
                    let kept = position.is_multiple_of(2);
                    position = position.wrapping_add(1);
                    kept
                });
            }
            Step::Clone => deque = deque.clone(),
            Step::Drain(start, end) => drop(deque.drain(start..end)),
            Step::FromVec(capacity, count) => {
                let mut vector: Vec<T> = Vec::with_capacity(capacity);
                vector.extend((0..count).map(|_| T::made()));
                deque = VecDeque::from(vector);
            }
            Step::Collect(count) => deque = (0..count).map(|_| T::made()).collect(),
            Step::CollectBack(advanced) => {
                let mut iterator = deque.into_iter();
                for _ in 0..advanced {
                    drop(iterator.next());
                }
                deque = iterator.collect();
            }
        }
        layouts.push(layout(&deque));
    }
    layouts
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

/// The cases that wrap the ring on purpose: pushes at the front, growth of a wrapped ring each way
/// its head and tail can sit, and every operation on a wrapped ring.
fn cases() -> Vec<Vec<Step>> {
    let wrapped = || {
        vec![
            Step::WithCapacity(8),
            Step::PushBack,
            Step::PushBack,
            Step::PushBack,
            Step::PushFront,
            Step::PushFront,
        ]
    };
    let on_wrapped = |steps: &[Step]| {
        let mut case = wrapped();
        case.extend_from_slice(steps);
        case
    };
    vec![
        vec![Step::PushBack; 20],
        vec![Step::PushFront; 20],
        [Step::PushBack, Step::PushFront].repeat(12),
        on_wrapped(&[
            Step::PushBack,
            Step::PushBack,
            Step::PushBack,
            Step::PushBack,
        ]),
        on_wrapped(&[
            Step::PushFront,
            Step::PushFront,
            Step::PushFront,
            Step::PushFront,
        ]),
        on_wrapped(&[
            Step::Insert(1),
            Step::Insert(4),
            Step::Remove(0),
            Step::Remove(3),
        ]),
        on_wrapped(&[
            Step::SwapRemoveBack(0),
            Step::SwapRemoveFront(2),
            Step::PopFront,
            Step::PopBack,
        ]),
        on_wrapped(&[Step::Reserve(1), Step::Reserve(10), Step::ReserveExact(40)]),
        on_wrapped(&[Step::ShrinkToFit, Step::PushFront, Step::ShrinkTo(3)]),
        on_wrapped(&[Step::Truncate(4), Step::Truncate(1), Step::Clear]),
        on_wrapped(&[
            Step::ExtendTrusted(2),
            Step::ExtendTrusted(9),
            Step::ExtendFiltered(5),
        ]),
        on_wrapped(&[Step::MakeContiguous, Step::PushFront, Step::MakeContiguous]),
        on_wrapped(&[
            Step::RotateLeft(2),
            Step::RotateRight(4),
            Step::RotateLeft(5),
        ]),
        on_wrapped(&[Step::SplitOff(2), Step::SplitOff(0)]),
        on_wrapped(&[Step::Append(2), Step::Append(10)]),
        on_wrapped(&[Step::Resize(7), Step::Resize(2), Step::Resize(30)]),
        on_wrapped(&[Step::RetainEven, Step::Clone, Step::PushFront]),
        on_wrapped(&[Step::Drain(1, 3), Step::Drain(0, 3)]),
        on_wrapped(&[Step::CollectBack(0)]),
        on_wrapped(&[Step::CollectBack(2)]),
        vec![
            Step::FromVec(10, 7),
            Step::PushFront,
            Step::PushBack,
            Step::PushBack,
            Step::PushBack,
        ],
        vec![Step::FromVec(0, 0), Step::PushFront],
        vec![Step::Collect(0), Step::Collect(5), Step::PushFront],
        vec![
            Step::ExtendFiltered(1),
            Step::ExtendFiltered(9),
            Step::ExtendFiltered(40),
        ],
    ]
}

/// A small generator of the operations a random case runs, the same for every run.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A number below `bound`, which is above zero.
    fn below(&mut self, bound: usize) -> usize {
        let bound = u64::try_from(bound).unwrap_or(u64::MAX).max(1);
        self.next()
            .checked_rem(bound)
            .and_then(|below| usize::try_from(below).ok())
            .unwrap_or(0)
    }
}

/// A random step a deque of `length` elements takes, kept short of large deques.
fn random_step(random: &mut Random, length: usize) -> Step {
    let index = |random: &mut Random| random.below(length.saturating_add(1));
    let count = |random: &mut Random| random.below(12);
    let long = length > 150;
    match random.below(29) {
        0..=2 if !long => Step::PushBack,
        3..=5 if !long => Step::PushFront,
        6 => Step::PopBack,
        7 => Step::PopFront,
        8 if !long => Step::Insert(index(random)),
        9 => Step::Remove(index(random)),
        10 => Step::SwapRemoveBack(index(random)),
        11 => Step::SwapRemoveFront(index(random)),
        12 => Step::Reserve(count(random)),
        13 => Step::ReserveExact(count(random)),
        14 => Step::ShrinkToFit,
        15 => Step::ShrinkTo(count(random)),
        16 => Step::Truncate(index(random)),
        17 if !long => Step::ExtendTrusted(count(random)),
        18 if !long => Step::ExtendFiltered(count(random)),
        19 => Step::MakeContiguous,
        20 => Step::RotateLeft(index(random)),
        21 => Step::RotateRight(index(random)),
        22 => Step::SplitOff(index(random)),
        23 if !long => Step::Append(count(random)),
        24 => Step::Resize(index(random)),
        25 => Step::RetainEven,
        26 => Step::Clone,
        27 => {
            let start = index(random);
            let end =
                start.saturating_add(random.below(length.saturating_sub(start).saturating_add(1)));
            Step::Drain(start, end)
        }
        28 => Step::CollectBack(index(random)),
        _ => Step::PopFront,
    }
}

/// `count` random cases of `steps` steps each.
fn random_cases(count: usize, steps: usize) -> Vec<Vec<Step>> {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    (0..count)
        .map(|_| {
            let mut length = 0_usize;
            let mut case = Vec::with_capacity(steps);
            while case.len() < steps {
                let step = random_step(&mut random, length);
                if let Some(after) = step.length_after(length) {
                    length = after;
                    case.push(step);
                }
            }
            case
        })
        .collect()
}

fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    for case in cases().into_iter().chain(random_cases(300, 40)) {
        write_case::<u8>(&mut out, &case)?;
        write_case::<u32>(&mut out, &case)?;
        write_case::<[u8; 3]>(&mut out, &case)?;
        write_case::<[u64; 200]>(&mut out, &case)?;
        write_case::<()>(&mut out, &case)?;
    }
    out.flush()
}
