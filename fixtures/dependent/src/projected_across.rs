//! A dependency's type whose fields name a projection of its parameter, named here at concrete
//! types and in generic code: the type is the dependency's, at what this crate normalizes the
//! projection to.

use fixtures_dependency_base::Peeking;

/// The items of `items` each paired with whether another follows, looking ahead through the
/// dependency's `Peeking`.
fn with_more<I: Iterator>(items: I) -> Vec<(I::Item, bool)> {
    let mut peeking = Peeking::new(items);
    let mut paired = Vec::new();
    while let Some(item) = peeking.next() {
        let more = peeking.peek().is_some();
        paired.push((item, more));
    }
    paired
}

pub fn main() {
    let mut peeking = Peeking::new(vec![String::from("a"), String::from("b")].into_iter());
    println!("{:?}", peeking.peek());
    println!("{:?}", peeking.next());
    println!("{:?}", peeking.collect::<Vec<String>>());
    println!("{:?}", with_more([1u8, 2, 3].into_iter()));
    println!("{:?}", with_more("xy".chars()));
}
