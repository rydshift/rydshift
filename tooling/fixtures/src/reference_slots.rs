//! A mutable reference to a mutable reference: what is written through it is the reference, and
//! the value the reference was to stays as it is.

#[derive(Debug)]
struct Counter {
    count: i32,
}
fn advance<'a>(slot: &mut &'a mut Counter, next: &'a mut Counter) {
    *slot = next;
}
struct Cursor<'a> {
    at: &'a mut Counter,
}
#[expect(clippy::never_loop, reason = "a loop left from inside its first turn")]
pub fn main() {
    let mut first = Counter { count: 1 };
    let mut second = Counter { count: 2 };
    {
        let mut held = &mut first;
        advance(&mut held, &mut second);
        held.count += 10;
    }
    println!("{first:?} {second:?}");
    let mut third = Counter { count: 3 };
    {
        let mut cursor = Cursor { at: &mut first };
        let slot = &mut cursor.at;
        *slot = &mut third;
        cursor.at.count += 100;
        advance(&mut cursor.at, &mut second);
        cursor.at.count += 1000;
        let mut fourth = Counter { count: 4 };
        let mut spare = &mut fourth;
        let old = std::mem::replace(&mut spare, cursor.at);
        old.count += 5;
        spare.count += 7;
    }
    println!("{first:?} {second:?} {third:?}");
    let mut one = Counter { count: 1 };
    let mut two = Counter { count: 2 };
    {
        let mut left = &mut one;
        let mut right = &mut two;
        std::mem::swap(&mut left, &mut right);
        left.count = 50;
        std::mem::swap(left, right);
    }
    println!("{one:?} {two:?}");
    let mut list = vec![Counter { count: 1 }, Counter { count: 2 }];
    {
        let mut refs: Vec<&mut Counter> = list.iter_mut().collect();
        refs.swap(0, 1);
        for item in refs.iter_mut() {
            item.count += 1;
        }
        let spare = &mut one;
        for item in refs.iter_mut().take(1) {
            *item = &mut *spare;
            break;
        }
        refs[0].count = 77;
    }
    println!("{list:?} {one:?}");
}
