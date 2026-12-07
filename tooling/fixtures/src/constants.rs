//! Constants and statics: a constant whose value is a block with locals of its own, one that is
//! a new value at each use, one repeated into an array, statics read where they are, and the
//! elements of a local array written in place, nested, through a reference and checked against
//! its bounds; and a standard constant that is a tuple, read as the value it evaluates to.

const LIMIT: u32 = 10;
const SQUARE: i32 = {
    let side = 7;
    side * side
};
const NAMES: [&str; 3] = ["ash", "birch", "cedar"];
const EMPTY: Vec<i32> = Vec::new();
const OUT_OF_BOUNDS: usize = 4;

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

const ORIGIN: Point = Point { x: 0, y: -1 };

static GREETING: &str = "hello";
static TABLE: [u8; 4] = [1, 2, 4, 8];

pub fn main() {
    println!("{} {}", LIMIT, SQUARE);
    println!("{:?}", char::UNICODE_VERSION);
    for name in NAMES {
        println!("{name}");
    }

    let mut first = EMPTY;
    first.push(1);
    let second = EMPTY;
    println!("{:?} {:?}", first, second);
    let mut rows: [Vec<i32>; 2] = [EMPTY; 2];
    rows[0].push(5);
    println!("{:?}", rows);

    let mut moved = ORIGIN;
    moved.x += 3;
    println!("{:?} {:?} {}", moved, ORIGIN, moved.y);

    println!("{} {:?} {}", GREETING, TABLE, TABLE[3]);

    let mut grid = [[0u8; 3]; 2];
    grid[1][2] = 9;
    grid[0][0] += 1;
    println!("{:?}", grid);
}

fn write_at(values: &mut [i32; 3], position: usize) {
    values[position] = 0;
}

pub fn panic_case_write_past_the_end() {
    let mut values = [1, 2, 3];
    write_at(&mut values, 1);
    println!("{:?}", values);
    write_at(&mut values, OUT_OF_BOUNDS);
}
