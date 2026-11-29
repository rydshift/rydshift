//! Wide integers the runtime holds as bigints crossing into a program that holds numbers.

pub fn main() {
    let mut keyed = vec![3u64, 1, 2];
    keyed.sort_by_key(|value| *value * 1_000_000_000);
    println!("{keyed:?}");

    let first = [1u64, 2].into_iter();
    let second = [10u64, 20].into_iter();
    let third = [100u64, 200].into_iter();
    let fourth = [1_000u64, 2_000].into_iter();
    let zipped: Vec<_> = first.zip(second).zip(third).zip(fourth).collect();
    println!("{zipped:?}");
}
