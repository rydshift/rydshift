//! The addresses of what an index reaches: an element of a vector, a slice, an array or a deque,
//! by a position written or computed, a map's value, and a field of each, borrowed shared, to
//! change, or as a raw pointer; and what an iterator over a slice or out of a vector has left, which
//! lies where the slice's or the vector's elements do.

use std::collections::{BTreeMap, HashMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

struct Line {
    start: Point,
    ends: [u32; 3],
    points: Vec<Point>,
}

fn line() -> Line {
    Line {
        start: Point { x: 1, y: 2 },
        ends: [1, 2, 3],
        points: vec![Point { x: 5, y: 6 }, Point { x: 7, y: 8 }],
    }
}

fn address<T: ?Sized>(place: &T) -> usize {
    std::ptr::from_ref(place).addr()
}

fn changed_at<T: ?Sized>(place: &mut T) -> usize {
    std::ptr::from_mut(place).addr()
}

/// What generic code makes of `value`, whose address nothing reads.
fn made<T, U: From<T>>(value: T) -> U {
    U::from(value)
}

/// The next of `positions`, which says that it was asked.
fn asked(positions: &mut Vec<usize>) -> usize {
    let next = positions.pop().unwrap_or(0);
    println!("asked {next}");
    next
}

fn arrays() {
    let ends = [1u32, 2, 3];
    let points = [Point { x: 1, y: 2 }, Point { x: 3, y: 4 }];
    let grid = [[1u32, 2], [3, 4]];
    for index in 0..2 {
        println!(
            "array {} {} {}",
            address(&ends[index]) - address(&ends),
            address(&points[index].y) - address(&points),
            address(&grid[index][1 - index]) - address(&grid),
        );
    }
    let mut positions = vec![1, 2];
    println!(
        "once {}",
        address(&ends[asked(&mut positions)]) - address(&ends)
    );
    println!("left {positions:?}");
}

fn parts() {
    let line = line();
    let held = &line;
    let start = address(&line);
    for index in 0..3 {
        println!("ends {}", address(&line.ends[index]) - address(&line.ends));
    }
    println!(
        "fields {} {}",
        address(&held.ends[1]) - address(&line.ends[0]),
        address(&held.start.y) - address(&line.start),
    );
    println!("within {}", address(&line.ends) >= start);
    let row = line.points.as_slice();
    println!(
        "rows {} {} {}",
        address(&line.points[1]) - address(&line.points[0]),
        address(&line.points[1].y) - address(&row[0]),
        address(&row[1].y) - address(&line.points[1]),
    );
    if let Some(point) = line.points.get(1) {
        println!("got {}", address(&point.y) - address(&row[0]));
    }
}

#[expect(
    clippy::useless_vec,
    reason = "the case reads the addresses of a vector's elements, which lie in its buffer"
)]
fn nested() {
    let rows = vec![vec![1u32, 2], vec![3, 4]];
    println!("vectors {}", address(&rows[1][1]) - address(&rows[1][0]));
    let grid = vec![[1u32, 2], [3, 4]];
    for index in 0..2 {
        println!("arrays {}", address(&grid[1][index]) - address(&grid[0]));
    }
    let boxed: Box<[u32]> = vec![1u32, 2].into();
    println!("boxed {}", address(&boxed[1]) - address(&boxed[0]));
    let map = BTreeMap::from([(1u8, vec![1u32, 2])]);
    println!("mapped {}", address(&map[&1][1]) - address(&map[&1][0]));
    let points = HashMap::from([(1u8, Point { x: 1, y: 2 })]);
    println!("value {}", address(&points[&1].y) - address(&points[&1]));
    let queue = VecDeque::from([Point { x: 1, y: 2 }, Point { x: 3, y: 4 }]);
    println!("queued {}", address(&queue[1].y) - address(&queue[0]));
}

fn changed() {
    let mut ends = [1u32, 2, 3];
    let mut points = [Point { x: 1, y: 2 }, Point { x: 3, y: 4 }];
    let (ends_at, points_at) = (address(&ends), address(&points));
    for index in 0..2 {
        let end = &mut ends[index];
        *end += 1;
        println!("end {}", address(end) - ends_at);
        let y = &mut points[index].y;
        *y *= 2;
        println!("y {}", address(y) - points_at);
    }
    println!("{ends:?} {points:?}");
    let mut listed = line().points;
    let listed_at = address(&listed[0]);
    let y = &mut listed[1].y;
    *y += 1;
    println!("listed {}", address(y) - listed_at);
    let last = &mut listed.as_mut_slice()[1];
    last.x = 0;
    println!("last {} {listed:?}", address(&listed[1]) - listed_at);
}

fn raw() {
    let ends = [1u32, 2, 3];
    let points = [Point { x: 1, y: 2 }, Point { x: 3, y: 4 }];
    for index in 0..2 {
        println!(
            "raw {} {}",
            (&raw const ends[index]).addr() - (&raw const ends).addr(),
            (&raw const points[index].y).addr() - (&raw const points).addr(),
        );
    }
}

/// A range of an array is a window of where the array lies, one made where it is indexed too, and
/// one only formatted or handed on by its value has no address anything reads.
fn ranges() {
    let ends = [1u32, 2, 3];
    println!(
        "ranges {} {} {}",
        address(&ends[1..]) - address(&ends),
        address(&ends[..]) - address(&ends),
        address(&ends[1..][1..]) - address(&ends),
    );
    let texts: Vec<String> = made(&[String::from("made")][..]);
    let bytes: Vec<u8> = made(&b"bytes"[..]);
    println!(
        "{texts:?} {bytes:?} {:?} {:?}",
        &b"abc"[1..],
        &[4u32, 5][..]
    );
    let mut grid = [[1u32, 2], [3, 4]];
    let grid_at = address(&grid);
    for index in 0..2 {
        let row = &mut grid[index][..];
        println!("row {}", address(row) - grid_at);
        grid[index][1 - index] *= 2;
        println!("changed row {}", changed_at(&mut grid[index]) - grid_at);
    }
    let second: &[u32] = &grid[1];
    println!("{grid:?} {}", address(second) - grid_at);
    let pairs = [(1u32, 2u32), (3, 4)];
    println!(
        "rows {} {}",
        address(&grid[1]) - grid_at,
        address(&pairs[1]) - address(&pairs)
    );
    let mut held = [1u32, 2, 3];
    let held_at = address(&held);
    println!("changed {}", changed_at(&mut held[1..]) - held_at);
}

/// Where what `left`, out of a vector of any type, has left starts, and its last element.
fn left_at<Held>(left: &std::vec::IntoIter<Held>) -> (usize, usize) {
    let slice = left.as_slice();
    (address(slice), slice.last().map_or(0, |last| address(last)))
}

fn left() {
    let listed = vec![1u32, 2, 3, 4];
    let listed_at = address(&listed[0]);
    let mut out_of = listed.into_iter();
    let taken = (out_of.next(), out_of.next_back());
    let (starts, ends) = left_at(&out_of);
    println!(
        "left {taken:?} {} {} {} {:?}",
        address(&out_of.as_slice()[0]) - listed_at,
        starts - listed_at,
        ends - listed_at,
        out_of.as_slice()
    );
    let row = [5u32, 6, 7];
    let row_at = address(&row);
    let mut walked = row.iter();
    let first = walked.next();
    println!(
        "walked {first:?} {} {} {:?}",
        address(walked.as_slice()) - row_at,
        address(&walked.as_slice()[1]) - row_at,
        walked.as_slice()
    );
}

pub fn main() {
    arrays();
    ranges();
    parts();
    nested();
    changed();
    raw();
    left();
}

/// An array read past its end by a computed position panics as it does in place.
pub fn panic_case_past_the_end() {
    let ends = [1u32, 2, 3];
    let mut positions = vec![3];
    println!("{}", address(&ends[asked(&mut positions)]) - address(&ends));
}
