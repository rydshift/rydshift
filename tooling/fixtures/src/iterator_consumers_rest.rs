//! The consumers and adapters of an iterator compute what Rust's do, in Rust's order.

/// The largest and smallest of values generic code is handed, copied out and borrowed: the items
/// are what the bounds say, so the comparison is the one the caller hands on.
fn extremes<T: Ord + Copy>(values: &[T]) -> (Option<T>, Option<&T>, Option<T>) {
    (
        values.iter().copied().max(),
        values.iter().min(),
        values.iter().cloned().min(),
    )
}

pub fn main() {
    let values = [3, 1, 4, 1, 5, 9, 2, 6];
    println!(
        "fold {}",
        values.iter().fold(0, |sum, value| sum * 2 + value)
    );
    let checked: Option<u8> = values
        .iter()
        .try_fold(0u8, |sum, value| sum.checked_add(*value as u8 * 20));
    println!("try_fold {checked:?}");
    println!(
        "reduce {:?}",
        values.iter().copied().reduce(|left, right| left.max(right))
    );
    println!(
        "position {:?} rposition {:?}",
        values.iter().position(|value| *value == 1),
        values.iter().rposition(|value| *value == 1)
    );
    println!(
        "find_map {:?}",
        values
            .iter()
            .find_map(|value| (*value > 4).then(|| value * 10))
    );
    println!(
        "max_by_key {:?} min_by {:?}",
        values.iter().max_by_key(|value| *value % 5),
        values
            .iter()
            .min_by(|left, right| (*left % 3).cmp(&(*right % 3)))
    );
    println!(
        "last {:?} nth {:?} count {}",
        values.iter().last(),
        values.iter().filter(|value| **value > 1).nth(3),
        values.iter().filter(|value| **value > 2).count()
    );
    println!("product {}", values.iter().take(4).product::<i32>());
    let mut visited = Vec::new();
    let all = values.iter().all(|value| {
        visited.push(*value);
        *value < 5
    });
    println!("all {all} after {visited:?}");
    let (even, odd): (Vec<i32>, Vec<i32>) = values.iter().partition(|value| *value % 2 == 0);
    println!("partition {even:?} {odd:?}");
    let (left, right): (Vec<i32>, Vec<char>) = values
        .iter()
        .take(3)
        .map(|value| (*value, (b'a' + *value as u8) as char))
        .unzip();
    println!("unzip {left:?} {right:?}");
    let running: Vec<i32> = values
        .iter()
        .scan(0, |total, value| {
            *total += value;
            (*total < 20).then_some(*total)
        })
        .collect();
    println!("scan {running:?}");
    let taken: Vec<&i32> = values.iter().take_while(|value| **value < 5).collect();
    let skipped: Vec<&i32> = values.iter().skip_while(|value| **value < 5).collect();
    println!("take_while {taken:?} skip_while {skipped:?}");
    println!("step_by {:?}", values.iter().step_by(3).collect::<Vec<_>>());
    println!(
        "chain zip {:?}",
        values
            .iter()
            .take(2)
            .chain(values.iter().rev().take(2))
            .zip("wxyz".chars())
            .collect::<Vec<_>>()
    );
    println!(
        "flat_map {:?}",
        (1..4)
            .flat_map(|count| std::iter::repeat_n(count, count))
            .collect::<Vec<_>>()
    );
    println!(
        "flatten {:?}",
        vec![vec![1, 2], vec![], vec![3]]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
    );
    let mut peeking = values.iter().peekable();
    let mut groups = Vec::new();
    while let Some(value) = peeking.next() {
        let mut group = vec![*value];
        while let Some(next) = peeking.next_if(|next| **next > *value) {
            group.push(*next);
        }
        groups.push(group);
    }
    println!("peekable {groups:?}");
    println!(
        "cycle {:?}",
        [1, 2].iter().cycle().take(5).collect::<Vec<_>>()
    );
    println!(
        "min max {:?} {:?}",
        values.iter().min(),
        values.iter().max()
    );
    println!(
        "sum of empty {}",
        Vec::<u64>::new().into_iter().sum::<u64>()
    );
    println!(
        "rev enumerate {:?}",
        values.iter().rev().enumerate().take(2).collect::<Vec<_>>()
    );
    println!(
        "generic {:?} {:?}",
        extremes(&values),
        extremes::<char>(&[])
    );
}
