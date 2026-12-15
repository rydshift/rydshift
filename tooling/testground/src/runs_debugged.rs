//! Covers: fixtures::mutable_runs_debug.
//! `Debug` of a slice's mutable runs, each kind of them before it is stepped, part way through
//! from either end, at its end and past it: the pointer to what is left, what is left over, the
//! size and the marker. Addresses are written as how far they are from the slice's own, as no
//! address is printed.

use std::fmt::Debug;

/// The addresses `text` writes after `addr: 0x`.
fn addresses(text: &str) -> Vec<usize> {
    text.split("addr: 0x")
        .skip(1)
        .filter_map(|part| {
            let digits = part
                .split(|digit: char| !digit.is_ascii_hexdigit())
                .next()?;
            usize::from_str_radix(digits, 16).ok()
        })
        .collect()
}

/// `runs` as its `Debug` writes it, its address as the bytes past `base`, and where it is not in
/// the slice, as itself.
fn written(runs: &impl Debug, base: usize) -> String {
    let text = format!("{runs:?}");
    let Some(address) = addresses(&text).first().copied() else {
        return text;
    };
    let shown = match address.checked_sub(base) {
        Some(past) => format!("base+{past}"),
        None => format!("{address:#x}"),
    };
    text.replace(&format!("{address:#x}"), &shown)
}

fn base(runs: &impl Debug) -> usize {
    addresses(&format!("{runs:?}"))
        .first()
        .copied()
        .unwrap_or_default()
}

#[expect(
    clippy::iter_nth_zero,
    reason = "`nth` steps the runs by another path than `next`"
)]
fn forward(values: &mut [u32]) {
    let mut runs = values.chunks_mut(2);
    let start = base(&runs);
    println!("{}", written(&runs, start));
    runs.next();
    println!("{}", written(&runs, start));
    runs.next_back();
    println!("{}", written(&runs, start));
    println!("{:?} {}", runs.nth(0), written(&runs, start));
    println!("{:?} {}", runs.next(), written(&runs, start));
    println!("{:?} {}", runs.nth(3), written(&runs, start));
}

#[expect(
    clippy::chunks_exact_to_as_chunks,
    reason = "the runs of `chunks_exact_mut` are what is shown"
)]
fn exact(values: &mut [u32]) {
    let mut runs = values.chunks_exact_mut(2);
    let start = base(&runs);
    println!("{}", written(&runs, start));
    runs.next();
    runs.next_back();
    println!("{}", written(&runs, start));
    println!("{:?}", runs.into_remainder());
}

fn backward(values: &mut [u32]) {
    let start = base(&values.chunks_mut(1));
    let mut runs = values.rchunks_mut(2);
    println!("{}", written(&runs, start));
    runs.next();
    println!("{}", written(&runs, start));
    runs.next_back();
    println!("{}", written(&runs, start));
    println!(
        "{:?} {}",
        runs.last().map(|run| run.len()),
        start == base(&values.chunks_mut(3))
    );
    let mut runs = values.rchunks_exact_mut(2);
    println!("{}", written(&runs, start));
    runs.next();
    println!("{}", written(&runs, start));
}

fn named<T: Debug>(values: &mut [T]) {
    let runs = values.chunks_mut(4);
    println!("{}", written(&runs, base(&runs)));
}

pub fn main() {
    let mut values = vec![1, 2, 3, 4, 5];
    forward(&mut values);
    exact(&mut values);
    backward(&mut values);
    let start = base(&values.chunks_mut(5));
    println!("{}", base(&values[2..].chunks_mut(5)) - start);
    println!("{:#?}", values[..0].chunks_mut(5).len());
    let mut texts = ["a".to_owned(), "b".to_owned()];
    named(&mut texts);
    named::<Option<u8>>(&mut []);
    let mut array = [1u8, 2, 3];
    let pretty = format!("{:#?}", array.chunks_mut(2));
    println!("{}", pretty.lines().count());
}
