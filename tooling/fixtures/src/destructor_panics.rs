//! A destructor that panics: what is left of the value still drops while the panic unwinds, the
//! fields after it, the elements and entries after it, the locals declared before it. A second
//! destructor that panics while a panic unwinds aborts the process.

use std::collections::{BTreeMap, VecDeque};

/// Drops loudly, and panics as it drops when it is armed.
struct Bomb {
    name: u32,
    armed: bool,
}

impl Drop for Bomb {
    fn drop(&mut self) {
        println!("drop {}", self.name);
        if self.armed {
            panic!("bomb {}", self.name);
        }
    }
}

fn bomb(name: u32) -> Bomb {
    Bomb { name, armed: true }
}

fn quiet(name: u32) -> Bomb {
    Bomb { name, armed: false }
}

struct Pair {
    _first: Bomb,
    _second: Bomb,
}

struct Guarded {
    _inner: Bomb,
}

impl Drop for Guarded {
    fn drop(&mut self) {
        println!("drop guarded");
        panic!("guarded");
    }
}

pub fn main() {
    println!("nothing panics: {}", quiet(0).name);
}

/// The first field panics as it drops; the second still drops.
pub fn panic_case_field_panics() {
    let _pair = Pair {
        _first: bomb(1),
        _second: quiet(2),
    };
}

/// The destructor panics; the fields still drop.
pub fn panic_case_destructor_panics() {
    let _guarded = Guarded { _inner: quiet(3) };
}

/// An element in the middle panics; the ones after it still drop.
pub fn panic_case_element_panics() {
    let _values = Vec::from([quiet(4), bomb(5), quiet(6)]);
}

/// A tuple's first part panics; the second still drops.
pub fn panic_case_tuple_part_panics() {
    let _parts = (bomb(7), quiet(8));
}

/// A map's value panics as the map drops; the entries after it still drop.
pub fn panic_case_entry_panics() {
    let _map = BTreeMap::from([(1, quiet(9)), (2, bomb(10)), (3, quiet(11))]);
}

/// Of two locals, the later one panics as it drops; the earlier one still drops.
pub fn panic_case_local_panics() {
    let _earlier = quiet(12);
    let _later = bomb(13);
}

/// The iterator panics while it is collected: what was gathered drops.
pub fn panic_case_collect_panics() {
    let _values: Vec<Bomb> = (14..18)
        .map(|name| {
            if name == 16 {
                panic!("no bomb {name}");
            }
            quiet(name)
        })
        .collect();
}

/// The same, into a deque.
pub fn panic_case_collect_deque_panics() {
    let _values: VecDeque<Bomb> = (18..21)
        .map(|name| {
            if name == 20 {
                panic!("no bomb {name}");
            }
            quiet(name)
        })
        .collect();
}

/// A local's destructor panics while another panic unwinds: the process aborts.
pub fn panic_case_destructor_panics_while_unwinding() {
    let _first = quiet(21);
    let _second = bomb(22);
    let _third = quiet(23);
    panic!("first panic");
}
