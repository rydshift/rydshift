//! `bounds = "unchecked"`, set for the module by its table: indexing, `unwrap` and `expect` on
//! the author's word. Every index here is in range and every value there, so the program is
//! the one Rust runs; the item that sets `checked` back panics where Rust does.

/// Scales a slice in place, element by element, through a view of part of an array too.
fn scaled(values: &mut [u32], factor: u32) -> u32 {
    let mut total = 0;
    let mut index = 0;
    while index < values.len() {
        values[index] *= factor;
        total += values[index];
        index += 1;
    }
    total
}

/// The element at `index` of an array, a vector and a slice, read as values and as places.
fn picked(index: usize) -> (u32, u32, u32, usize) {
    let array = [3_u32, 5, 7, 11];
    let mut nested = [vec![1_u32, 2], vec![3, 4, 5]];
    nested[1][2] += 10;
    nested[index].push(6);
    let slice: &[u32] = &array[1..];
    (
        array[index],
        nested[1][2],
        slice[index],
        nested[index].len(),
    )
}

/// Takes a payload out of an option and a result, nested ones too, and an error out of a
/// result. The message of each `expect` is evaluated whether its value is there or not, which
/// the count of messages asked for shows.
fn unwrapped(
    nested: Option<Option<u32>>,
    present: Option<u32>,
    parsed: Result<u32, String>,
    failed: Result<u32, String>,
) -> (u32, u32, String, String, u32, u32) {
    let mut asked = 0;
    let unwrapped = (
        nested.unwrap().expect({
            asked += 1;
            "the inner option is there"
        }),
        present.unwrap(),
        failed.clone().unwrap_err(),
        failed.expect_err({
            asked += 1;
            "the error is there"
        }),
        parsed.expect({
            asked += 1;
            "the parse is there"
        }),
    );
    (
        unwrapped.0,
        unwrapped.1,
        unwrapped.2,
        unwrapped.3,
        unwrapped.4,
        asked,
    )
}

/// Indexes with the checks Rust makes, which its own attribute sets back.
#[cfg_attr(rydshift, rydshift_tool::translate(bounds = "checked"))]
fn checked_again(values: &[u32], index: usize) -> u32 {
    values[index]
}

pub fn main() {
    let mut values = [1_u32, 2, 3, 4, 5];
    println!("{}", scaled(&mut values, 2));
    println!("{}", scaled(&mut values[1..4], 3));
    println!("{values:?}");
    println!("{:?}", picked(1));
    println!(
        "{:?}",
        unwrapped(Some(Some(4)), Some(9), Ok(12), Err("no number".to_owned()))
    );
    println!("{}", checked_again(&values, 4));
}

pub fn panic_case_checked_again() {
    let values = [1_u32, 2, 3];
    println!("{}", checked_again(&values, std::hint::black_box(3)));
}
