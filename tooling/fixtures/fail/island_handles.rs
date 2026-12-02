//@ flags: --islands
// A struct, an enum or a union with a need keeps its values in the island, and translated code
// holds each by a handle. A handle crosses by itself, by reference, or given back in an option
// or a result, and nothing that crosses holds one. A type whose values are copied, or that is
// generic, has no handles: its values never leave the island. A handle given back may borrow
// what the island keeps, and never a parameter the island holds for the call alone.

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
    //~^ ERROR rydshift: the values of `Cell` stay in the island, and `labels` cannot be an island function to reach into one: its parameter `cells` is a `std::vec::Vec<Cell>`, and a `Cell` stays in the island, and no value that crosses can hold it
}

pub fn label_of(cell: Option<&Cell>) -> String {
    cell.map_or_else(String::new, |cell| cell.label.clone())
    //~^ ERROR rydshift: the values of `Cell` stay in the island, and `label_of` cannot be an island function to reach into one: its parameter `cell` is a `std::option::Option<&Cell>`, and a `Cell` stays in the island, and no value that crosses can hold it
}

pub fn pair(left: &str, right: &str) -> (Cell, Cell) {
    (Cell::new(left), Cell::new(right))
}

pub fn made_twice(label: &str) -> [Cell; 2] {
    [
        Cell {
            value: Box::into_raw(Box::new(1)),
            //~^ ERROR rydshift: raw pointers need an island, and `made_twice` cannot be one: it returns a `[Cell; 2]`, and a `Cell` stays in the island, and no value that crosses can hold it
            label: label.to_owned(),
        },
        Cell::new(label),
    ]
}

/// The words of a text, from where the next one starts.
pub struct Words<'text> {
    next: *const u8,
    text: &'text str,
}

pub fn words(text: &str) -> Words<'_> {
    let words = Words {
        next: text.as_ptr(),
        //~^ ERROR rydshift: raw pointers need an island, and `words` cannot be one: it returns a `Words<'_>`, which stays in the island, and may borrow a parameter the island holds for the call alone
        text,
    };
    assert_eq!(words.next, words.text.as_ptr());
    words
}

/// A pointer copied wherever it goes.
#[derive(Clone, Copy)]
pub struct Address(*const u8);

pub fn address_of(text: &str) -> Address {
    let address = Address(text.as_ptr());
    //~^ ERROR rydshift: raw pointers need an island, and `address_of` cannot be one: it returns a `Address`, which is `Copy`, and a value that stays in an island is never copied out of it
    assert!(!address.0.is_null());
    address
}

/// A slot of any type behind a raw pointer.
pub struct Slot<T> {
    value: *mut T,
}

pub fn empty_slot() -> Slot<u8> {
    let slot: Slot<u8> = Slot {
        value: std::ptr::null_mut(),
        //~^ ERROR rydshift: raw pointers need an island, and `empty_slot` cannot be one: it returns a `Slot<u8>`, which is generic
    };
    assert!(slot.value.is_null());
    slot
}
