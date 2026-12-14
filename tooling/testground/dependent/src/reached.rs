//! Covers: fixtures_dependent::across_crates, fixtures_dependent::awaited,
//! fixtures_dependent::portable_layouts, fixtures_dependent::projected_across,
//! fixtures_dependent::published_forms, fixtures_dependent::sorted_callbacks,
//! fixtures_dependent::tracked_impl, fixtures_deferred_supported::process_dependency,
//! fixtures_dependency_same_version::identities, fixtures_dependency_base::shapes,
//! fixtures_dependency_base::raising, fixtures_dependency_base::values, either::sides.
//! What a crate reaches of its dependencies: their functions, types, statics, re-exports under
//! another crate's paths, a macro naming its crate through `$crate`, a value a build script
//! handed its crate, a derive run on the host, an `async fn`, trait impls with this crate's types
//! (derived, operators, conversions, iterators, trait objects), generic code handed this crate's
//! dictionaries and the layouts of what it sorts, trait objects inside whole layouts, a type
//! whose fields name a projection of its parameter, destructors, a tracked impl of a trait whose
//! requirement takes no location, constructors handed as functions; a supported operation reached through a dependency; a crate
//! from crates.io beside a later version of it; and two crates of one name and version from
//! different sources.

use std::any::TypeId;
use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt::Debug;
use std::hint::black_box;

use either::Either;
use fixtures_dependency::shapes::Shape;
use fixtures_dependency::{
    BaseCounter, Named, Reading, Tagged, base_greeting, borrowed_callback_pair_identity,
    boxed_named, callback_pair_identity, closure_pair_identity, coroutine_pair_identity,
    describe_all, function_pair_identity, impl0, indirect_process_ids_agree, loud_pair,
    opaque_pair_identity, process_ids_agree,
};
use fixtures_dependency_base::raising::raised;
use fixtures_dependency_base::values::{Countdown, Point};
use fixtures_dependency_base::{
    Counter, Describe, GREETING, Loud, Peeking, UntrackedName, built, by_key, checked_divide,
    doubled, largest, loud, ranked, total, untracked_name_of,
};

struct Local(u8);

impl Describe for Local {
    fn describe(&self) -> String {
        format!("local {}", self.0)
    }
}

#[derive(fixtures_dependency_derive::Describe)]
struct Plain;

#[derive(fixtures_dependency_derive::Describe)]
enum Choice {
    Only,
}

/// Says which of its values it compares.
#[derive(Debug, Eq, PartialEq)]
struct Shown(u8);

impl PartialOrd for Shown {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Shown {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("cmp {} {}", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

struct Tracked;

impl UntrackedName for Tracked {
    #[track_caller]
    fn untracked_name(&self) -> u8 {
        panic!("tracked dependency impl")
    }
}

fn ranked_marked<T: Ord>(items: Vec<T>) -> Vec<(T, char)> {
    ranked(items.into_iter().map(|item| (item, 'x')).collect())
}

fn with_more<I: Iterator>(items: I) -> Vec<(I::Item, bool)> {
    let mut peeking = Peeking::new(items);
    let mut paired = Vec::new();
    while let Some(item) = peeking.next() {
        let more = peeking.peek().is_some();
        paired.push((item, more));
    }
    paired
}

fn called<T: Ord + Clone + Debug>(keys: &[T]) -> Vec<(T, u8)> {
    let callbacks: Vec<(T, Box<dyn Fn() -> u8>)> = keys
        .iter()
        .zip(0_u8..)
        .map(|(key, position)| {
            let callback: Box<dyn Fn() -> u8> = Box::new(move || position.wrapping_mul(10));
            (key.clone(), callback)
        })
        .collect();
    by_key(callbacks)
        .into_iter()
        .map(|(key, callback)| (key, callback()))
        .collect()
}

fn sided(value: u8) -> Either<u8, String> {
    if value.is_multiple_of(2) {
        Either::Left(value)
    } else {
        Either::Right(format!("odd {value}"))
    }
}

fn crates() {
    let mut counter = Counter::new();
    counter.bump();
    let mut base_counter = BaseCounter::new();
    println!(
        "{GREETING} {} {} {} {:?} {:?}",
        base_greeting(),
        counter.bump(),
        base_counter.bump(),
        largest(&[3, 9, 4]),
        largest(&[1.5, 0.5])
    );
    let named = Named {
        name: "ann".to_owned(),
    };
    println!(
        "{} / {} {} {:?} {}",
        named.describe(),
        named.shout(),
        impl0(),
        describe_all(&[Local(1), Local(2)]),
        Local(3).shout()
    );
    {
        let (left, right) = loud_pair(1, 2);
        let macro_made = loud!(7_u8);
        println!("pair {} {} {}", left.0, right.0, macro_made.0);
    }
    for shape in [Shape::Circle { radius: 1.0 }, Shape::Square { side: 2.0 }] {
        println!("{shape} {:.2}", shape.area());
    }
    let _held = Loud(9);
    println!(
        "{} {} {}",
        checked_divide(9, black_box(3)),
        built(),
        process_ids_agree() && indirect_process_ids_agree()
    );
    let shown = |values: &[u8]| {
        values
            .iter()
            .map(|value| Shown(*value))
            .collect::<Vec<Shown>>()
    };
    println!("{:?}", ranked(shown(&[4, 1, 3, 1, 2])));
    println!("{:?}", ranked_marked(shown(&[2, 5, 1])));
    let louds: Vec<Loud> = [4, 5].into_iter().map(Loud).collect();
    println!("{} louds", louds.len());
    drop(louds);
    let readings: Vec<Reading> = [3_i16, -1]
        .into_iter()
        .map(Reading::Celsius)
        .chain([Reading::Missing])
        .collect();
    println!("{readings:?}");
}

fn forms() {
    let Choice::Only = Choice::Only;
    println!(
        "{} / {} {} {} {}",
        Plain.describe(),
        Plain.shout(),
        Choice::Only.describe(),
        total(&[1_u8, 2, 3]),
        total(&[70_000_u32, 1])
    );
    for value in [4, 5] {
        match sided(value) {
            Either::Left(even) => print!("left {even} "),
            Either::Right(odd) => print!("right {odd} "),
        }
    }
    let later: either_two::Either<u8, ()> = either_two::Either::Left(1);
    println!(
        "{:?} {} {}",
        sided(6).flip().left(),
        later.side(),
        either_two::Either::<(), u8>::Right(2).side()
    );
    let moved = Point::from((1, 2)) + Point { x: 3, y: 4 };
    let mut points = vec![Point { x: 2, y: 0 }, Point { x: 1, y: 5 }, moved];
    points.sort();
    let unique: BTreeSet<Point> = points.iter().copied().chain([moved]).collect();
    let converted: Point = (7, 8).into();
    println!(
        "{moved:?} {} {:?} {points:?} {:?} {} {converted:?}",
        moved == Point { x: 4, y: 6 },
        Point::default(),
        points.iter().max(),
        unique.len()
    );
    println!(
        "{:?} {} {:?}",
        Countdown(3).collect::<Vec<_>>(),
        Countdown(4).map(u32::from).sum::<u32>(),
        Countdown(2).last()
    );
    println!("raised {} {}", raised(7_u8), raised(1.5_f64));
    let described: Vec<Box<dyn Describe>> =
        vec![boxed_named("bo"), Box::new(Plain), Box::new(Tagged)];
    for item in &described {
        println!("{} / {}", item.describe(), item.shout());
    }
    println!(
        "{} {}",
        base16ct::encoded_len(b"rust"),
        local_base16ct::encoded_len(b"rust")
    );
}

fn layouts() {
    println!(
        "{} {}",
        callback_pair_identity::<u8>() == TypeId::of::<(u8, Box<dyn Fn() -> u8>)>(),
        callback_pair_identity::<u8>() == TypeId::of::<(u16, Box<dyn Fn() -> u8>)>()
    );
    println!(
        "{} {}",
        borrowed_callback_pair_identity::<u8>()
            == TypeId::of::<(u8, Box<dyn for<'value> Fn(&'value u8) -> u8>)>(),
        function_pair_identity::<u8>() == TypeId::of::<(u8, fn(u8) -> u8)>()
    );
    println!(
        "{} {}",
        closure_pair_identity::<u8>() == closure_pair_identity::<u8>(),
        closure_pair_identity::<u8>() != closure_pair_identity::<u16>()
    );
    println!(
        "{} {}",
        coroutine_pair_identity::<u8>() == coroutine_pair_identity::<u8>(),
        coroutine_pair_identity::<u8>() != coroutine_pair_identity::<u16>()
    );
    println!(
        "{} {}",
        opaque_pair_identity::<u8>() == opaque_pair_identity::<u8>(),
        opaque_pair_identity::<u8>() != opaque_pair_identity::<u16>()
    );
    let mut peeking = Peeking::new(vec![String::from("a"), String::from("b")].into_iter());
    println!("{:?}", peeking.peek());
    println!("{:?}", peeking.next());
    println!(
        "{:?} {:?} {:?}",
        peeking.collect::<Vec<String>>(),
        with_more([1_u8, 2, 3].into_iter()),
        with_more("xy".chars())
    );
    let first: Box<dyn Fn() -> u8> = Box::new(|| 1);
    let second: Box<dyn Fn() -> u8> = Box::new(|| 2);
    let sorted: Vec<(i32, u8)> = by_key(vec![(2, first), (1, second)])
        .iter()
        .map(|(key, callback)| (*key, callback()))
        .collect();
    println!(
        "{sorted:?} {:?} {:?}",
        called(&[3_u8, 1, 2, 1, 3]),
        called(&["pear", "fig", "pear", "apple"].map(String::from))
    );
    let many: Vec<u32> = (0..40_u32).map(|value| value.wrapping_mul(7) % 5).collect();
    println!(
        "{:?} {:?}",
        called(&[(2_u64, 'b'), (1, 'z'), (2, 'a')]),
        called(&many)
    );
}

pub async fn main() {
    crates();
    forms();
    layouts();
    println!("doubled {}", doubled(21).await);
}

pub fn panic_case_divide_by_zero() {
    let _held = Loud(4);
    println!("{}", checked_divide(1, black_box(0)));
}

pub fn panic_case_tracked_direct() {
    let _name = Tracked.untracked_name();
}

pub fn panic_case_tracked_through_dependency_bound() {
    let _name = untracked_name_of(&Tracked);
}
