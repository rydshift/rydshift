//! Where ranges and text generic code reaches through a bound lie, in a crate whose own code names
//! no address of a slice or of text: a range starts where its elements do in the row it is of, and
//! text lies in the buffer of the string that owns it.

use std::borrow::Cow;
use std::ops::{Deref, Index, Range};
use std::ptr;

fn address<Held: ?Sized>(place: &Held) -> usize {
    ptr::from_ref(place).cast::<()>().addr()
}

/// How far `part` of `row` starts from `whole` of it.
fn apart<Row: Index<Range<usize>>>(row: &Row, part: Range<usize>, whole: Range<usize>) -> usize {
    address(&row[part]).wrapping_sub(address(&row[whole]))
}

/// Whether what `holder` dereferences to lies in one place however often it is asked.
fn steady<Holder: Deref>(holder: &Holder) -> bool {
    address(&**holder) == address(holder.deref())
}

pub fn main() {
    println!(
        "ranges {} {}",
        apart(&vec![1u32, 2, 3], 1..2, 0..3),
        apart(&[1u16, 2, 3], 2..3, 0..3)
    );
    let owned: Cow<str> = Cow::Owned(String::from("owned"));
    let string = String::from("string");
    println!("text {} {}", steady(&owned), steady(&string));
}
