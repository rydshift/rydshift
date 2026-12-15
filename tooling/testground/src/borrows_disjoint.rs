//! Covers: fixtures::disjoint_borrows.
//! Several borrows of one collection at a time: `slice::IterMut::into_slice`, what a walk has not
//! reached, lent for as long as the slice was; and `HashMap::get_disjoint_mut`, a borrow of each
//! key's value, which panics where two keys name one entry.

use std::collections::HashMap;

struct Account {
    owner: String,
    balance: i64,
}

fn moved(accounts: &mut HashMap<String, Account>, from: &str, to: &str, amount: i64) -> bool {
    let [Some(giver), Some(taker)] = accounts.get_disjoint_mut([from, to]) else {
        return false;
    };
    giver.balance -= amount;
    taker.balance += amount;
    println!("{} pays {}", giver.owner, taker.owner);
    true
}

fn rest<Item>(slice: &mut [Item], skipped: usize) -> &mut [Item] {
    let mut walked = slice.iter_mut();
    for _ in 0..skipped {
        walked.next();
    }
    walked.into_slice()
}

pub fn main() {
    let mut numbers = [1, 2, 3, 4, 5];
    let tail = rest(&mut numbers, 2);
    tail[0] = 30;
    tail.reverse();
    println!("{tail:?}");
    println!("{numbers:?}");
    let mut both = numbers.iter_mut();
    both.next_back();
    if let Some(first) = both.next() {
        *first = 100;
    }
    both.into_slice().fill(0);
    println!("{numbers:?}");
    let mut words = vec!["a".to_owned(), "b".to_owned()];
    rest(&mut words, 1)[0].push('!');
    println!("{words:?} {}", rest(&mut words, 5).len());

    let mut accounts = HashMap::new();
    for (name, balance) in [("ada", 10), ("bo", 20), ("cy", 30)] {
        accounts.insert(
            name.to_owned(),
            Account {
                owner: name.to_uppercase(),
                balance,
            },
        );
    }
    println!("{}", moved(&mut accounts, "cy", "ada", 7));
    println!("{}", moved(&mut accounts, "cy", "nobody", 7));
    println!("{} {}", accounts["ada"].balance, accounts["cy"].balance);

    let mut counts = HashMap::from([(1, 1_u8), (2, 2), (3, 3)]);
    for count in counts.get_disjoint_mut([&3, &4, &1]).into_iter().flatten() {
        *count *= 2;
    }
    let none: [Option<&mut u8>; 0] = counts.get_disjoint_mut::<i32, 0>([]);
    println!("{} {} {}", none.len(), counts[&1], counts[&3]);
    // SAFETY: the keys differ.
    let [one, two] = unsafe { counts.get_disjoint_unchecked_mut([&1, &2]) };
    println!("{one:?} {two:?}");
}

pub fn panic_case_same_key() {
    let mut counts = HashMap::from([("a", 1), ("b", 2)]);
    let found = counts.get_disjoint_mut(["a", "b", "a"]);
    println!("{}", found.len());
}
