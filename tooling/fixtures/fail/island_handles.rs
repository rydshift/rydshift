//@ flags: --islands
// A struct, an enum or a union with a need keeps its values in the island, and translated code
// holds each by a handle. A handle crosses by itself, by reference, or with what holds it where
// that is moved or lent to the island, and not in what a reference given back refers to, whose copy
// on the other side would hold it beside it.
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

/// A value of any type beside a number.
pub struct Numbered<T> {
    pub number: u8,
    pub value: T,
}

pub fn labelled(cell: &Numbered<Cell>) -> &Numbered<Cell> {
    assert!(!cell.value.label.is_empty());
    //~^ ERROR rydshift: the values of `Cell` stay in the island, and `labelled` cannot be an island function to reach into one: it returns a `&Numbered<Cell>`, and a `Cell` stays in the island, and crosses with what holds it only where that is moved or lent to the island
    cell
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
