use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Fib {
    current: u64,
    next: u64,
}

impl Fib {
    fn new() -> Self {
        Self {
            current: 0,
            next: 1,
        }
    }
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let value = self.current;
        self.current = self.next;
        self.next = value.checked_add(self.next)?;
        Some(value)
    }
}

#[derive(Debug, Clone)]
struct Reading {
    station: &'static str,
    values: Vec<i32>,
}

fn grouped_totals(readings: &[Reading]) -> Vec<(&str, (i32, usize))> {
    let groups = readings.iter().fold(
        HashMap::<&str, (i32, usize)>::new(),
        |mut groups, reading| {
            let entry = groups.entry(reading.station).or_default();
            entry.0 += reading.values.iter().sum::<i32>();
            entry.1 += reading.values.len();
            groups
        },
    );
    let mut sorted: Vec<_> = groups.into_iter().collect();
    sorted.sort_by_key(|(station, _)| *station);
    sorted
}

fn parse_all(fields: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError> {
    fields.iter().map(|field| field.parse::<i32>()).collect()
}

fn tokenize(expression: &str) -> Vec<String> {
    let mut characters = expression.chars().peekable();
    let mut tokens = Vec::new();
    while let Some(ch) = characters.next() {
        if ch.is_whitespace() {
            continue;
        }
        if ch.is_ascii_digit() {
            let mut number = String::from(ch);
            while characters.peek().is_some_and(char::is_ascii_digit) {
                number.push(characters.next().expect("peeked digit is available"));
            }
            tokens.push(number);
        } else {
            tokens.push(ch.to_string());
        }
    }
    tokens
}

fn rolling_averages(values: &[i32], window_size: usize) -> Vec<f64> {
    values
        .windows(window_size)
        .map(|window| f64::from(window.iter().sum::<i32>()) / window.len() as f64)
        .collect()
}

fn count_initials<'a>(names: impl Iterator<Item = &'a str>) -> Vec<(char, usize)> {
    let counts = names.filter_map(|name| name.chars().next()).fold(
        HashMap::<char, usize>::new(),
        |mut counts, initial| {
            *counts.entry(initial).or_default() += 1;
            counts
        },
    );
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by_key(|&(initial, _)| initial);
    sorted
}

fn adjacent_pairs<T: Copy>(values: &[T]) -> Vec<(T, T)> {
    values
        .iter()
        .copied()
        .zip(values.iter().copied().skip(1))
        .collect()
}

pub fn main() {
    let first_twelve: Vec<u64> = Fib::new().take(12).collect();
    println!("fibonacci {first_twelve:?}");
    println!(
        "after 20 {:?}",
        Fib::new()
            .skip_while(|value| *value < 20)
            .take(6)
            .collect::<Vec<_>>()
    );

    let labels = ['a', 'b', 'c', 'd', 'e'];
    let paired: Vec<(char, u64)> = labels.into_iter().zip(Fib::new().skip(3)).collect();
    println!("zipped {paired:?}");
    let chained: Vec<i32> = (1..=3).chain([10, 20]).chain(30..=31).collect();
    println!("chained {chained:?}");

    let readings = vec![
        Reading {
            station: "north",
            values: vec![12, 14, 13],
        },
        Reading {
            station: "south",
            values: vec![20, 21],
        },
        Reading {
            station: "north",
            values: vec![15, 16],
        },
        Reading {
            station: "west",
            values: vec![9],
        },
    ];
    let flattened: Vec<(&str, i32)> = readings
        .iter()
        .flat_map(|reading| {
            reading
                .values
                .iter()
                .map(move |value| (reading.station, *value))
        })
        .collect();
    println!("flat {flattened:?}");
    println!("grouped {:?}", grouped_totals(&readings));

    let running: Vec<i32> = [3, -1, 4, 2, -5]
        .into_iter()
        .scan(0, |total, value| {
            *total += value;
            Some(*total)
        })
        .collect();
    println!("running {running:?}");

    let changes: Vec<i32> = first_twelve
        .windows(2)
        .map(|window| (window[1] - window[0]) as i32)
        .collect();
    println!("windows {changes:?}");
    println!("tokens {:?}", tokenize("12 + 305*(7-2)"));

    let lookup: HashMap<&str, usize> = ["red", "green", "blue"]
        .into_iter()
        .enumerate()
        .map(|(index, color)| (color, index + 1))
        .collect();
    let mut lookup_rows: Vec<_> = lookup.into_iter().collect();
    lookup_rows.sort_by_key(|(color, _)| *color);
    println!("map {lookup_rows:?}");

    let banner: String = ['R', 'u', 's', 't']
        .into_iter()
        .chain(" → TS".chars())
        .collect();
    println!("string {banner:?}");
    println!("parse good {:?}", parse_all(&["12", "-3", "40"]));
    println!("parse bad {:?}", parse_all(&["12", "no", "40"]));

    let evens_squared: Vec<i32> = (0..20)
        .filter(|value| value % 2 == 0)
        .map(|value| value * value)
        .take_while(|value| *value < 200)
        .collect();
    println!("pipeline {evens_squared:?}");

    let temperatures = [10, 12, 15, 11, 18, 20, 19];
    println!("rolling {:.2?}", rolling_averages(&temperatures, 3));
    println!("pairs {:?}", adjacent_pairs(&temperatures));
    println!(
        "initial groups {:?}",
        count_initials(["alice", "amy", "bob", "bianca", "cora"].into_iter())
    );

    let pages: Vec<Vec<i32>> = (1..=3)
        .map(|page| (1..=4).map(move |row| page * 10 + row).collect())
        .collect();
    let selected: Vec<i32> = pages
        .iter()
        .flatten()
        .copied()
        .filter(|value| value % 2 == 0)
        .collect();
    println!("nested pages {pages:?} selected {selected:?}");

    let alternating: Vec<i32> = [1, 3, 5]
        .into_iter()
        .zip([2, 4, 6])
        .flat_map(|(odd, even)| [odd, even])
        .collect();
    println!("alternating {alternating:?}");
}
