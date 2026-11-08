//! Covers: fixtures::program_algorithms.
//! Algorithms as programs: run-length coding, a Caesar shift on bytes, palindromes and anagrams
//! over lowercased characters, word wrap; Roman numerals through a nested function, base
//! conversion of a `u128`, a sieve, gcd by tuple assignment, wrapping, checked and modular
//! powers, factorials by `try_fold`; generic bubble, merge and quick sorts and a binary search;
//! and the longest common subsequence and N queens.

use std::cmp::Ordering;
use std::collections::BTreeMap;

fn run_length(text: &str) -> (Vec<(char, usize)>, String) {
    let mut encoded: Vec<(char, usize)> = Vec::new();
    for character in text.chars() {
        if let Some((last, count)) = encoded.last_mut()
            && *last == character
        {
            *count += 1;
            continue;
        }
        encoded.push((character, 1));
    }
    let decoded = encoded
        .iter()
        .flat_map(|(character, count)| std::iter::repeat_n(*character, *count))
        .collect();
    (encoded, decoded)
}

fn caesar(text: &str, amount: u8) -> String {
    text.chars()
        .map(|character| {
            let base = if character.is_ascii_lowercase() {
                b'a'
            } else if character.is_ascii_uppercase() {
                b'A'
            } else {
                return character;
            };
            (base + (character as u8 - base + amount % 26) % 26) as char
        })
        .collect()
}

fn normalized(text: &str) -> Vec<char> {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter(|character| character.is_alphanumeric())
        .collect()
}

fn anagram(left: &str, right: &str) -> (bool, bool) {
    let mut left = normalized(left);
    let palindrome = left.iter().eq(left.iter().rev());
    let mut right = normalized(right);
    left.sort_unstable();
    right.sort_unstable();
    (palindrome, left == right)
}

fn word_wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && current.len() + word.len() + 1 > width {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

const SYMBOLS: [(u32, &str); 13] = [
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

fn to_roman(mut value: u32) -> String {
    let mut result = String::new();
    for (number, symbol) in SYMBOLS {
        while value >= number {
            result.push_str(symbol);
            value -= number;
        }
    }
    result
}

fn from_roman(text: &str) -> Option<u32> {
    fn value(character: char) -> Option<i32> {
        SYMBOLS
            .iter()
            .find(|(_, symbol)| symbol.len() == 1 && symbol.starts_with(character))
            .and_then(|(number, _)| i32::try_from(*number).ok())
    }
    let values: Vec<i32> = text.chars().map(value).collect::<Option<_>>()?;
    let mut total = 0;
    for index in 0..values.len() {
        if values
            .get(index + 1)
            .is_some_and(|next| values[index] < *next)
        {
            total -= values[index];
        } else {
            total += values[index];
        }
    }
    let total = u32::try_from(total).ok()?;
    (to_roman(total) == text).then_some(total)
}

fn convert_base(mut value: u128, base: u32) -> String {
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    assert!((2..=36).contains(&base), "base must be between 2 and 36");
    if value == 0 {
        return "0".to_owned();
    }
    let mut output = Vec::new();
    while value > 0 {
        output.push(DIGITS[(value % u128::from(base)) as usize] as char);
        value /= u128::from(base);
    }
    output.into_iter().rev().collect()
}

fn sieve(limit: usize) -> Vec<usize> {
    let mut prime = vec![true; limit + 1];
    prime[0] = false;
    prime[1] = false;
    let mut candidate = 2;
    while candidate * candidate <= limit {
        if prime[candidate] {
            for multiple in (candidate * candidate..=limit).step_by(candidate) {
                prime[multiple] = false;
            }
        }
        candidate += 1;
    }
    prime
        .into_iter()
        .enumerate()
        .filter_map(|(number, is_prime)| is_prime.then_some(number))
        .collect()
}

fn gcd(mut left: u64, mut right: u64) -> u64 {
    while right != 0 {
        (left, right) = (right, left % right);
    }
    left
}

fn powers(mut base: u64, mut exponent: u32) -> (u64, Option<u64>) {
    let mut wrapped = 1_u64;
    let mut checked = Some(1_u64);
    while exponent > 0 {
        if exponent % 2 == 1 {
            wrapped = wrapped.wrapping_mul(base);
            checked = checked.and_then(|value| value.checked_mul(base));
        }
        exponent /= 2;
        if exponent > 0 {
            checked = checked.filter(|_| base.checked_mul(base).is_some());
            base = base.wrapping_mul(base);
        }
    }
    (wrapped, checked)
}

fn modular_power(mut base: u64, mut exponent: u64, modulus: u64) -> u64 {
    let mut result = 1 % modulus;
    base %= modulus;
    while exponent > 0 {
        if exponent % 2 == 1 {
            result = ((result as u128 * base as u128) % modulus as u128) as u64;
        }
        base = ((base as u128 * base as u128) % modulus as u128) as u64;
        exponent /= 2;
    }
    result
}

fn factorial(number: u32) -> Option<u128> {
    (1..=number).try_fold(1_u128, |total, value| total.checked_mul(u128::from(value)))
}

fn bubble_sort<T: Ord>(values: &mut [T]) {
    for end in (1..values.len()).rev() {
        let mut changed = false;
        for index in 0..end {
            if values[index] > values[index + 1] {
                values.swap(index, index + 1);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
}

fn merge_sort<T: Ord + Clone>(values: &[T]) -> Vec<T> {
    if values.len() < 2 {
        return values.to_vec();
    }
    let (left, right) = (
        merge_sort(&values[..values.len() / 2]),
        merge_sort(&values[values.len() / 2..]),
    );
    let (mut left_index, mut right_index) = (0, 0);
    let mut merged = Vec::with_capacity(values.len());
    while left_index < left.len() && right_index < right.len() {
        if left[left_index] <= right[right_index] {
            merged.push(left[left_index].clone());
            left_index += 1;
        } else {
            merged.push(right[right_index].clone());
            right_index += 1;
        }
    }
    merged.extend_from_slice(&left[left_index..]);
    merged.extend_from_slice(&right[right_index..]);
    merged
}

fn quick_sort<T: Ord>(values: &mut [T]) {
    if values.len() < 2 {
        return;
    }
    let pivot = values.len() - 1;
    let mut boundary = 0;
    for index in 0..pivot {
        if values[index] <= values[pivot] {
            values.swap(index, boundary);
            boundary += 1;
        }
    }
    values.swap(boundary, pivot);
    let (left, right) = values.split_at_mut(boundary);
    quick_sort(left);
    quick_sort(&mut right[1..]);
}

fn binary_search<T: Ord>(values: &[T], target: &T) -> Option<usize> {
    let (mut low, mut high) = (0, values.len());
    while low < high {
        let middle = low + (high - low) / 2;
        match values[middle].cmp(target) {
            Ordering::Less => low = middle + 1,
            Ordering::Greater => high = middle,
            Ordering::Equal => return Some(middle),
        }
    }
    None
}

fn longest_common_subsequence(left: &str, right: &str) -> String {
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();
    let mut lengths = vec![vec![0; right.len() + 1]; left.len() + 1];
    for (left_index, left_character) in left.iter().enumerate() {
        for (right_index, right_character) in right.iter().enumerate() {
            lengths[left_index + 1][right_index + 1] = if left_character == right_character {
                lengths[left_index][right_index] + 1
            } else {
                lengths[left_index][right_index + 1].max(lengths[left_index + 1][right_index])
            };
        }
    }
    let (mut row, mut column) = (left.len(), right.len());
    let mut result = Vec::new();
    while row > 0 && column > 0 {
        if left[row - 1] == right[column - 1] {
            result.push(left[row - 1]);
            row -= 1;
            column -= 1;
        } else if lengths[row - 1][column] >= lengths[row][column - 1] {
            row -= 1;
        } else {
            column -= 1;
        }
    }
    result.into_iter().rev().collect()
}

fn queens(row: usize, size: usize, columns: &mut [bool], diagonals: &mut [bool]) -> usize {
    if row == size {
        return 1;
    }
    let mut total = 0;
    for column in 0..size {
        let (down, up) = (row + column, 3 * size - 2 + row - column);
        if !columns[column] && !diagonals[down] && !diagonals[up] {
            columns[column] = true;
            diagonals[down] = true;
            diagonals[up] = true;
            total += queens(row + 1, size, columns, diagonals);
            columns[column] = false;
            diagonals[down] = false;
            diagonals[up] = false;
        }
    }
    total
}

fn algorithms() {
    println!(
        "{:?} {} {:?} {:?}",
        run_length("aaabbccccddéé"),
        caesar("Attack, Zed!", 29),
        anagram("été", "tée"),
        anagram("déjà vu", "vu déjà")
    );
    println!(
        "{:?}",
        word_wrap("Rust programs should state their behavior clearly", 14)
    );
    println!(
        "{:?} {:?}",
        [4, 9, 42, 944, 2024].map(|number| (to_roman(number), from_roman(&to_roman(number)))),
        from_roman("IIV")
    );
    println!(
        "{} {} {:?}",
        convert_base(65_535, 16),
        convert_base(u128::MAX, 36),
        sieve(50)
    );
    println!(
        "{} {} {:?} {:?} {}",
        gcd(1_071, 462),
        21 / gcd(21, 6) * 6,
        powers(10, 19),
        powers(10, 20),
        modular_power(7, 560, 561)
    );
    println!(
        "{:?} {:?} {:?}",
        powers(u64::MAX, 3),
        factorial(34),
        factorial(35)
    );
    let input = [9, 1, 5, 3, 7, 3, -2, 8];
    let mut bubble = input;
    bubble_sort(&mut bubble);
    let mut quick = input;
    quick_sort(&mut quick);
    let mut words = ["pear", "apple", "fig", "banana"];
    bubble_sort(&mut words);
    println!(
        "{bubble:?} {:?} {quick:?} {words:?} {:?} {:?}",
        merge_sort(&input),
        binary_search(&bubble, &7),
        binary_search(&bubble, &6)
    );
    let counts: BTreeMap<usize, usize> = [1, 4, 6, 8]
        .into_iter()
        .map(|size| {
            (
                size,
                queens(0, size, &mut vec![false; size], &mut vec![false; size * 4]),
            )
        })
        .collect();
    println!(
        "{} {counts:?}",
        longest_common_subsequence("XMJYAUZ", "MZJAWXU")
    );
}

pub fn main() {
    algorithms();
}

pub fn panic_case_invalid_base() {
    println!("{}", convert_base(7, 1));
}
