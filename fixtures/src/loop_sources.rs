//! `for` loops over a slice a `&mut` lends, a boxed slice, a boxed iterator of the standard
//! library's, and iterators of the crate's reached through `&mut`s and boxes of them.

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0)
    }
}

fn bounded<I: Iterator<Item = u32>>(mut iterator: I) -> Option<u32> {
    for item in &mut iterator {
        if item == 2 {
            break;
        }
        println!("bounded {item}");
    }
    iterator.next()
}

fn twice_borrowed<I: Iterator<Item = u32>>(iterator: &mut I) {
    let mut borrowed = iterator;
    for item in &mut borrowed {
        println!("twice borrowed {item}");
    }
}

pub fn main() {
    let mut values = [1, 2, 3];
    let window: &mut [i32] = &mut values[1..];
    for value in window {
        *value *= 10;
    }
    println!("{values:?}");
    let boxed_slice: Box<[i32]> = vec![4, 5].into_boxed_slice();
    for value in &boxed_slice {
        println!("borrowed boxed {value}");
    }
    let mut boxed_slice = boxed_slice;
    let viewed: &mut [i32] = boxed_slice.as_mut();
    viewed[0] = 40;
    for value in boxed_slice {
        println!("boxed {value}");
    }
    let boxed: Box<dyn Iterator<Item = i32>> = Box::new([6, 7].into_iter().map(|value| value + 1));
    for value in boxed {
        println!("boxed iterator {value}");
    }
    println!("{:?}", bounded(Countdown(4)));
    let mut countdown = Countdown(3);
    twice_borrowed(&mut countdown);
    for item in Box::new(Countdown(2)) {
        println!("boxed countdown {item}");
    }
    let mut held = Box::new(Countdown(3));
    for item in &mut held {
        if item == 1 {
            break;
        }
        println!("borrowed box {item}");
    }
    println!("left {:?}", held.next());
}
