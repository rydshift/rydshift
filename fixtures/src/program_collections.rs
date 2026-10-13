use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

#[derive(Debug)]
struct Task {
    name: &'static str,
    priority: u8,
}

fn run_queue() -> Vec<&'static str> {
    let mut queue = VecDeque::from([
        Task {
            name: "parse",
            priority: 2,
        },
        Task {
            name: "render",
            priority: 1,
        },
        Task {
            name: "save",
            priority: 3,
        },
    ]);
    queue.push_front(Task {
        name: "boot",
        priority: 9,
    });
    queue.push_back(Task {
        name: "close",
        priority: 0,
    });
    queue.rotate_left(1);
    let mut done = Vec::new();
    while let Some(task) = queue.pop_front() {
        done.push(task.name);
        if task.priority > 2 {
            queue.push_front(Task {
                name: "audit",
                priority: 1,
            });
        }
    }
    done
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

fn top_k(values: &[i32], count: usize) -> Vec<i32> {
    let mut heap = BinaryHeap::from(values.to_vec());
    (0..count).filter_map(|_| heap.pop()).collect()
}

fn merge_sorted(lists: &[Vec<i32>]) -> Vec<i32> {
    let mut heap = BinaryHeap::new();
    for (list_index, list) in lists.iter().enumerate() {
        if let Some(&value) = list.first() {
            heap.push(Reverse((value, list_index, 0)));
        }
    }
    let mut merged = Vec::new();
    while let Some(Reverse((value, list_index, value_index))) = heap.pop() {
        merged.push(value);
        let next_index = value_index + 1;
        if let Some(&next) = lists[list_index].get(next_index) {
            heap.push(Reverse((next, list_index, next_index)));
        }
    }
    merged
}

fn neighbors(grid: &[Vec<i32>], row: usize, column: usize) -> Vec<i32> {
    let directions = [(-1_i32, 0_i32), (0, -1), (0, 1), (1, 0)];
    let mut result = Vec::new();
    for (row_delta, column_delta) in directions {
        let next_row = row as i32 + row_delta;
        let next_column = column as i32 + column_delta;
        if next_row >= 0
            && next_column >= 0
            && let Some(line) = grid.get(next_row as usize)
            && let Some(value) = line.get(next_column as usize)
        {
            result.push(*value);
        }
    }
    result
}

pub fn main() {
    println!("queue {:?}", run_queue());
    println!("sliding {:?}", sliding_sums(&[2, 1, 5, 3, 4, 8], 3));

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
    println!(
        "ends {:?} {:?}",
        scores.first_key_value(),
        scores.last_key_value()
    );
    let upper = scores.split_off("dia");
    println!("split {:?} {:?}", scores, upper);

    let primes: BTreeSet<_> = [2, 3, 5, 7, 11].into_iter().collect();
    let odd: BTreeSet<_> = [1, 3, 5, 7, 9].into_iter().collect();
    println!(
        "union {:?}",
        primes.union(&odd).copied().collect::<Vec<_>>()
    );
    println!(
        "intersection {:?}",
        primes.intersection(&odd).copied().collect::<Vec<_>>()
    );
    println!(
        "difference {:?}",
        primes.difference(&odd).copied().collect::<Vec<_>>()
    );
    println!(
        "symmetric {:?}",
        primes
            .symmetric_difference(&odd)
            .copied()
            .collect::<Vec<_>>()
    );
    println!(
        "subset {} {}",
        BTreeSet::from([3, 5]).is_subset(&primes),
        primes.is_subset(&odd)
    );

    let left: HashSet<_> = ["red", "green", "blue"].into_iter().collect();
    let right: HashSet<_> = ["green", "yellow"].into_iter().collect();
    let mut hash_union: Vec<_> = left.union(&right).copied().collect();
    let mut hash_intersection: Vec<_> = left.intersection(&right).copied().collect();
    let mut hash_difference: Vec<_> = left.difference(&right).copied().collect();
    let mut hash_symmetric: Vec<_> = left.symmetric_difference(&right).copied().collect();
    hash_union.sort_unstable();
    hash_intersection.sort_unstable();
    hash_difference.sort_unstable();
    hash_symmetric.sort_unstable();
    println!(
        "hash sets {hash_union:?} {hash_intersection:?} {hash_difference:?} {hash_symmetric:?}"
    );
    println!("hash subset {}", HashSet::from(["green"]).is_subset(&left));

    println!("top {:?}", top_k(&[4, 1, 9, 2, 8, 5], 3));
    let lists = vec![vec![1, 4, 9], vec![2, 3, 10], vec![0, 7, 8]];
    println!("merge {:?}", merge_sorted(&lists));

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
    let ordered_counts: BTreeMap<_, _> = counts.into_iter().collect();
    println!("entries {:?} grouped {:?}", ordered_counts, grouped);

    let mut numbers = vec![7, 2, 2, 9, 4, 4, 1, 8, 6];
    numbers.retain(|value| value % 2 == 0);
    numbers.sort_unstable_by(|left, right| right.cmp(left));
    numbers.reverse();
    numbers.dedup_by_key(|value| *value);
    println!("retain dedup {:?}", numbers);
    let drained: Vec<_> = numbers.drain(1..3).collect();
    let tail = numbers.split_off(1);
    println!("drain {:?} head {:?} tail {:?}", drained, numbers, tail);

    let mut sequence: Vec<_> = (1..=10).collect();
    sequence.rotate_left(3);
    println!("rotate {:?}", sequence);
    println!("chunks {:?}", sequence.chunks(4).collect::<Vec<_>>());
    println!(
        "windows {:?}",
        sequence.windows(3).take(4).collect::<Vec<_>>()
    );
    sequence.sort_unstable_by(|left, right| right.cmp(left));
    println!(
        "search {:?}",
        sequence.binary_search_by(|probe| probe.cmp(&6).reverse())
    );
    println!(
        "reverse enumerate {:?}",
        sequence
            .iter()
            .rev()
            .enumerate()
            .map(|(index, value)| (index, *value))
            .collect::<Vec<_>>()
    );

    let pairs = vec![("a", 1), ("b", 2), ("c", 3)];
    let (letters, values): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
    let (small, large): (Vec<_>, Vec<_>) = values.into_iter().partition(|value| *value < 3);
    println!("unzip {:?} partition {:?} {:?}", letters, small, large);

    let grid = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
    println!(
        "neighbors center {:?} corner {:?}",
        neighbors(&grid, 1, 1),
        neighbors(&grid, 0, 0)
    );
}
