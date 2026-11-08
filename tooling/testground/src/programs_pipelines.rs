//! Covers: fixtures::program_collections, fixtures::program_iterators,
//! fixtures::program_iterator_arguments.
//! A weather-station program, whose pieces lean on each other: readings tokenized and parsed,
//! grouped by folding into a map, queued, windowed, ranked through a heap, merged k ways, looked
//! up on a grid through let-chains; and a Fibonacci iterator of the crate's and a countdown
//! handed to the standard adapters wherever one can go.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, VecDeque};
use std::num::ParseIntError;

#[derive(Clone, Debug)]
struct Reading {
    station: &'static str,
    values: Vec<i32>,
}

#[derive(Clone, Debug)]
struct Fib {
    current: u64,
    next: u64,
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let value = self.current;
        self.current = self.next;
        self.next = value.checked_add(self.next)?;
        Some(value)
    }
}

fn fib() -> Fib {
    Fib {
        current: 0,
        next: 1,
    }
}

/// Counts down from `left`, and says when it is dropped.
#[derive(Clone)]
struct Countdown {
    left: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.left = self.left.checked_sub(1)?;
        Some(self.left)
    }
}

impl Drop for Countdown {
    fn drop(&mut self) {
        println!("drop countdown at {}", self.left);
    }
}

fn tokenize(expression: &str) -> Vec<String> {
    let mut characters = expression.chars().peekable();
    let mut tokens = Vec::new();
    while let Some(character) = characters.next() {
        if character.is_whitespace() {
            continue;
        }
        let mut token = String::from(character);
        while character.is_ascii_digit() && characters.peek().is_some_and(char::is_ascii_digit) {
            token.extend(characters.next());
        }
        tokens.push(token);
    }
    tokens
}

fn parse_all(fields: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    fields.iter().map(|field| field.parse::<i32>()).collect()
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

fn sliding_sums(values: &[i32], width: usize) -> Vec<i32> {
    let mut window = VecDeque::new();
    let mut sum = 0;
    let mut sums = Vec::new();
    for &value in values {
        window.push_back(value);
        sum += value;
        if window.len() > width {
            sum -= window.pop_front().unwrap_or_default();
        }
        if window.len() == width {
            sums.push(sum);
        }
    }
    sums
}

fn rolling_averages(values: &[i32], width: usize) -> Vec<f64> {
    values
        .windows(width)
        .map(|window| f64::from(window.iter().sum::<i32>()) / window.len() as f64)
        .collect()
}

fn run_queue() -> Vec<&'static str> {
    let mut queue: VecDeque<(&str, u8)> =
        VecDeque::from([("parse", 2), ("render", 1), ("save", 3)]);
    queue.push_front(("boot", 9));
    queue.push_back(("close", 0));
    queue.rotate_left(1);
    let mut done = Vec::new();
    while let Some((name, priority)) = queue.pop_front() {
        done.push(name);
        if priority > 2 {
            queue.push_front(("audit", 1));
        }
    }
    done
}

fn top_k(values: &[i32], count: usize) -> Vec<i32> {
    let mut heap = BinaryHeap::from(values.to_vec());
    (0..count).filter_map(|_| heap.pop()).collect()
}

fn merge_sorted(lists: &[Vec<i32>]) -> Vec<i32> {
    let mut heap: BinaryHeap<Reverse<(i32, usize, usize)>> = lists
        .iter()
        .enumerate()
        .filter_map(|(list, values)| values.first().map(|&value| Reverse((value, list, 0))))
        .collect();
    let mut merged = Vec::new();
    while let Some(Reverse((value, list, index))) = heap.pop() {
        merged.push(value);
        if let Some(&next) = lists[list].get(index + 1) {
            heap.push(Reverse((next, list, index + 1)));
        }
    }
    merged
}

fn neighbors(grid: &[Vec<i32>], row: usize, column: usize) -> Vec<i32> {
    let mut found = Vec::new();
    for (row_delta, column_delta) in [(-1_i32, 0_i32), (0, -1), (0, 1), (1, 0)] {
        let next_row = row as i32 + row_delta;
        let next_column = column as i32 + column_delta;
        if next_row >= 0
            && next_column >= 0
            && let Some(line) = grid.get(next_row as usize)
            && let Some(value) = line.get(next_column as usize)
        {
            found.push(*value);
        }
    }
    found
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

fn chained<J: Iterator<Item = u32>>(other: J) -> Vec<u32> {
    (10..12).chain(other).collect()
}

fn zipped<J: Iterator<Item = u32>>(other: J) -> Vec<(u32, u32)> {
    (10..20).zip(other).collect()
}

fn cycled<I: Iterator<Item = u32> + Clone>(iterator: I) -> Vec<u32> {
    iterator.cycle().take(5).collect()
}

fn stations() {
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
    println!("flat {flattened:?} grouped {:?}", grouped_totals(&readings));
    println!(
        "tokens {:?} {:?} {:?}",
        tokenize("12 + 305*(7-2)"),
        parse_all(&["12", "-3", "40"]),
        parse_all(&["12", "no", "40"])
    );
    let temperatures = [10, 12, 15, 11, 18, 20, 19];
    println!(
        "sliding {:?} rolling {:.2?} pairs {:?}",
        sliding_sums(&temperatures, 3),
        rolling_averages(&temperatures, 3),
        adjacent_pairs(&temperatures)
    );
    println!(
        "queue {:?} top {:?}",
        run_queue(),
        top_k(&[4, 1, 9, 2, 8, 5], 3)
    );
    println!(
        "merge {:?}",
        merge_sorted(&[vec![1, 4, 9], vec![2, 3, 10], vec![0, 7, 8]])
    );
    let grid = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
    println!(
        "neighbors {:?} {:?}",
        neighbors(&grid, 1, 1),
        neighbors(&grid, 0, 0)
    );
    let mut scores = BTreeMap::from([
        ("ada", 91),
        ("ben", 75),
        ("cy", 88),
        ("dia", 95),
        ("eli", 82),
    ]);
    println!(
        "range {:?}",
        scores
            .range("ben"..="dia")
            .map(|(&name, &score)| (name, score))
            .collect::<Vec<_>>()
    );
    let upper = scores.split_off("dia");
    println!("split {scores:?} {upper:?}");
    let mut counts = HashMap::new();
    for word in ["pear", "apple", "pear", "plum", "apple", "pear"] {
        counts
            .entry(word)
            .and_modify(|count| *count += 1)
            .or_insert_with(|| 1);
    }
    let mut grouped: BTreeMap<char, Vec<&str>> = BTreeMap::new();
    for word in ["pear", "apple", "plum", "apricot", "peach"] {
        grouped
            .entry(word.chars().next().unwrap_or_default())
            .or_default()
            .push(word);
    }
    println!(
        "entries {:?} grouped {grouped:?}",
        counts.into_iter().collect::<BTreeMap<_, _>>()
    );
    println!(
        "initials {:?}",
        count_initials(["alice", "amy", "bob", "bianca", "cora"].into_iter())
    );
    let lookup: HashMap<&str, usize> = ["red", "green", "blue"]
        .into_iter()
        .enumerate()
        .map(|(index, color)| (color, index + 1))
        .collect();
    let mut rows: Vec<_> = lookup.into_iter().collect();
    rows.sort_by_key(|(color, _)| *color);
    println!("map {rows:?}");
}

fn sequences() {
    let mut numbers = vec![7, 2, 2, 9, 4, 4, 1, 8, 6];
    numbers.retain(|value| value % 2 == 0);
    numbers.sort_unstable_by(|left, right| right.cmp(left));
    numbers.reverse();
    numbers.dedup_by_key(|value| *value);
    let drained: Vec<_> = numbers.drain(1..3).collect();
    let tail = numbers.split_off(1);
    println!("drain {drained:?} head {numbers:?} tail {tail:?}");
    let mut sequence: Vec<_> = (1..=10).collect();
    sequence.rotate_left(3);
    println!(
        "rotate {sequence:?} {:?} {:?}",
        sequence.chunks(4).collect::<Vec<_>>(),
        sequence.windows(3).take(4).collect::<Vec<_>>()
    );
    sequence.sort_unstable_by(|left, right| right.cmp(left));
    println!(
        "search {:?}",
        sequence.binary_search_by(|probe| probe.cmp(&6).reverse())
    );
    let (letters, values): (Vec<_>, Vec<_>) =
        vec![("a", 1), ("b", 2), ("c", 3)].into_iter().unzip();
    let (small, large): (Vec<_>, Vec<_>) = values.into_iter().partition(|value| *value < 3);
    println!("unzip {letters:?} partition {small:?} {large:?}");
    let first_twelve: Vec<u64> = fib().take(12).collect();
    println!(
        "fibonacci {first_twelve:?} {:?}",
        fib()
            .skip_while(|value| *value < 20)
            .take(6)
            .collect::<Vec<_>>()
    );
    println!(
        "zipped {:?}",
        ['a', 'b', 'c', 'd', 'e']
            .into_iter()
            .zip(fib().skip(3))
            .collect::<Vec<_>>()
    );
    println!(
        "chained {:?}",
        (1..=3).chain([10, 20]).chain(30..=31).collect::<Vec<i32>>()
    );
    println!(
        "running {:?}",
        [3, -1, 4, 2, -5]
            .into_iter()
            .scan(0, |total, value| {
                *total += value;
                Some(*total)
            })
            .collect::<Vec<i32>>()
    );
    println!(
        "changes {:?}",
        first_twelve
            .windows(2)
            .map(|window| (window[1] - window[0]) as i32)
            .collect::<Vec<_>>()
    );
    println!(
        "banner {:?}",
        ['R', 'u', 's', 't']
            .into_iter()
            .chain(" → TS".chars())
            .collect::<String>()
    );
    println!(
        "pipeline {:?}",
        (0..20)
            .filter(|value| value % 2 == 0)
            .map(|value| value * value)
            .take_while(|value| *value < 200)
            .collect::<Vec<i32>>()
    );
    let pages: Vec<Vec<i32>> = (1..=3)
        .map(|page| (1..=4).map(move |row| page * 10 + row).collect())
        .collect();
    println!(
        "pages {pages:?} {:?}",
        pages
            .iter()
            .flatten()
            .copied()
            .filter(|value| value % 2 == 0)
            .collect::<Vec<_>>()
    );
    println!(
        "alternating {:?}",
        [1, 3, 5]
            .into_iter()
            .zip([2, 4, 6])
            .flat_map(|(odd, even)| [odd, even])
            .collect::<Vec<i32>>()
    );
}

fn crate_iterators() {
    println!(
        "{:?} {:?} {:?}",
        chained(Countdown { left: 2 }),
        chained(1..3),
        zipped(Countdown { left: 3 })
    );
    println!(
        "{:?} {:?}",
        (0..2).chain(Countdown { left: 2 }).collect::<Vec<_>>(),
        (0..9).zip(Countdown { left: 2 }).collect::<Vec<_>>()
    );
    let flat: Vec<u32> = (1..4).flat_map(|left| Countdown { left }).collect();
    let nested: Vec<u32> = vec![Countdown { left: 1 }, Countdown { left: 2 }]
        .into_iter()
        .flatten()
        .collect();
    println!("{flat:?} {nested:?}");
    let mut partly = (1..4).flat_map(|left| Countdown { left });
    println!("{:?}", partly.next());
    let copy = partly.clone();
    println!(
        "{:?} {:?}",
        partly.collect::<Vec<_>>(),
        copy.collect::<Vec<_>>()
    );
    println!(
        "{:?} {:?}",
        cycled(Countdown { left: 2 }),
        cycled([1, 2].into_iter())
    );
}

pub fn main() {
    stations();
    sequences();
    crate_iterators();
}
