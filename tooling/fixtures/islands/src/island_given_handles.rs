//! Values that stay in the island, given back by island functions inside what crosses as bytes:
//! in a tuple beside numbers and an option, in a vector of tuples with a capacity of its own and
//! in an empty one, in a box, in an array, on either side of a result inside a vector, and a
//! `Copy` one in a vector. Each is held by a handle from then on, and the island drops it when
//! translated code lets go of it, in the order Rust drops what holds it.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// A number on the heap, behind a raw pointer, with a label.
pub struct Cell {
    value: *mut i64,
    label: String,
}

impl Cell {
    fn new(label: &str, value: i64) -> Cell {
        Cell {
            value: Box::into_raw(Box::new(value)),
            label: label.to_owned(),
        }
    }

    pub fn get(&self) -> i64 {
        // SAFETY: `value` is the box `new` made, which only `drop` frees.
        unsafe { *self.value }
    }

    pub fn label(&self) -> String {
        self.label.clone()
    }
}

impl Drop for Cell {
    fn drop(&mut self) {
        println!("drop {} holding {}", self.label, self.get());
        // SAFETY: as in `get`, and nothing reads the box after this.
        drop(unsafe { Box::from_raw(self.value) });
    }
}

/// Where a text starts: a value of the island that translated code copies as `Copy` does.
#[derive(Clone, Copy)]
pub struct Start(*const u8);

impl Start {
    pub fn is(self, other: Start) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

fn split(value: i64) -> (Cell, i64, Option<Cell>) {
    set_aside!();
    let half = value / 2;
    (
        Cell::new("whole", value),
        half,
        (half != 0).then(|| Cell::new("half", half)),
    )
}

fn numbered(count: u8) -> Vec<(u8, Cell)> {
    set_aside!();
    let mut cells = Vec::with_capacity(usize::from(count).saturating_add(3));
    for index in 0..count {
        cells.push((
            index,
            Cell::new(
                &format!("cell {index}"),
                i64::from(index).saturating_mul(10),
            ),
        ));
    }
    cells
}

fn boxed(value: i64) -> Box<Cell> {
    set_aside!();
    Box::new(Cell::new("boxed", value))
}

fn pair(left: i64, right: i64) -> [Cell; 2] {
    set_aside!();
    [Cell::new("left", left), Cell::new("right", right)]
}

fn parsed(texts: &str) -> Vec<Result<(String, Cell), Cell>> {
    set_aside!();
    texts
        .split(',')
        .map(|text| match text.parse::<i64>() {
            Ok(value) => Ok((text.to_owned(), Cell::new(text, value))),
            Err(_) => Err(Cell::new(&format!("refused {text}"), -1)),
        })
        .collect()
}

fn starts(text: &str) -> Vec<Start> {
    set_aside!();
    let first = text.as_ptr();
    vec![Start(first), Start(first.wrapping_add(1)), Start(first)]
}

fn described(cell: &Cell) -> String {
    format!("{}={}", cell.label(), cell.get())
}

pub fn main() {
    let (whole, half, rest) = split(9);
    println!(
        "{} {half} {:?}",
        described(&whole),
        rest.as_ref().map(described)
    );
    drop(rest);
    println!("{:?}", split(1).2.is_none());

    let cells = numbered(3);
    println!("{} of {}", cells.len(), cells.capacity());
    for (index, cell) in &cells {
        println!("{index}: {}", described(cell));
    }
    let none = numbered(0);
    println!("{} of {}", none.len(), none.capacity());
    drop(cells);

    let held = boxed(7);
    println!("{}", described(&held));

    let [left, right] = pair(1, 2);
    println!("{} {}", described(&right), described(&left));
    drop(left);

    for result in parsed("4,x,12") {
        match result {
            Ok((text, cell)) => println!("ok {text}: {}", described(&cell)),
            Err(cell) => println!("err {}", described(&cell)),
        }
    }

    let text = String::from("ab");
    if let [first, second, third] = starts(&text).as_slice() {
        println!("{} {}", first.is(*third), first.is(*second));
    }
    println!("{}", described(&whole));
}
