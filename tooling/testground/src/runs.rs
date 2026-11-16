//! Covers: fixtures::slice_runs.
//! The runs a slice is split into: chunks from the back, splits by a predicate from either end and
//! by count, inclusive splits, chunks of equal neighbours, first and last chunks as arrays, each
//! changed in place where the slice is lent mutably, and what each iterator writes and clones.

fn chunked() {
    let values = [1, 2, 3, 4, 5, 6, 7];
    println!("{:?}", values.rchunks(3).collect::<Vec<_>>());
    println!("{:?}", values.rchunks_exact(3).collect::<Vec<_>>());
    println!("{:?}", values.rchunks_exact(3).remainder());
    let mut iter = values.rchunks(2);
    let (front, back) = (iter.next(), iter.next_back());
    println!("{front:?} {back:?} {iter:?}");
    let mut changed = values;
    for chunk in changed.rchunks_mut(3) {
        chunk.reverse();
    }
    println!("{changed:?}");
    for chunk in changed.rchunks_exact_mut(2) {
        chunk[0] = 0;
    }
    println!("{changed:?}");
}

fn split() {
    let values = [1, 0, 2, 3, 0, 0, 4];
    let is_zero = |value: &i32| *value == 0;
    println!("{:?}", values.split(is_zero).collect::<Vec<_>>());
    println!("{:?}", values.rsplit(is_zero).collect::<Vec<_>>());
    println!("{:?}", values.splitn(2, is_zero).collect::<Vec<_>>());
    println!("{:?}", values.rsplitn(2, is_zero).collect::<Vec<_>>());
    println!("{:?}", values.split_inclusive(is_zero).collect::<Vec<_>>());
    println!("{:?}", values.split(is_zero).rev().collect::<Vec<_>>());
    let pieces = values.split(is_zero);
    println!("{pieces:?}");
    println!("{:?}", pieces.clone().count());
    let empty: [i32; 0] = [];
    println!(
        "{:?} {:?}",
        empty.split(is_zero).collect::<Vec<_>>(),
        empty.split_inclusive(is_zero).count()
    );
    let mut changed = values;
    for piece in changed.split_mut(is_zero) {
        piece.iter_mut().for_each(|value| *value *= 10);
    }
    println!("{changed:?}");
    for piece in changed.rsplitn_mut(2, |value| *value == 0) {
        if let Some(first) = piece.first_mut() {
            *first += 1;
        }
    }
    println!("{changed:?}");
    for piece in changed.split_inclusive_mut(|value| *value == 0) {
        piece.reverse();
    }
    println!("{changed:?}");
}

fn joined() {
    let values = [1, 1, 2, 3, 3, 3, 1];
    println!(
        "{:?}",
        values
            .chunk_by(|left, right| left == right)
            .collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        values
            .chunk_by(|left, right| left <= right)
            .rev()
            .collect::<Vec<_>>()
    );
    let runs = values.chunk_by(|left, right| left == right);
    println!("{runs:?} {:?}", runs.clone().last());
    let mut changed = values;
    for run in changed.chunk_by_mut(|left, right| left == right) {
        let length = i32::try_from(run.len()).unwrap_or(0);
        run.fill(length);
    }
    println!("{changed:?}");
}

fn arrays() {
    let values = [1, 2, 3, 4, 5];
    println!(
        "{:?} {:?}",
        values.first_chunk::<2>(),
        values.last_chunk::<2>()
    );
    println!("{:?}", values.first_chunk::<6>());
    println!(
        "{:?} {:?}",
        values.split_first_chunk::<2>(),
        values.split_last_chunk::<3>()
    );
    println!(
        "{:?} {:?}",
        values[..3].as_array::<3>(),
        values.as_array::<4>()
    );
}

pub fn main() {
    chunked();
    split();
    joined();
    arrays();
}

/// A chunk size of zero panics.
pub fn panic_case_rchunks_zero() {
    let values = [1, 2];
    let _ = values.rchunks(0);
}

/// So does an exact one.
pub fn panic_case_rchunks_exact_zero() {
    let mut values = [1, 2];
    let _ = values.rchunks_exact_mut(0);
}
