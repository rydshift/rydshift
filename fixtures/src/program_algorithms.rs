use std::collections::BTreeMap;

fn run_length_encode(text: &str) -> Vec<(char, usize)> {
    let mut encoded = Vec::new();
    for character in text.chars() {
        if let Some((last, count)) = encoded.last_mut()
            && *last == character
        {
            *count += 1;
            continue;
        }
        encoded.push((character, 1));
    }
    encoded
}

fn run_length_decode(encoded: &[(char, usize)]) -> String {
    encoded
        .iter()
        .flat_map(|(character, count)| std::iter::repeat_n(*character, *count))
        .collect()
}

fn shift_ascii(character: char, amount: u8) -> char {
    let byte = character as u8;
    let base = if character.is_ascii_lowercase() {
        b'a'
    } else if character.is_ascii_uppercase() {
        b'A'
    } else {
        return character;
    };
    (base + (byte - base + amount) % 26) as char
}

fn caesar(text: &str, amount: u8) -> String {
    text.chars()
        .map(|character| shift_ascii(character, amount % 26))
        .collect()
}

fn vigenere(text: &str, key: &str) -> String {
    let shifts: Vec<_> = key
        .bytes()
        .filter(|byte| byte.is_ascii_alphabetic())
        .map(|byte| byte.to_ascii_lowercase() - b'a')
        .collect();
    let mut key_index = 0;
    text.chars()
        .map(|character| {
            if character.is_ascii_alphabetic() {
                let shifted = shift_ascii(character, shifts[key_index % shifts.len()]);
                key_index += 1;
                shifted
            } else {
                character
            }
        })
        .collect()
}

fn normalized_characters(text: &str) -> Vec<char> {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter(|character| character.is_alphanumeric())
        .collect()
}

fn palindrome(text: &str) -> bool {
    let characters = normalized_characters(text);
    characters.iter().eq(characters.iter().rev())
}

fn anagram(left: &str, right: &str) -> bool {
    let mut left = normalized_characters(left);
    let mut right = normalized_characters(right);
    left.sort_unstable();
    right.sort_unstable();
    left == right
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

fn to_roman(mut value: u32) -> String {
    let symbols = [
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
    let mut result = String::new();
    for (number, symbol) in symbols {
        while value >= number {
            result.push_str(symbol);
            value -= number;
        }
    }
    result
}

fn from_roman(text: &str) -> Option<u32> {
    fn value(character: char) -> Option<u32> {
        match character {
            'I' => Some(1),
            'V' => Some(5),
            'X' => Some(10),
            'L' => Some(50),
            'C' => Some(100),
            'D' => Some(500),
            'M' => Some(1000),
            _ => None,
        }
    }
    let values: Vec<_> = text.chars().map(value).collect::<Option<_>>()?;
    let mut total = 0_i32;
    for index in 0..values.len() {
        if values
            .get(index + 1)
            .is_some_and(|next| values[index] < *next)
        {
            total -= values[index] as i32;
        } else {
            total += values[index] as i32;
        }
    }
    let total = u32::try_from(total).ok()?;
    (to_roman(total) == text).then_some(total)
}

fn convert_base_u64(mut value: u64, base: u32) -> String {
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if value == 0 {
        return "0".to_owned();
    }
    let mut output = Vec::new();
    while value > 0 {
        output.push(DIGITS[(value % u64::from(base)) as usize] as char);
        value /= u64::from(base);
    }
    output.into_iter().rev().collect()
}

fn convert_base_u128(mut value: u128, base: u32) -> String {
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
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
    if let Some(value) = prime.get_mut(0) {
        *value = false;
    }
    if let Some(value) = prime.get_mut(1) {
        *value = false;
    }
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

fn lcm(left: u64, right: u64) -> u64 {
    left / gcd(left, right) * right
}

fn wrapping_power(mut base: u64, mut exponent: u32) -> u64 {
    let mut result = 1_u64;
    while exponent > 0 {
        if exponent % 2 == 1 {
            result = result.wrapping_mul(base);
        }
        base = base.wrapping_mul(base);
        exponent /= 2;
    }
    result
}

fn checked_power(mut base: u64, mut exponent: u32) -> Option<u64> {
    let mut result = 1_u64;
    while exponent > 0 {
        if exponent % 2 == 1 {
            result = result.checked_mul(base)?;
        }
        exponent /= 2;
        if exponent > 0 {
            base = base.checked_mul(base)?;
        }
    }
    Some(result)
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

fn insertion_sort(values: &mut [i32]) {
    for index in 1..values.len() {
        let value = values[index];
        let mut position = index;
        while position > 0 && values[position - 1] > value {
            values[position] = values[position - 1];
            position -= 1;
        }
        values[position] = value;
    }
}

fn merge_sort<T: Ord + Clone>(values: &[T]) -> Vec<T> {
    if values.len() < 2 {
        return values.to_vec();
    }
    let middle = values.len() / 2;
    let left = merge_sort(&values[..middle]);
    let right = merge_sort(&values[middle..]);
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
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
            std::cmp::Ordering::Equal => return Some(middle),
        }
    }
    None
}

fn matrix_multiply(left: [[i32; 3]; 2], right: [[i32; 2]; 3]) -> [[i32; 2]; 2] {
    let mut result = [[0; 2]; 2];
    for row in 0..2 {
        for column in 0..2 {
            result[row][column] = (0..3)
                .map(|index| left[row][index] * right[index][column])
                .sum();
        }
    }
    result
}

fn longest_common_subsequence(left: &str, right: &str) -> String {
    let left: Vec<_> = left.chars().collect();
    let right: Vec<_> = right.chars().collect();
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

fn n_queens(size: usize) -> usize {
    fn place(
        row: usize,
        size: usize,
        columns: &mut [bool],
        down: &mut [bool],
        up: &mut [bool],
    ) -> usize {
        if row == size {
            return 1;
        }
        let mut total = 0;
        for column in 0..size {
            let down_index = row + column;
            let up_index = row + size - 1 - column;
            if !columns[column] && !down[down_index] && !up[up_index] {
                columns[column] = true;
                down[down_index] = true;
                up[up_index] = true;
                total += place(row + 1, size, columns, down, up);
                columns[column] = false;
                down[down_index] = false;
                up[up_index] = false;
            }
        }
        total
    }
    place(
        0,
        size,
        &mut vec![false; size],
        &mut vec![false; size * 2 - 1],
        &mut vec![false; size * 2 - 1],
    )
}

pub fn main() {
    let encoded = run_length_encode("aaabbccccddéé");
    println!("rle {:?} {}", encoded, run_length_decode(&encoded));
    println!(
        "ciphers {} {}",
        caesar("Attack, Zed!", 3),
        vigenere("Attack at dawn!", "LEMON")
    );
    println!(
        "language {} {}",
        palindrome("été"),
        anagram("déjà vu", "vu déjà")
    );
    println!(
        "wrap {:?}",
        word_wrap("Rust programs should state their behavior clearly", 14)
    );

    for number in [4, 9, 42, 944, 2024] {
        let roman = to_roman(number);
        println!("roman {number} {roman} {:?}", from_roman(&roman));
    }
    println!("invalid roman {:?}", from_roman("IIV"));
    println!(
        "bases {} {} {}",
        convert_base_u64(65_535, 16),
        convert_base_u64(123_456_789, 36),
        convert_base_u128(u128::MAX, 16)
    );
    println!("primes {:?}", sieve(50));
    println!("gcd {} lcm {}", gcd(1_071, 462), lcm(21, 6));
    println!(
        "powers {} {:?} {:?} {}",
        wrapping_power(u64::MAX, 3),
        checked_power(10, 19),
        checked_power(10, 20),
        modular_power(7, 560, 561)
    );
    println!("factorials {:?} {:?}", factorial(34), factorial(35));

    let input = [9, 1, 5, 3, 7, 3, -2, 8];
    let mut bubble = input;
    bubble_sort(&mut bubble);
    let mut insertion = input;
    insertion_sort(&mut insertion);
    let merged = merge_sort(&input);
    let mut quick = input;
    quick_sort(&mut quick);
    println!(
        "sorts {:?} {:?} {:?} {:?}",
        bubble, insertion, merged, quick
    );
    let mut words = ["pear", "apple", "fig", "banana"];
    bubble_sort(&mut words);
    println!(
        "generic {:?} search {:?} {:?}",
        words,
        binary_search(&bubble, &7),
        binary_search(&bubble, &6)
    );

    println!(
        "matrix {:?}",
        matrix_multiply([[1, 2, 3], [4, 5, 6]], [[7, 8], [9, 10], [11, 12]])
    );
    println!("lcs {}", longest_common_subsequence("XMJYAUZ", "MZJAWXU"));
    let counts: BTreeMap<_, _> = [1, 4, 5, 6, 7, 8]
        .into_iter()
        .map(|size| (size, n_queens(size)))
        .collect();
    println!("queens {:?}", counts);
}

pub fn panic_case_invalid_base() {
    assert!((2..=36).contains(&1), "base must be between 2 and 36");
}
