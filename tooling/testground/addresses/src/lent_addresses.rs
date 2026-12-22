//! The addresses of what an option, a result, a cell's guard and a map's entry lend: each lies in
//! what holds it, where rustc lays it out, and is where every other reference to it says.

use std::cell::{Ref, RefCell, RefMut};
use std::collections::{BTreeMap, HashMap, btree_map, hash_map};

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
    let tried = number.try_borrow().map(|held| address(&*held) - number_at);
    let taken = number.try_borrow_mut().map(|held| address(&*held) - number_at);
    println!("try {tried:?} {taken:?} {:?}", point.borrow());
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
    let keyed = address(map.entry(4).or_insert_with_key(|key| u16::try_from(*key).unwrap_or(0)));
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

pub fn main() {
    options();
    results();
    guards();
    hashed();
    ordered();
}
