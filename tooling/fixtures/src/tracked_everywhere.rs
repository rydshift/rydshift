//! A `#[track_caller]` closure the standard library calls from several of its lines, which one
//! depending on what steps it: each method of `filter`, `filter_map`, `inspect`, `take_while`,
//! `skip_while`, `map_while`, `scan`, `flat_map` and `repeat_with`, a slice's `split` and
//! `chunk_by`, `binary_search_by` and `dedup_by`, a deque's `retain_mut`, a sort's and a
//! selection's key, which each comparison calls twice, a closure a search of text calls as its
//! iterator steps, a thread's, and a `fold` over a chain. The same through the program's generic
//! code, by value and by borrow, and from a field.

use std::collections::VecDeque;
use std::iter;
use std::panic::Location;

fn at(name: &str, location: &Location<'_>) {
    println!("{name} {location}");
}

macro_rules! steps {
    ($name:literal, $make:expr) => {{
        println!("{}", $name);
        println!("next {:?}", $make.next());
        println!(
            "fold {}",
            $make.fold(0_u32, |sum, value| sum + u32::from(value))
        );
        println!(
            "try {:?}",
            $make.try_fold(0_u8, |sum, value| sum.checked_add(value))
        );
        println!("count {}", $make.count());
        println!("vec {:?}", $make.collect::<Vec<u8>>());
        for value in $make {
            println!("loop {value}");
        }
    }};
}

macro_rules! steps_back {
    ($make:expr) => {{
        println!("back {:?}", $make.next_back());
        println!(
            "rfold {}",
            $make.rfold(0_u32, |sum, value| sum + u32::from(value))
        );
        println!(
            "rtry {:?}",
            $make.try_rfold(0_u8, |sum, value| sum.checked_add(value))
        );
        println!("rev {:?}", $make.rev().collect::<Vec<u8>>());
    }};
}

fn kept<Call: FnMut(&u8) -> bool>(values: &[u8], call: Call) -> (Option<u8>, usize) {
    let mut filtered = values.iter().copied().filter(call);
    (filtered.next(), filtered.count())
}

struct Keeping<Call> {
    call: Call,
    values: Vec<u8>,
}

impl<Call: FnMut(&u8) -> bool> Keeping<Call> {
    fn kept(self) -> Vec<u8> {
        self.values.into_iter().filter(self.call).collect()
    }

    fn tried(&mut self) -> bool {
        (self.call)(&9) && self.values.iter().any(|value| (self.call)(value))
    }
}

fn adapters(values: [u8; 4]) {
    let odd = #[track_caller]
    |value: &u8| {
        at("odd", Location::caller());
        value % 2 == 1
    };
    steps!("filter", values.into_iter().filter(odd));
    steps_back!(values.into_iter().filter(odd));
    let halved = #[track_caller]
    |value: u8| {
        at("halved", Location::caller());
        (value % 2 == 0).then_some(value / 2)
    };
    steps!("filter_map", values.into_iter().filter_map(halved));
    steps_back!(values.into_iter().filter_map(halved));
    let seen = #[track_caller]
    |value: &u8| at(&format!("seen {value}"), Location::caller());
    steps!("inspect", values.into_iter().inspect(seen));
    steps_back!(values.into_iter().inspect(seen));
    let small = #[track_caller]
    |value: &u8| {
        at("small", Location::caller());
        *value < 3
    };
    steps!("take_while", values.into_iter().take_while(small));
    steps!("skip_while", values.into_iter().skip_while(small));
    let under = #[track_caller]
    |value: u8| {
        at("under", Location::caller());
        (value < 3).then_some(value)
    };
    steps!("map_while", values.into_iter().map_while(under));
    let summed = #[track_caller]
    |sum: &mut u8, value: u8| {
        at("summed", Location::caller());
        *sum += value;
        (*sum < 7).then_some(*sum)
    };
    steps!("scan", values.into_iter().scan(0, summed));
    let repeated = #[track_caller]
    |value: u8| {
        at("repeated", Location::caller());
        iter::repeat_n(value, usize::from(value % 3))
    };
    steps!("flat_map", values.into_iter().flat_map(repeated));
    steps_back!(values.into_iter().flat_map(repeated));
    let made = #[track_caller]
    || {
        at("made", Location::caller());
        7_u8
    };
    steps!("repeat_with", iter::repeat_with(made).take(2));
}

fn sequences(values: [u8; 4]) {
    let even = #[track_caller]
    |value: &u8| {
        at("even", Location::caller());
        value % 2 == 0
    };
    println!("{:?}", values.split(even).collect::<Vec<_>>());
    println!("{:?}", values.rsplit(even).collect::<Vec<_>>());
    println!("{:?}", values.split_inclusive(even).next_back());
    println!("{:?}", values.splitn(2, even).last());
    let mut chunks = [1_u8, 1, 2, 2, 3];
    let same = #[track_caller]
    |left: &u8, right: &u8| {
        at("same", Location::caller());
        left == right
    };
    let mut walked = chunks.chunk_by(same);
    println!("{:?} {:?}", walked.next(), walked.next_back());
    println!("{:?}", chunks.chunk_by_mut(same).count());
    let ordered = #[track_caller]
    |value: &u8| {
        at("ordered", Location::caller());
        value.cmp(&3)
    };
    println!("{:?}", values.binary_search_by(ordered));
    println!("{:?}", VecDeque::from(values).binary_search_by(ordered));
    let mut repeats = vec![1_u8, 1, 2, 3, 3];
    repeats.dedup_by(
        #[track_caller]
        |left, right| {
            at("dedup", Location::caller());
            left == right
        },
    );
    println!("{repeats:?}");
    let mut deque = VecDeque::from([1_u8, 2, 3, 4]);
    deque.retain_mut(
        #[track_caller]
        |value| {
            at("retained", Location::caller());
            *value += 1;
            *value % 2 == 0
        },
    );
    println!("{deque:?}");
}

fn sorted(values: [u8; 4]) {
    let keyed = #[track_caller]
    |value: &u8| {
        at("keyed", Location::caller());
        value % 3
    };
    let mut sorting = values;
    sorting.sort_by_key(keyed);
    println!("{sorting:?}");
    let mut sorting = values.to_vec();
    sorting.sort_unstable_by_key(keyed);
    println!("{sorting:?}");
    let mut selecting = values;
    println!("{:?}", selecting.select_nth_unstable_by_key(1, keyed).1);
    let mut sorting = values;
    sorting.sort_by(
        #[track_caller]
        |left, right| {
            at("compared", Location::caller());
            right.cmp(left)
        },
    );
    println!("{sorting:?}");
}

/// A thread calls its closure once it starts. Where threads are islands this is one.
fn threaded() {
    let started = std::thread::spawn(
        #[track_caller]
        || {
            at("started", Location::caller());
            7_u8
        },
    );
    println!("{:?}", started.join());
    std::thread::scope(|scope| {
        let scoped = scope.spawn(
            #[track_caller]
            || at("scoped", Location::caller()),
        );
        println!("{:?}", scoped.join());
    });
}

fn searched(text: &str) {
    let dashed = #[track_caller]
    |character: char| {
        at("dashed", Location::caller());
        character == '-'
    };
    let mut pieces = text.split(dashed);
    println!("{:?} {:?}", pieces.next(), pieces.next_back());
    println!("{:?}", text.rmatch_indices(dashed).collect::<Vec<_>>());
    println!("{:?}", text.splitn(2, dashed).collect::<Vec<_>>());
    println!("{:?}", text.find(dashed));
    println!("{:?}", text.trim_end_matches(dashed));
}

pub fn main() {
    let values = [1_u8, 2, 3, 4];
    adapters(values);
    sequences(values);
    sorted(values);
    searched("a-b-c-");
    threaded();
    let summing = #[track_caller]
    |sum: u32, value: u8| {
        at("summing", Location::caller());
        sum + u32::from(value)
    };
    println!("{}", values.into_iter().chain([9]).fold(0, summing));
    println!("{}", values.iter().copied().chain(5..7).rfold(0, summing));
    println!(
        "{:?}",
        values.into_iter().chain([9]).reduce(
            #[track_caller]
            |left, right| {
                at("reduced", Location::caller());
                left.max(right)
            }
        )
    );
    let mut count = 0_u8;
    let mut counted = #[track_caller]
    |value: &u8| {
        count += 1;
        at("counted", Location::caller());
        *value > count
    };
    println!("{:?}", kept(&values, &mut counted));
    println!("{:?}", kept(&values, counted));
    println!("{count}");
    let odd = #[track_caller]
    |value: &u8| {
        at("field", Location::caller());
        value % 2 == 1
    };
    let mut keeping = Keeping {
        call: odd,
        values: values.to_vec(),
    };
    println!("{}", keeping.tried());
    println!("{:?}", keeping.kept());
}
