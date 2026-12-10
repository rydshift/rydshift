//@ flags: --islands
// A struct, an enum or a union with a need keeps its values in the island, and translated code
// holds each by a handle. A handle crosses by itself, by reference, given back in an option or a
// result, or in what is lent behind a shared reference, and nothing else that crosses holds one.
// A type that is generic over a type has no handles: its values never leave the island.

/// A labelled number behind a raw pointer.
pub struct Cell {
    value: *mut i64,
    label: String,
}

impl Cell {
    pub fn new(label: &str) -> Cell {
        Cell {
            value: Box::into_raw(Box::new(0)),
            label: label.to_owned(),
        }
    }

    pub fn is_held(&self) -> bool {
        !self.value.is_null()
    }
}

pub fn labels(cells: Vec<Cell>) -> Vec<String> {
    cells.into_iter().map(|cell| cell.label).collect()
    //~^ ERROR rydshift: the values of `Cell` stay in the island, and `labels` cannot be an island function to reach into one: its parameter `cells` is a `std::vec::Vec<Cell>`, and a `Cell` stays in the island, and no value that crosses but one lent behind a shared reference can hold it
}

pub fn pair(left: &str, right: &str) -> (Cell, Cell) {
    (Cell::new(left), Cell::new(right))
}

/// A slot of any type behind a raw pointer.
pub struct Slot<T> {
    value: *mut T,
}

pub fn empty_slot() -> Slot<u8> {
    let slot: Slot<u8> = Slot {
        value: std::ptr::null_mut::<u8>().wrapping_add(0),
        //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `empty_slot` cannot be one: it returns a `Slot<u8>`, which is generic
    };
    assert!(slot.value.is_null());
    slot
}
