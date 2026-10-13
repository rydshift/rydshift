use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Counter {
    pub current: i32,
    pub end: i32,
}
impl Iterator for Counter {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        if self.current < self.end {
            let value = self.current;
            self.current += 1;
            Some(value)
        } else {
            None
        }
    }
}

pub fn main() {
    let mut log = Vec::new();
    let inspected: Vec<_> = (0..5)
        .inspect(|value| log.push(*value))
        .map(|value| value * 2)
        .take(3)
        .collect();
    println!("inspect values = {:?}", inspected);
    println!("inspect log = {:?}", log);
    println!(
        "map = {:?}",
        (0..5).map(|value| value + 1).collect::<Vec<_>>()
    );
    println!(
        "filter = {:?}",
        (0..8).filter(|value| value % 2 == 0).collect::<Vec<_>>()
    );
    println!(
        "filter_map = {:?}",
        [1, 2, 3, 4]
            .into_iter()
            .filter_map(|value| if value % 2 == 0 {
                Some(value * 10)
            } else {
                None
            })
            .collect::<Vec<_>>()
    );
    println!(
        "enumerate = {:?}",
        ['a', 'b'].into_iter().enumerate().collect::<Vec<_>>()
    );
    println!(
        "zip short = {:?}",
        [1, 2, 3].into_iter().zip(['a']).collect::<Vec<_>>()
    );
    println!(
        "chain = {:?}",
        [1, 2].into_iter().chain([3, 4]).collect::<Vec<_>>()
    );
    println!("take = {:?}", (0..10).take(3).collect::<Vec<_>>());
    println!("skip = {:?}", (0..5).skip(3).collect::<Vec<_>>());
    println!(
        "take_while = {:?}",
        (0..8).take_while(|value| *value < 4).collect::<Vec<_>>()
    );
    println!(
        "skip_while = {:?}",
        (0..8).skip_while(|value| *value < 4).collect::<Vec<_>>()
    );
    println!("step_by = {:?}", (0..10).step_by(3).collect::<Vec<_>>());
    println!("rev = {:?}", (0..5).rev().collect::<Vec<_>>());
    let mut peekable = [2, 4].into_iter().peekable();
    println!("peek = {:?}", peekable.peek());
    println!("peek next = {:?}", peekable.next());
    println!(
        "flat_map = {:?}",
        (1..4)
            .flat_map(|value| [value, value * 10])
            .collect::<Vec<_>>()
    );
    println!(
        "flatten = {:?}",
        [vec![1, 2], vec![3]]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
    );
    println!(
        "scan = {:?}",
        (1..5)
            .scan(0, |state, value| {
                *state += value;
                Some(*state)
            })
            .collect::<Vec<_>>()
    );
    println!(
        "fold = {:?}",
        (1..5).fold(0, |total, value| std::hint::black_box(total) + value)
    );
    println!("sum = {:?}", (1..5).sum::<i32>());
    println!("product = {:?}", (1..5).product::<i32>());
    println!("count = {:?}", (3..8).count());
    println!(
        "min max = {:?} {:?}",
        [3, 1, 4, 1].into_iter().min(),
        [3, 1, 4, 4].into_iter().max()
    );
    println!(
        "min_by_key = {:?}",
        ["bbb", "a", "cc"].into_iter().min_by_key(|text| text.len())
    );
    println!(
        "max_by = {:?}",
        [1, 4, 2].into_iter().max_by(|left, right| left.cmp(right))
    );
    println!("position = {:?}", (5..10).position(|value| value == 8));
    println!("any = {:?}", (0..5).any(|value| value == 3));
    println!("all = {:?}", (1..5).all(|value| value > 0));
    println!("find = {:?}", (0..10).find(|value| value * value > 20));
    println!("last = {:?}", (0..4).last());
    println!("nth = {:?}", (10..20).nth(3));
    println!("collect vec = {:?}", (0..5).collect::<Vec<_>>());
    println!(
        "collect string = {:?}",
        ['R', 'u', 's', 't'].into_iter().collect::<String>()
    );
    let map: HashMap<_, _> = [(2, "b"), (1, "a")].into_iter().collect();
    let mut pairs: Vec<_> = map.into_iter().collect();
    pairs.sort();
    println!("collect map sorted = {:?}", pairs);
    println!(
        "collect option = {:?}",
        [Some(1), Some(2)].into_iter().collect::<Option<Vec<_>>>()
    );
    println!(
        "collect result = {:?}",
        [Ok::<i32, &str>(1), Err("bad")]
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
    );
    println!("range = {:?}", (0..5).collect::<Vec<_>>());
    println!("range from = {:?}", (0..).take(3).collect::<Vec<_>>());
    println!(
        "inclusive rev step = {:?}",
        (1..=10).rev().step_by(3).collect::<Vec<_>>()
    );
    println!("chars rev = {:?}", "a🦀b".chars().rev().collect::<String>());
    let values = std::hint::black_box(vec![1, 2, 3]);
    println!(
        "copied = {:?}",
        std::hint::black_box(values.iter())
            .copied()
            .collect::<Vec<_>>()
    );
    println!(
        "counter map = {:?}",
        Counter { current: 1, end: 5 }
            .map(|value| value * value)
            .collect::<Vec<_>>()
    );
    println!(
        "counter filter = {:?}",
        Counter { current: 0, end: 8 }
            .filter(|value| value % 3 == 0)
            .collect::<Vec<_>>()
    );
    println!(
        "counter sum = {:?}",
        Counter { current: 1, end: 5 }.sum::<i32>()
    );
    println!(
        "lazy zero take = {:?}",
        Counter { current: 0, end: 5 }.take(0).collect::<Vec<_>>()
    );
}
