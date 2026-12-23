//! Pointers at the elements of slices, arrays and vectors made by `as_ptr` and `as_mut_ptr`: read
//! through, written through, and read again after the vector changes what it holds there.

#[derive(Clone, Copy, Debug)]
struct Reading {
    level: i32,
}

fn first_level(readings: &[Reading]) -> i32 {
    let pointer = readings.as_ptr();
    unsafe { (*pointer).level }
}

fn raise_first(readings: &mut [Reading], by: i32) {
    let pointer = readings.as_mut_ptr();
    unsafe { (*pointer).level += by };
}

#[expect(
    useless_ptr_null_checks,
    reason = "the case holds that an empty vector's `as_ptr` is not null, which rustc knows"
)]
pub fn main() {
    let mut held = vec![Reading { level: 3 }, Reading { level: 5 }];
    println!("shared {}", first_level(&held));
    raise_first(&mut held, 4);
    println!("raised {held:?}");
    let pointer = held.as_mut_ptr();
    unsafe { *pointer = Reading { level: 11 } };
    let read = held.as_ptr();
    println!("vector {} {:?}", unsafe { (*read).level }, held.first());
    let row = [Reading { level: 7 }, Reading { level: 8 }];
    println!("array {}", unsafe { (*row.as_ptr()).level });
    let tail = &held[1..];
    println!("tail {}", first_level(tail));
    let empty: Vec<Reading> = Vec::new();
    println!("empty {}", empty.as_ptr().is_null());
}
