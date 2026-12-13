//! Mutable references a generic function makes to what its type parameter stands for, held in the
//! fields of structs and variants, and read, matched and written through by code that names the
//! type: a struct, a number, an array, a vector and a string.

#[derive(Debug, Clone, PartialEq)]
struct Counter {
    count: i32,
}

struct Slot<'a, Value>(&'a mut Value);
struct Named<'a, Value> {
    place: &'a mut Value,
    also: Option<&'a mut Value>,
}
enum Either<'a, Value> {
    Place(&'a mut Value),
    Both(&'a mut Value, &'a mut Value),
}

fn slot_of<Value>(pair: &mut (Value, Value)) -> Slot<'_, Value> {
    Slot(&mut pair.1)
}
fn named_of<Value>(pair: &mut (Value, Value)) -> Named<'_, Value> {
    let (first, second) = pair;
    Named {
        place: first,
        also: Some(second),
    }
}
fn either_of<Value>(pair: &mut (Value, Value), both: bool) -> Either<'_, Value> {
    let (first, second) = pair;
    if both {
        Either::Both(first, second)
    } else {
        Either::Place(second)
    }
}
fn first_of<Value>(items: &mut [Value]) -> Option<&mut Value> {
    items.first_mut()
}

impl Slot<'_, Counter> {
    fn bump(self) -> i32 {
        self.0.count += 1;
        *self.0 = Counter {
            count: self.0.count * 2,
        };
        self.0.count
    }
}
impl Slot<'_, i32> {
    fn bump(self) -> i32 {
        *self.0 += 5;
        *self.0
    }
}
impl<Value: Clone, const N: usize> Slot<'_, [Value; N]> {
    #[expect(
        clippy::unused_enumerate_index,
        reason = "the pairs an enumeration makes of the borrows"
    )]
    fn fill(self, value: &Value) -> usize {
        for (_, place) in self.0[..].iter_mut().enumerate() {
            *place = value.clone();
        }
        self.0[0] = value.clone();
        self.0.len()
    }
}
impl Slot<'_, Vec<u8>> {
    fn push(self) {
        self.0.push(9);
        *self.0 = self.0.iter().rev().copied().collect();
    }
}
impl Slot<'_, String> {
    fn push(self) {
        self.0.push('!');
    }
}

pub fn main() {
    let mut counters = (Counter { count: 1 }, Counter { count: 2 });
    println!("{}", slot_of(&mut counters).bump());
    {
        let Slot(place) = slot_of(&mut counters);
        place.count += 100;
    }
    {
        let named = named_of(&mut counters);
        named.place.count -= 7;
        if let Some(also) = named.also {
            also.count = -also.count;
        }
    }
    match either_of(&mut counters, false) {
        Either::Place(place) => place.count += 1,
        Either::Both(..) => unreachable!(),
    }
    if let Either::Both(left, right) = either_of(&mut counters, true) {
        std::mem::swap(left, right);
        left.count += 1000;
        *right = Counter { count: 0 };
    }
    println!("{counters:?}");
    let mut numbers = (1, 2);
    println!("{}", slot_of(&mut numbers).bump());
    {
        let Slot(place) = slot_of(&mut numbers);
        *place += 1;
    }
    {
        let named = named_of(&mut numbers);
        *named.place -= 7;
        if let Some(also) = named.also {
            *also = -*also;
        }
    }
    if let Either::Both(left, right) = either_of(&mut numbers, true) {
        std::mem::swap(left, right);
    }
    println!("{numbers:?}");
    let mut arrays = ([0_u8; 3], [1_u8; 3]);
    println!("{}", slot_of(&mut arrays).fill(&4));
    println!("{arrays:?}");
    let mut vectors = (vec![1_u8], vec![2_u8, 3]);
    slot_of(&mut vectors).push();
    {
        let Slot(place) = slot_of(&mut vectors);
        place.push(1);
        place[0] = 77;
    }
    println!("{vectors:?}");
    let mut texts = (String::from("a"), String::from("b"));
    slot_of(&mut texts).push();
    println!("{texts:?}");
    let mut list = [Counter { count: 3 }];
    if let Some(first) = first_of(&mut list) {
        first.count += 1;
        *first = Counter {
            count: first.count * 3,
        };
    }
    println!("{list:?}");
    let mut whole = Counter { count: 5 };
    println!("{}", Slot(&mut whole).bump());
    println!("{whole:?}");
}
