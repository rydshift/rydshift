//! Covers: fixtures::array_windows.
//! Windows of a slice as arrays, lent mutably: first and last chunks, the slice as chunks from
//! either end, flattened, and as an array, each write reaching the slice; a slice made an array
//! by `TryFrom`, and an `Rc` of a slice made an `Rc` of an array, which shares its counts.

use std::rc::Rc;

fn windows() {
    let mut values = [1, 2, 3, 4, 5, 6, 7];
    if let Some(first) = values.first_chunk_mut::<2>() {
        first[0] = 10;
    }
    if let Some(last) = values.last_chunk_mut::<2>() {
        last[1] = 70;
    }
    if let Some((head, rest)) = values.split_first_chunk_mut::<1>() {
        head[0] += 1;
        rest[0] += 100;
    }
    if let Some((rest, tail)) = values.split_last_chunk_mut::<1>() {
        tail[0] += 1;
        rest[0] += 1000;
    }
    println!("{values:?}");
    let (chunks, remainder) = values.as_chunks_mut::<3>();
    chunks[1][0] = 0;
    remainder[0] = -1;
    println!("{values:?}");
    let (remainder, chunks) = values.as_rchunks_mut::<3>();
    remainder[0] = -2;
    chunks[0][2] = -3;
    println!("{values:?}");
    let (chunks, remainder) = values.as_chunks::<2>();
    println!("{chunks:?} {remainder:?}");
    let (remainder, chunks) = values.as_rchunks::<4>();
    println!("{remainder:?} {chunks:?}");
    if let Some(array) = values[..4].as_mut_array::<4>() {
        array.reverse();
    }
    println!("{values:?}");
}

fn flattened() {
    let mut grid = [[1, 2], [3, 4], [5, 6]];
    grid.as_flattened_mut()[3] = 40;
    println!("{grid:?} {:?}", grid.as_flattened());
    let mut empty: [[u8; 0]; 3] = [[], [], []];
    println!(
        "{} {}",
        empty.as_flattened().len(),
        empty.as_flattened_mut().len()
    );
}

fn converted() {
    let mut values = vec![1, 2, 3];
    let array: Result<&mut [i32; 3], _> = values.as_mut_slice().try_into();
    if let Ok(array) = array {
        array[1] = 20;
    }
    println!("{values:?}");
    let refused: Result<&mut [i32; 2], _> = values.as_mut_slice().try_into();
    println!("{:?}", refused.map(|array| array.len()));
    let shared: Rc<[u8]> = Rc::from(vec![7_u8, 8, 9]);
    let kept = Rc::clone(&shared);
    let weak = Rc::downgrade(&shared);
    let array: Result<Rc<[u8; 3]>, _> = shared.try_into();
    match array {
        Ok(array) => {
            println!(
                "{array:?} {} {}",
                Rc::strong_count(&array),
                Rc::weak_count(&array)
            );
            drop(kept);
            println!(
                "{} {:?}",
                Rc::strong_count(&array),
                weak.upgrade().map(|slice| slice.len())
            );
        }
        Err(slice) => println!("refused {slice:?}"),
    }
    let other: Rc<[u8]> = Rc::from(vec![1_u8]);
    let refused: Result<Rc<[u8; 2]>, _> = other.try_into();
    println!("{:?}", refused.map(|array| array.len()));
}

pub fn main() {
    windows();
    flattened();
    converted();
}

/// Chunks of `N` elements, whatever `N` the caller names.
fn chunks_of<const N: usize>(values: &[i32]) -> usize {
    values.as_chunks::<N>().0.len()
}

/// Chunks of no elements panic, at the standard library's location.
pub fn panic_case_as_chunks_zero() {
    let values = [1, 2, 3];
    let _ = chunks_of::<0>(&values);
}
