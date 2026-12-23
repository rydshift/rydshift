//! The addresses of what the methods of traits give and take: of the program's own, called
//! directly, by generic code, by a default method and through a trait object, and of the standard
//! library's that lend a part of what they are called on.

use std::borrow::Borrow;
use std::ops::{Deref, Index, Range};

fn address<T: ?Sized>(place: &T) -> usize {
    std::ptr::from_ref(place).addr()
}

trait Row {
    type Item;
    fn items(&self) -> &[Self::Item];
    fn second(&self) -> &u32;
    fn picked<'row>(&'row self, other: &'row u32) -> &'row u32 {
        if *other > 9 { other } else { self.second() }
    }
    fn far(&self, end: &u32) -> usize {
        address(end) - address(self.second())
    }
    fn held(&self) -> &Option<Self::Item>;
}

struct Four {
    data: [u32; 4],
    last: Option<u32>,
}

impl Row for Four {
    type Item = u32;
    fn items(&self) -> &[u32] {
        &self.data
    }
    fn second(&self) -> &u32 {
        &self.data[1]
    }
    fn held(&self) -> &Option<u32> {
        &self.last
    }
}

struct Listed(Vec<u32>, Option<u32>);

impl Row for Listed {
    type Item = u32;
    fn items(&self) -> &[u32] {
        &self.0
    }
    fn second(&self) -> &u32 {
        &self.0[1]
    }
    fn held(&self) -> &Option<u32> {
        &self.1
    }
}

fn apart<R: Row>(row: &R, index: usize) -> usize {
    address(&row.items()[index..]) - address(row.items())
}

fn same<R: Row>(row: &R) -> bool {
    address(row.held()) == address(row.held()) && address(row.second()) == address(row.second())
}

fn own() {
    let four = Four {
        data: [1, 2, 3, 4],
        last: Some(5),
    };
    let listed = Listed(vec![5, 6, 7], None);
    println!(
        "direct {} {}",
        address(&four.items()[2]) - address(four.second()),
        address(&listed.items()[2]) - address(listed.second())
    );
    println!(
        "far {} {}",
        four.far(&four.data[3]),
        listed.far(&listed.0[2])
    );
    println!(
        "generic {} {} {} {}",
        apart(&four, 1),
        apart(&listed, 2),
        same(&four),
        same(&listed)
    );
    let other = 12;
    println!(
        "picked {} {}",
        address(four.picked(&other)) == address(&other),
        address(four.picked(&3)) == address(&four.data[1])
    );
    let rows: [&dyn Row<Item = u32>; 2] = [&four, &listed];
    for row in rows {
        println!(
            "object {} {:?}",
            address(&row.items()[1]) - address(row.second()),
            row.held()
        );
    }
}

struct Tiny {
    data: [u32; 4],
}

impl Index<Range<usize>> for Tiny {
    type Output = [u32];
    fn index(&self, index: Range<usize>) -> &[u32] {
        &self.data[index]
    }
}

impl Index<usize> for Tiny {
    type Output = u32;
    fn index(&self, index: usize) -> &u32 {
        &self.data[index]
    }
}

impl AsRef<u32> for Tiny {
    fn as_ref(&self) -> &u32 {
        &self.data[3]
    }
}

impl Borrow<u32> for Tiny {
    fn borrow(&self) -> &u32 {
        &self.data[2]
    }
}

struct Twice {
    held: Vec<u32>,
}

impl Deref for Twice {
    type Target = [u32];
    fn deref(&self) -> &[u32] {
        &self.held
    }
}

struct Counted(u32);

impl Deref for Counted {
    type Target = u32;
    fn deref(&self) -> &u32 {
        &self.0
    }
}

/// What the standard library reads of a part it is lent.
fn read<C: Index<usize, Output = u32> + AsRef<u32>>(container: &C) -> u32 {
    container[1] + *container.as_ref()
}

fn standard() {
    let tiny = Tiny { data: [3, 1, 4, 1] };
    let start = address(&tiny[0]);
    let lent: &u32 = tiny.as_ref();
    let borrowed: &u32 = tiny.borrow();
    println!(
        "indexed {} {} {} {}",
        address(&tiny[1..3]) - address(&tiny[0..3]),
        address(&tiny[2]) - start,
        address(lent) - start,
        address(borrowed) - start,
    );
    println!("read {} {:?} {}", read(&tiny), &tiny[1..4], tiny[3]);
    let twice = Twice {
        held: vec![1, 2, 3],
    };
    println!(
        "dereferenced {} {:?} {}",
        address(&twice[1..]) - address(&*twice),
        &*twice,
        twice.len()
    );
    let counted = Counted(7);
    println!(
        "counted {} {}",
        address(&*counted) == address(&counted.0),
        *counted
    );
}

pub fn main() {
    own();
    standard();
}
