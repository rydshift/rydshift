//! The addresses of what an option, a result, a cell's guard and a map's entry lend: each lies in
//! what holds it, where rustc lays it out, and is where every other reference to it says.

use std::cell::{Ref, RefCell, RefMut};
use std::collections::{BTreeMap, BinaryHeap, HashMap, LinkedList, btree_map, hash_map};
use std::sync::{Mutex, RwLock};

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn address<T>(place: &T) -> usize {
    std::ptr::from_ref(place).addr()
}

fn options() {
    let mut number = Some(7u32);
    let mut point = Some(Point { x: 1, y: 2 });
    let number_at = address(&number);
    let point_at = address(&point);
    println!(
        "as_ref {:?} {:?}",
        number.as_ref().map(|held| address(held) - number_at),
        point.as_ref().map(|held| address(held) - point_at),
    );
    let lent = number.as_mut().map(|held| {
        *held += 1;
        address(held) - number_at
    });
    let moved = point.as_mut().map(|held| {
        held.x += held.y;
        address(&held.y) - point_at
    });
    println!("as_mut {lent:?} {moved:?} {number:?} {point:?}");
    let none: Option<Point> = None;
    println!("none {:?}", none.as_ref().map(address));
}

fn results() {
    let mut fine: Result<u32, u64> = Ok(3);
    let mut failed: Result<u32, u64> = Err(4);
    let (fine_at, failed_at) = (address(&fine), address(&failed));
    let held = fine.as_mut().map(|held| address(held) - fine_at);
    let error = failed.as_mut().map_err(|error| address(error) - failed_at);
    println!("results {held:?} {error:?}");
}

fn guards() {
    let number = RefCell::new(5u32);
    let point = RefCell::new(Point { x: 3, y: 4 });
    let (number_at, point_at) = (address(&number), address(&point));
    {
        let first = number.borrow();
        let second = Ref::clone(&first);
        println!(
            "borrow {} {} {}",
            address(&*first) - number_at,
            std::ptr::eq(&*first, &*second),
            format!("{:p}", &*first) == format!("{:p}", &*number.borrow()),
        );
    }
    {
        let mut held = point.borrow_mut();
        let y_at = address(&held.y) - point_at;
        held.x = 9;
        let whole = address(&*held) - point_at;
        let place: &mut Point = &mut held;
        println!("borrow_mut {whole} {y_at} {}", address(place) - point_at);
    }
    {
        let mut part = RefMut::map(point.borrow_mut(), |held| &mut held.y);
        *part += 1;
        println!("map {}", address(&*part) - point_at);
    }
    {
        let part = Ref::map(point.borrow(), |held| &held.y);
        println!(
            "shared map {} {}",
            address(&*part) - point_at,
            std::ptr::eq(&*part, &point.borrow().y),
        );
    }
    println!("part {}", address(&point.borrow().y) - point_at);
    println!(
        "mutable part {}",
        raised(&mut point.borrow_mut().y) - point_at
    );
    let tried = number.try_borrow().map(|held| address(&*held) - number_at);
    let taken = number
        .try_borrow_mut()
        .map(|held| address(&*held) - number_at);
    println!("try {tried:?} {taken:?} {:?}", point.borrow());
}

fn raised(place: &mut i32) -> usize {
    *place += 1;
    address(place)
}

fn hashed() {
    let mut map: HashMap<u32, Point> = HashMap::new();
    let inserted = address(map.entry(1).or_insert(Point { x: 1, y: 1 }));
    let found = map.get(&1).map(address);
    let again = address(map.entry(1).or_insert_with(|| Point { x: 2, y: 2 }));
    let mut modified = 0;
    map.entry(1).and_modify(|held| {
        held.x += 1;
        modified = address(held);
    });
    let occupied = match map.entry(1) {
        hash_map::Entry::Occupied(mut entry) => address(entry.get()) == address(entry.get_mut()),
        hash_map::Entry::Vacant(_) => false,
    };
    println!(
        "hash {} {} {} {occupied} {:?}",
        Some(inserted) == found,
        again == inserted,
        modified == inserted,
        map.get(&1),
    );
}

fn ordered() {
    let mut map: BTreeMap<u32, u16> = BTreeMap::new();
    let second = address(map.entry(2).or_insert(20));
    let third = address(map.entry(3).or_default());
    let keyed = address(
        map.entry(4)
            .or_insert_with_key(|key| u16::try_from(*key).unwrap_or(0)),
    );
    let occupied = match map.entry(3) {
        btree_map::Entry::Occupied(entry) => address(entry.into_mut()) == third,
        btree_map::Entry::Vacant(_) => false,
    };
    println!(
        "btree {} {} {} {occupied} {map:?}",
        third - second,
        keyed - third,
        map.get(&2).map(address) == Some(second),
    );
}

fn locks() {
    let mutex = Mutex::new(Point { x: 1, y: 2 });
    let lock = RwLock::new(6u32);
    let (mutex_at, lock_at) = (address(&mutex), address(&lock));
    let first = {
        let mut held = mutex.lock().unwrap();
        held.x += 1;
        address(&*held)
    };
    let second = mutex.try_lock().map(|held| address(&*held)).ok();
    let read = address(&*lock.read().unwrap());
    let written = {
        let mut held = lock.write().unwrap();
        *held += 1;
        address(&*held)
    };
    println!(
        "locks {} {} {} {:?}",
        Some(first) == second,
        read == written,
        first >= mutex_at && read >= lock_at,
        lock.read().map(|held| *held).ok(),
    );
}

enum Shape {
    Dot(Point),
    Line { from: Point, to: Point },
}

/// The elements a pattern binds of a slice lie where the slice's do, counted from either end.
fn ends(points: &[Point]) {
    if let [first, .., Point { y, .. }] = points {
        println!(
            "ends {} {}",
            std::ptr::eq(first, &points[0]),
            address(y) - address(first),
        );
    }
}

/// Counts what gives a reference, which matching it runs once.
fn asked<'held, Held: ?Sized>(count: &RefCell<u32>, held: &'held Held) -> &'held Held {
    *count.borrow_mut() += 1;
    held
}

/// What a pattern binds of what a call gives lies where that does, and the call runs once.
fn given(points: &[Point]) {
    let count = RefCell::new(0u32);
    match asked(&count, points).split_at(1).1 {
        [first, .., last] => println!(
            "given {} {}",
            address(first) - address(&points[0]),
            address(&last.y) - address(first),
        ),
        rest => println!("given {}", rest.len()),
    }
    let Point { y, .. } = asked(&count, &points[1]);
    println!("given y {} {y}", address(y) - address(&points[1]));
    let Point { x, y } = &made();
    println!("made {}", address(y) - address(x));
    let mut changed = points.to_vec();
    let start = address(&changed[0]);
    if let [_, Point { x, .. }, ..] = changed.split_at_mut(1).1 {
        *x += 10;
        println!("changed {}", address(x) - start);
    }
    println!("asked {} {changed:?}", count.borrow());
    let small = Pair {
        first: 1u16,
        second: 2u64,
    };
    println!("handed {:?}", handed(&[4u16, 5, 6], &small));
    let whole = Pair {
        first: points[0],
        second: 'a',
    };
    println!("handed {:?}", handed(points, &whole));
}

struct Pair<First, Second> {
    first: First,
    second: Second,
}

/// The same in generic code, where only the layouts it is handed say where a part lies.
fn handed<First, Second>(row: &[First], pair: &Pair<First, Second>) -> [usize; 4] {
    let Pair { first, second } = pair;
    let (start, end) = match row {
        [only] => (address(only), address(only)),
        [first, .., last] => (address(first), address(last)),
        [] => (0, 0),
    };
    [
        start - row.as_ptr().addr(),
        end - start,
        address(first) - address(pair),
        address(second) - address(pair),
    ]
}

fn made() -> Point {
    Point { x: 7, y: 8 }
}

/// What a pattern binds by reference lies in what it matches, through a reference or not.
fn bound() {
    let held = Some(Point { x: 5, y: 6 });
    let held_at = address(&held);
    if let Some(point) = &held {
        println!(
            "some {} {}",
            address(point) - held_at,
            address(&point.y) - held_at
        );
    }
    let shape = Shape::Line {
        from: Point { x: 0, y: 1 },
        to: Point { x: 2, y: 3 },
    };
    let shape_at = address(&shape);
    match &shape {
        Shape::Dot(at) => println!("dot {}", address(at) - shape_at),
        Shape::Line { from, to } => println!(
            "line {} {} {}",
            address(from) - shape_at,
            address(to) - address(from),
            from.x + to.y,
        ),
    }
    let mut pair = (7u32, Point { x: 8, y: 9 });
    let pair_at = address(&pair);
    let (number, ref point) = pair;
    println!("pair {number} {}", address(point) - pair_at);
    let (number, point) = &mut pair;
    *number += 1;
    point.x += 1;
    println!(
        "pair {} {} {}",
        address(number) - pair_at,
        address(point) - pair_at,
        pair.0,
    );
    let points = vec![
        Point { x: 1, y: 2 },
        Point { x: 3, y: 4 },
        Point { x: 5, y: 6 },
    ];
    ends(&points);
    given(&points);
    let row = [1u16, 2, 3, 4];
    let [first, .., last] = &row;
    println!(
        "row {} {}",
        address(first) - address(&row),
        address(last) - address(first)
    );
}

fn linked() {
    let mut list = LinkedList::from([1u32, 2, 3]);
    let front = list.front().map(address);
    let walked: Vec<usize> = list.iter().map(address).collect();
    let changed = list.back_mut().map(|last| {
        *last += 1;
        address(last)
    });
    println!(
        "list {} {} {list:?}",
        front == walked.first().copied(),
        changed == walked.last().copied(),
    );
    let mut heap = BinaryHeap::from([4u32, 9, 2]);
    let greatest = heap.peek().map(address);
    let each: Vec<usize> = heap.iter().map(address).collect();
    let guarded = heap.peek_mut().map(|mut held| {
        *held -= 1;
        address(&*held)
    });
    println!(
        "heap {} {} {} {:?}",
        greatest == each.first().copied(),
        guarded == greatest,
        each[1] - each[0],
        heap.peek(),
    );
    let mut map = HashMap::from([(1u8, 5u32)]);
    let got = map.get(&1).map(address);
    let changing = map.get_mut(&1).map(|value| address(value));
    let each = map.iter_mut().map(|(_, value)| address(value)).next();
    println!("mutable {} {}", got == changing, got == each);
}

pub fn main() {
    linked();
    options();
    results();
    guards();
    hashed();
    ordered();
    locks();
    bound();
    dot();
}

fn dot() {
    let shape = Shape::Dot(Point { x: 1, y: 1 });
    let (Shape::Dot(at) | Shape::Line { from: at, .. }) = &shape;
    println!("dot {}", at.x + at.y);
}
