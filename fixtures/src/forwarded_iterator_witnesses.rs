//! `Iterator` of a box and of a `&mut` handed to generic code as a witness: of an iterator of
//! the crate's, of one of the standard library's, of a `Box<dyn Iterator>`, and of a box of a box,
//! each stepped by the impl of what it reaches.

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(self.0)
        }
    }
}

fn total<I: Iterator<Item = u32>>(iterator: I) -> u32 {
    let mut sum = 0;
    for item in iterator {
        sum += item;
    }
    sum
}

fn counted<I: Iterator<Item = u32>>(iterator: I) -> usize {
    iterator.count()
}

fn folded<I: Iterator<Item = u32>>(iterator: I) -> u32 {
    iterator.fold(0, |sum, item| sum * 10 + item)
}

fn back<I: DoubleEndedIterator<Item = u32> + ?Sized>(iterator: &mut I) -> Option<u32> {
    iterator.next_back()
}

fn firsts<I: Iterator<Item = u32>>(mut iterator: I) -> Option<u32> {
    iterator.next()
}

pub fn main() {
    println!("{}", total(Box::new(Countdown(4))));
    println!("{}", total(Box::new(vec![1_u32, 2, 3].into_iter())));
    let object: Box<dyn Iterator<Item = u32>> = Box::new(Countdown(5));
    println!("{}", total(object));
    let mapped: Box<dyn Iterator<Item = u32>> = Box::new((1_u32..4).map(|value| value * 10));
    println!("{:?}", firsts(mapped));
    let mut countdown = Countdown(3);
    println!("{}", total(&mut countdown));
    println!("{:?}", firsts(Box::new(Box::new(Countdown(2)))));
    let mut source = Countdown(5);
    let mut borrowed = &mut source;
    println!("{:?}", borrowed.next());
    println!("{}", folded(&mut borrowed));
    println!("{:?}", source.next());
    let mut other = Countdown(4);
    println!("{}", counted(&mut other));
    println!("{}", counted(Box::new(Countdown(6))));
    let mut concrete = vec![1_u32, 2, 3].into_iter();
    let ends: &mut dyn DoubleEndedIterator<Item = u32> = &mut concrete;
    println!("{:?}", back(ends));
    println!("{:?}", ends.next());
}
