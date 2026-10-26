//! Which items an iterator's adapters read, in what order, through which of its methods, and
//! where they leave it: a `zip` of sides read by position, `eq` of trusted lengths, `max` by
//! `Ord::max`, a range stepped through `by_ref`.

use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Key(i32);

impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
    fn lt(&self, other: &Self) -> bool {
        println!("lt {} {}", self.0, other.0);
        self.0 < other.0
    }
}

impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("cmp {} {}", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

fn shown(value: &i32) -> i32 {
    println!("map {value}");
    *value
}

fn stepped(value: i32) -> i32 {
    println!("step {value}");
    value
}

pub fn main() {
    let left = [1, 2, 3, 4];
    let right = [10, 20];
    let zipped: Vec<(i32, &i32)> = left.iter().map(shown).zip(right.iter()).collect();
    println!("{zipped:?}");
    let mut pairs = left.iter().map(shown).zip(right.iter());
    println!(
        "{:?} {:?} {:?}",
        pairs.next_back(),
        pairs.next(),
        pairs.next()
    );
    let owned: Vec<(i32, i32)> = vec![1, 2, 3]
        .into_iter()
        .map(stepped)
        .zip(vec![7])
        .collect();
    println!("{owned:?}");
    println!("{}", left.iter().map(shown).eq(right.iter().copied()));
    println!("{:?}", [Key(3), Key(1), Key(3)].into_iter().max());
    println!("{:?}", [Key(3), Key(1), Key(1)].into_iter().min());
    println!("{:?}", left.iter().max_by_key(|value| Key(**value % 3)));
    let mut range = 0..=5;
    println!("{:?} {:?}", range.by_ref().find(|value| *value == 5), range);
    let mut source = (0..10).map(stepped);
    let taken: Vec<i32> = source.by_ref().take(2).collect();
    println!("{taken:?} {:?}", source.next());
    println!("{:?}", (0..20).skip(3).step_by(4).collect::<Vec<_>>());
    let mut chain = (0..3).chain(10..13);
    println!(
        "{:?} {:?} {:?}",
        chain.nth(3),
        chain.last(),
        (0..3).chain(5..9).count()
    );
    let nested = [vec![1, 2], vec![], vec![3]];
    let flat: Vec<i32> = nested.iter().flatten().copied().collect();
    println!("{flat:?} {:?}", nested.iter().flatten().size_hint());
    let options = [Some(1), None, Some(3)];
    println!(
        "{:?} {:?}",
        options.iter().flatten().size_hint(),
        options.iter().flatten().count()
    );
    let mut peek = [1, 2, 3].iter().peekable();
    println!("{:?}", peek.peek());
    println!("{:?}", peek.next_if(|value| **value == 1));
    println!("{:?}", peek.next_back());
    println!(
        "{:?}",
        (1..=4)
            .rev()
            .enumerate()
            .map(|(index, value)| index as i32 * value)
            .sum::<i32>()
    );
    println!("{:?}", (1..6).fold(0u64, |total, value| total * 10 + value));
    let mut squares = (1..100).map(|value: u64| value * value);
    println!(
        "{:?} {:?}",
        squares.position(|value| value > 50),
        squares.next()
    );
    println!("{:?}", std::iter::repeat_n(4, 3).rev().collect::<Vec<_>>());
    println!(
        "{:?}",
        "a,b,,c"
            .chars()
            .filter(|character| *character != ',')
            .rev()
            .collect::<String>()
    );
}
