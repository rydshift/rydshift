// The standard library given and giving 64- and 128-bit integers, which it holds as bigints and
// the program as numbers.

use std::collections::{BTreeMap, HashMap};
use std::ops::Add;
use std::time::Duration;

fn total<T: Add<Output = T> + Copy>(values: &[T], start: T) -> T {
    values.iter().fold(start, |sum, value| sum + *value)
}

fn largest<T: Ord + Copy>(values: &[T]) -> Option<T> {
    values.iter().copied().max()
}

pub fn main() {
    let mut balances: HashMap<u64, i64> = HashMap::new();
    for (account, change) in [(9_000_000_001u64, 50i64), (12, -7), (9_000_000_001, -20)] {
        *balances.entry(account).or_insert(0) += change;
    }
    let mut accounts: Vec<(&u64, &i64)> = balances.iter().collect();
    accounts.sort();
    println!("{accounts:?}");

    let mut ordered: BTreeMap<i64, &str> = BTreeMap::new();
    ordered.insert(-4_000_000_000, "low");
    ordered.insert(4_000_000_000, "high");
    ordered.insert(0, "zero");
    println!("{ordered:?}");
    println!("{:?}", ordered.range(-1..).next());

    let duration = Duration::from_secs(90_061) + Duration::from_millis(1_500);
    println!(
        "{} {} {}",
        duration.as_secs(),
        duration.as_millis(),
        duration.subsec_nanos()
    );
    println!("{:?}", Duration::from_micros(2_500_000_000));

    let wide: u64 = (1..=20u64).sum();
    let product: u64 = (1..=15u64).product();
    println!("{wide} {product}");
    let counted = (0..10u64)
        .filter(|value| value % 3 == 0)
        .map(|value| value * 1_000_000_000)
        .collect::<Vec<u64>>();
    println!("{counted:?}");
    println!("{}", (0..5i128).rev().map(|value| value * -3).sum::<i128>());

    println!(
        "{} {}",
        total(&[1_000_000_000_000u64, 2, 3], 0),
        total(&[-1i64, -2], 10)
    );
    println!("{:?} {:?}", largest(&[3u128, 90, 7]), largest::<i64>(&[]));

    let bits = 1.5f64.to_bits();
    println!("{} {}", bits >> 52, f64::from_bits(bits));
    println!(
        "{}",
        u64::from_str_radix("ff_ff".replace('_', "").as_str(), 16).unwrap_or(0)
    );
    println!("{}", i64::from(-3i8).abs());
}
