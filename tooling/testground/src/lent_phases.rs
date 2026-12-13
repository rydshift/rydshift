//! An iterator that is an enum of no data, so a value and no object, stepped and replaced through a
//! `&mut` of a type parameter, as a structure, a range and a vector's iterator are.

/// An iterator that is the name of its own phase.
#[derive(Clone, Copy, Debug)]
enum Phase {
    First,
    Second,
    Done,
}

impl Iterator for Phase {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        match self {
            Phase::First => {
                *self = Phase::Second;
                Some(1)
            }
            Phase::Second => {
                *self = Phase::Done;
                Some(2)
            }
            Phase::Done => None,
        }
    }
}

struct Walk<I> {
    items: I,
}

impl<I: Iterator<Item = u32>> Walk<I> {
    fn one(&mut self) -> Option<u32> {
        self.items.next()
    }

    fn relayed(&mut self) -> Option<u32> {
        let mut inner = Walk {
            items: &mut self.items,
        };
        inner.one()
    }

    fn lent(&mut self) -> Option<u32> {
        one(&mut self.items)
    }
}

fn one<I: Iterator<Item = u32>>(items: &mut I) -> Option<u32> {
    items.next()
}

fn replaced<I: Iterator<Item = u32> + Clone>(items: &mut I, with: &I) -> Option<u32> {
    items.next();
    *items = with.clone();
    items.next()
}

#[derive(Clone, Debug)]
struct Pair {
    left: u32,
    right: String,
}

fn set<T: Clone>(slot: &mut T, with: &T) {
    *slot = with.clone();
}

struct Held<T> {
    value: T,
}

impl<T: Clone> Held<T> {
    fn set(&mut self, with: &T) {
        set(&mut self.value, with);
    }
}

pub fn main() {
    let mut walk = Walk {
        items: Phase::First,
    };
    println!("{:?} {:?} {:?}", walk.one(), walk.relayed(), walk.items);
    let mut walk = Walk {
        items: Phase::First,
    };
    println!("{:?} {:?} {:?}", walk.lent(), walk.lent(), walk.items);
    let mut phase = Phase::First;
    println!("{:?} {phase:?}", one(&mut phase));
    println!("{:?} {phase:?}", one(&mut &mut phase));
    println!("{:?} {phase:?}", replaced(&mut phase, &Phase::First));
    let mut range = 0..9;
    println!("{:?} {range:?}", replaced(&mut range, &(4..6)));
    let mut items = vec![1, 2, 3].into_iter();
    let again = items.clone();
    println!("{:?} {items:?}", replaced(&mut items, &again));

    let other = Pair {
        left: 2,
        right: "b".to_string(),
    };
    let mut pair = Pair {
        left: 1,
        right: "a".to_string(),
    };
    set(&mut pair, &other);
    println!("{pair:?} {}", pair.left);
    let mut range = 0..3;
    set(&mut range, &(4..6));
    println!("{range:?}");
    let mut held = Held { value: pair };
    held.set(&other);
    println!("{:?}", held.value.right);
}
