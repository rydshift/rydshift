use std::fmt::Debug;
use std::ops::Add;

pub trait Mathy<T>
where
    T: Add<Output = T> + Copy + Debug,
{
    fn add_three(a: T, b: T, c: T) -> T {
        a + b + c
    }
}

impl<T: Add<Output = T> + Copy + Debug> Mathy<T> for () {}

fn apply<F: Fn(i32) -> i32>(function: F, value: i32) -> i32 {
    function(value)
}

fn twice<F: FnMut() -> i32>(mut next: F) -> i32 {
    next() + next()
}

pub fn main() {
    println!("{}", <() as Mathy<i32>>::add_three(1, 2, 3));
    println!("{}", apply(|value| value * 2, 21));
    let mut count = 0;
    println!(
        "{}",
        twice(|| {
            count += 1;
            count
        })
    );
    let mut numbers = vec![1, 2, 3];
    for number in &mut numbers {
        *number *= 10;
    }
    println!("{:?} {}", numbers, String::from("a") + "b");
    let mut step = {
        let mut total = 0;
        move || {
            total += 5;
            total
        }
    };
    println!("{} {}", step(), step());
}
