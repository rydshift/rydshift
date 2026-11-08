#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct SearchKey(i32);

impl Drop for SearchKey {
    fn drop(&mut self) {
        println!("drop key {}", self.0);
    }
}

pub fn main() {
    let mut points = vec![
        Point { x: 1, y: 2 },
        Point { x: 3, y: 4 },
        Point { x: 3, y: 9 },
    ];
    for point in points.iter_mut() {
        point.x += 10;
    }
    println!("{:?}", points);
    points.retain_mut(|point| {
        point.y += 1;
        point.y != 5
    });
    println!("{:?}", points);
    points.dedup_by(|left, right| left.x == right.x);
    println!("{:?}", points);
    let mut nested = vec![vec![1], vec![2], vec![3, 4]];
    nested.dedup_by_key(|value| {
        value.push(9);
        value.len()
    });
    println!("{:?}", nested);
    if let Some((first, rest)) = points.split_first_mut() {
        first.x = 0;
        println!("rest {}", rest.len());
    }
    println!("{:?}", points);
    points.resize(3, Point { x: 7, y: 7 });
    println!("{:?}", points);
    points.fill(Point { x: 8, y: 9 });
    println!("{:?}", points);
    points.clone_from_slice(&[
        Point { x: 1, y: 1 },
        Point { x: 2, y: 2 },
        Point { x: 3, y: 3 },
    ]);
    if let Some(middle) = points.get_mut(1..) {
        middle[0].x = 20;
    }
    println!("{:?}", points);

    let mut numbers = vec![5, 3, 8, 1];
    for number in numbers.iter_mut() {
        *number *= 2;
    }
    numbers.sort_unstable_by_key(|number| -*number);
    println!("{:?}", numbers);
    println!("{:?}", numbers.get(1..3));
    println!(
        "{:?}",
        numbers.binary_search_by_key(&SearchKey(7), |number| SearchKey(*number))
    );
    println!("{}", numbers.starts_with(&[16, 10]));
    println!("{}", numbers.ends_with(&[2]));
    numbers.fill(4);
    println!("{:?} {:?}", numbers, [1, 2].repeat(2));
    numbers.resize_with(6, || 9);
    println!("{:?}", numbers);
    let removed: Vec<i32> = numbers.splice(1..3, [0, 0, 0]).collect();
    println!("{:?} {:?}", removed, numbers);

    let mut noisy = vec![Noisy("a"), Noisy("b"), Noisy("c"), Noisy("d")];
    noisy.retain(|item| item.0 != "b");
    println!("retained {}", noisy.len());
    noisy.truncate(2);
    println!("truncated {}", noisy.len());
    noisy.resize_with(1, || Noisy("unused"));
    println!("resized {}", noisy.len());
    let mut drained = noisy.drain(..);
    println!("draining");
    drop(drained.next());
    drop(drained);
    println!("drained {}", noisy.len());
    let mut more = vec![Noisy("x"), Noisy("y"), Noisy("z")];
    more.splice(0..2, [Noisy("w")]);
    println!("spliced {}", more.len());
    more.clear();
    println!("end");
}
