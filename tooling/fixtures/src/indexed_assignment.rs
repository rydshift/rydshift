use std::hint::black_box;

fn store_in_slice(values: &mut [i32], index: usize, value: i32) {
    values[index] = value;
}

pub fn main() {
    let mut values = vec![1, 2, 3];
    values[black_box(0)] = 10;
    values[black_box(2)] = 30;
    values[black_box(1)] += 5;
    println!("vec = {values:?} {}", values.len());

    let mut fixed = [0; 4];
    fixed[black_box(3)] = 7;
    fixed[black_box(0)] -= 2;
    println!("array = {fixed:?}");

    store_in_slice(&mut fixed[1..3], 1, 9);
    store_in_slice(&mut values, 0, 11);
    println!("slice = {fixed:?} {values:?}");

    let mut grid = vec![vec![0u8; 2]; 2];
    grid[black_box(1)][black_box(0)] = 4;
    grid[black_box(0)][black_box(1)] += 2;
    println!("grid = {grid:?}");

    let mut names = vec![String::from("ann"), String::from("bob")];
    names[black_box(1)] = String::from("cy");
    names[black_box(0)].push('e');
    println!("names = {names:?}");
}

pub fn panic_case_vec_store_past_the_end() {
    let mut values = vec![1, 2, 3];
    values[black_box(3)] = 4;
    println!("unreachable {values:?}");
}

pub fn panic_case_vec_compound_store_past_the_end() {
    let mut values = vec![1, 2, 3];
    values[black_box(7)] += 4;
    println!("unreachable {values:?}");
}

pub fn panic_case_array_store_past_the_end() {
    let mut fixed = [0; 4];
    fixed[black_box(4)] = 1;
    println!("unreachable {fixed:?}");
}

pub fn panic_case_slice_store_past_the_end() {
    let mut fixed = [0; 4];
    store_in_slice(&mut fixed[1..3], 2, 9);
    println!("unreachable {fixed:?}");
}

pub fn panic_case_nested_store_past_the_end() {
    let mut grid = vec![vec![0u8; 2]; 2];
    grid[black_box(1)][black_box(2)] = 4;
    println!("unreachable {grid:?}");
}

pub fn panic_case_empty_vec_store() {
    let mut values: Vec<String> = Vec::new();
    values[black_box(0)] = String::from("first");
    println!("unreachable {values:?}");
}
