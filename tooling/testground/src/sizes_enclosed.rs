//! Covers: fixtures::enclosed_sizes.
//! The size and alignment of a value whose type ends in an unsized one inside others: a struct,
//! structs nested, a `repr(C)` and a packed struct, cells, locks, a `ManuallyDrop` and a buffered
//! reader around a trait object or a slice, by `size_of_val`, `align_of_val` and
//! `Layout::for_value`; and what each measures evaluated once, a sized value's too.

use std::alloc::Layout;
use std::cell::{Cell, RefCell};
use std::fmt::Debug;
use std::io::{BufReader, Cursor, Read};
use std::mem::{ManuallyDrop, align_of_val, size_of_val};
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock};

struct Wrap<T: ?Sized> {
    turns: u8,
    value: T,
}

struct Pair<T: ?Sized> {
    first: u64,
    second: u16,
    rest: T,
}

#[repr(C)]
struct Ordered<T: ?Sized> {
    flag: u8,
    wide: u32,
    tail: T,
}

/// A packed struct's unsized tail is one that needs no drop.
#[repr(C, packed(2))]
struct Packed<T: ?Sized> {
    flag: u8,
    tail: ManuallyDrop<T>,
}

fn shown(label: &str, size: usize, align: usize, layout: Layout) {
    println!(
        "{label}: {size} {align} {} {}",
        layout.size(),
        layout.align()
    );
}

fn wrapped() {
    let small: &Wrap<dyn Debug> = &Wrap {
        turns: 1,
        value: 7u8,
    };
    let wide: &Wrap<dyn Debug> = &Wrap {
        turns: 2,
        value: 7u64,
    };
    let empty: &Wrap<dyn Debug> = &Wrap {
        turns: 3,
        value: (),
    };
    let array: &Wrap<dyn Debug> = &Wrap {
        turns: 4,
        value: [1u16, 2, 3],
    };
    for (label, value) in [
        ("small", small),
        ("wide", wide),
        ("empty", empty),
        ("array", array),
    ] {
        shown(
            label,
            size_of_val(value),
            align_of_val(value),
            Layout::for_value(value),
        );
        println!("{} {:?}", value.turns, &value.value);
    }
    let nested: &Wrap<Pair<dyn Debug>> = &Wrap {
        turns: 5,
        value: Pair {
            first: 9,
            second: 3,
            rest: 1u32,
        },
    };
    shown(
        "nested",
        size_of_val(nested),
        align_of_val(nested),
        Layout::for_value(nested),
    );
    println!(
        "{} {} {} {:?}",
        nested.turns, nested.value.first, nested.value.second, &nested.value.rest
    );
    let inner: &Pair<dyn Debug> = &nested.value;
    shown(
        "inner",
        size_of_val(inner),
        align_of_val(inner),
        Layout::for_value(inner),
    );
}

fn sliced() {
    let bytes: &Pair<[u8]> = &Pair {
        first: 1,
        second: 2,
        rest: [1u8, 2, 3, 4, 5],
    };
    shown(
        "bytes",
        size_of_val(bytes),
        align_of_val(bytes),
        Layout::for_value(bytes),
    );
    println!("{} {} {:?}", bytes.first, bytes.second, &bytes.rest);
    let none: &Wrap<[u32]> = &Wrap {
        turns: 6,
        value: [],
    };
    shown(
        "none",
        size_of_val(none),
        align_of_val(none),
        Layout::for_value(none),
    );
    let ordered: &Ordered<dyn Debug> = &Ordered {
        flag: 1,
        wide: 2,
        tail: 3u16,
    };
    shown(
        "ordered",
        size_of_val(ordered),
        align_of_val(ordered),
        Layout::for_value(ordered),
    );
    println!("{} {} {:?}", ordered.flag, ordered.wide, &ordered.tail);
    // A packed struct caps the alignment of its tail at its own.
    let packed: &Packed<[u32]> = &Packed {
        flag: 1,
        tail: ManuallyDrop::new([1u32, 2, 3]),
    };
    shown(
        "packed",
        size_of_val(packed),
        align_of_val(packed),
        Layout::for_value(packed),
    );
    println!("{}", packed.flag);
}

fn held() {
    let cell: Rc<RefCell<dyn Debug>> = Rc::new(RefCell::new(5u64));
    shown(
        "refcell",
        size_of_val(&*cell),
        align_of_val(&*cell),
        Layout::for_value(&*cell),
    );
    println!("{:?}", cell.borrow());
    let mut numbers = [1u16, 2, 3];
    let cells: &Cell<[u16]> = Cell::from_mut(&mut numbers[..]);
    shown(
        "cell",
        size_of_val(cells),
        align_of_val(cells),
        Layout::for_value(cells),
    );
    let locked: Arc<Mutex<dyn Debug + Send>> = Arc::new(Mutex::new(1u8));
    shown(
        "mutex",
        size_of_val(&*locked),
        align_of_val(&*locked),
        Layout::for_value(&*locked),
    );
    let shared: Arc<RwLock<dyn Debug + Send + Sync>> = Arc::new(RwLock::new([0u64; 2]));
    shown(
        "rwlock",
        size_of_val(&*shared),
        align_of_val(&*shared),
        Layout::for_value(&*shared),
    );
    let manual: Box<ManuallyDrop<dyn Debug>> = Box::new(ManuallyDrop::new(4u32));
    shown(
        "manual",
        size_of_val(&*manual),
        align_of_val(&*manual),
        Layout::for_value(&*manual),
    );
    println!("{:?}", &**manual);
    let mut reader: Box<BufReader<dyn Read>> = Box::new(BufReader::new(Cursor::new(vec![1u8, 2])));
    shown(
        "reader",
        size_of_val(&*reader),
        align_of_val(&*reader),
        Layout::for_value(&*reader),
    );
    let mut read = Vec::new();
    println!("{:?} {read:?}", reader.read_to_end(&mut read).ok());
}

fn evaluated() {
    let value: &Wrap<dyn Debug> = &Wrap {
        turns: 7,
        value: 'x',
    };
    let size = size_of_val({
        println!("measured");
        value
    });
    let align = align_of_val({
        println!("aligned");
        value
    });
    println!("{size} {align}");
    let sized = size_of_val({
        println!("sized");
        &5u64
    });
    let sized_align = align_of_val({
        println!("sized align");
        &5u16
    });
    let layout = Layout::for_value({
        println!("laid");
        &[1u8, 2, 3]
    });
    println!("{sized} {sized_align} {} {}", layout.size(), layout.align());
    let text = Layout::for_value("text");
    let slice = Layout::for_value(&[1u32, 2][..]);
    let object: &dyn Debug = &9u64;
    let made = Layout::for_value(object);
    println!(
        "{} {} {} {} {} {}",
        text.size(),
        text.align(),
        slice.size(),
        slice.align(),
        made.size(),
        made.align()
    );
}

pub fn main() {
    wrapped();
    sliced();
    held();
    evaluated();
}
