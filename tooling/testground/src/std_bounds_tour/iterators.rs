//! `DoubleEndedIterator`, `ExactSizeIterator`, `Sum`, `Product` and `Extend` as bounds, at standard
//! iterators and numbers and at a span and a ledger of the crate's.

fn ends<I: DoubleEndedIterator<Item = i32>>(mut values: I) -> (Option<i32>, Option<i32>) {
    let back = values.next_back();
    (values.next(), back)
}

fn backwards<I: DoubleEndedIterator<Item = i32>>(values: I) -> Vec<i32> {
    values.map(|value| value * 10).rev().collect()
}

fn counted<I: ExactSizeIterator<Item = i32>>(values: I) -> usize {
    values.len()
}

fn find_five<I: DoubleEndedIterator<Item = i32> + ExactSizeIterator>(
    values: &mut I,
) -> Option<i32> {
    values.find(|value| *value == 5)
}

struct Span {
    low: i32,
    high: i32,
}

impl Iterator for Span {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        (self.low < self.high).then(|| {
            self.low += 1;
            self.low - 1
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = usize::try_from(self.high - self.low).unwrap_or(0);
        (left, Some(left))
    }
}

impl DoubleEndedIterator for Span {
    fn next_back(&mut self) -> Option<i32> {
        (self.low < self.high).then(|| {
            self.high -= 1;
            self.high
        })
    }
}

impl ExactSizeIterator for Span {}

fn summed_into<S: std::iter::Sum<i32>>(values: &[i32]) -> S {
    values.iter().copied().sum()
}

fn multiplied<S: std::iter::Product<i32>>(values: Vec<i32>) -> S {
    values.into_iter().product()
}

fn filled<T: Extend<i32>>(mut target: T) -> T {
    target.extend([1, 2]);
    target.extend(vec![3]);
    target
}

#[derive(Debug, Default)]
struct Ledger {
    count: i32,
    total: i32,
}

impl std::iter::Sum<i32> for Ledger {
    fn sum<I: Iterator<Item = i32>>(values: I) -> Self {
        values.fold(Ledger::default(), |ledger, value| Ledger {
            count: ledger.count + 1,
            total: ledger.total + value,
        })
    }
}

impl Extend<i32> for Ledger {
    fn extend<T: IntoIterator<Item = i32>>(&mut self, values: T) {
        for value in values {
            self.count += 1;
            self.total += value;
        }
    }
}

pub(super) fn run() {
    println!(
        "{:?} {:?}",
        ends(vec![1, 2, 3].into_iter()),
        ends(Span { low: 0, high: 3 })
    );
    println!(
        "{:?} {:?}",
        backwards([1, 2].into_iter()),
        backwards(Span { low: 5, high: 8 })
    );
    println!(
        "{} {}",
        counted(vec![1, 2, 3].into_iter()),
        counted(Span { low: 2, high: 9 })
    );
    let mut borrowed = Span { low: 4, high: 7 };
    println!(
        "{:?} {:?} {:?} {}",
        Span { low: 0, high: 3 }
            .map(|value| value + 1)
            .collect::<Vec<_>>(),
        find_five(&mut borrowed),
        borrowed.next(),
        Span { low: 8, high: 12 }.count()
    );
    let summed: Ledger = vec![7, 8].into_iter().sum();
    println!(
        "{} {:?} {} {summed:?}",
        summed_into::<i32>(&[1, 2, 3]),
        summed_into::<Ledger>(&[4, 5]),
        multiplied::<i32>(vec![2, 3, 4])
    );
    let mut taken = Ledger::default();
    taken.extend([10, 20]);
    println!(
        "{:?} {:?} {taken:?}",
        filled(vec![0]),
        filled(Ledger::default())
    );
}
