//! Covers: fixtures_translation::bounds, fixtures_translation::by_attribute,
//! fixtures_translation::by_item, fixtures_translation::by_table, fixtures_translation::unchecked.
//! The translation decisions a build configures, read from the innermost scope out: `bounds`
//! unchecked for a module by its table (every index and value there, so the program is the one
//! Rust runs) and checked again by an item's attribute; `integers` checked for a module by its
//! attribute (its methods and operator impls too) and by its table (the module in it taking it),
//! for items by their own attribute in a module the build leaves wrapping (a closure in one
//! included), and unchecked for a module by its attribute, in every width.

pub fn main() {
    bounds::run();
    by_attribute::run();
    by_item::run();
    by_table::run();
    unchecked::run();
}

pub fn panic_case_checked_again() {
    println!(
        "{}",
        bounds::checked_again(&[1, 2, 3], std::hint::black_box(3))
    );
}

pub fn panic_case_attribute_total() {
    println!(
        "{:?}",
        by_attribute::total(&[by_attribute::Meters(60_000), by_attribute::Meters(5_536)])
    );
}

pub fn panic_case_attribute_doubled() {
    println!("{:?}", by_attribute::Meters(32_768).doubled());
}

pub fn panic_case_attribute_negated() {
    println!("{}", by_attribute::negated(i8::MIN));
}

pub fn panic_case_item_power() {
    println!("{}", by_item::power(2, 32));
}

pub fn panic_case_item_summed() {
    println!("{}", by_item::summed(&[100, 100, 56]));
}

pub fn panic_case_item_stepped() {
    println!("{:?}", by_item::stepped(32_000, 300, 4));
}

pub fn panic_case_table_add() {
    println!("{}", by_table::add(200, 56));
}

pub fn panic_case_table_inner() {
    println!("{}", by_table::inner::multiply(46_341, 46_341));
}

mod bounds {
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

    /// The message of each `expect` is evaluated whether its value is there or not, which the
    /// count of messages asked for shows.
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

    #[cfg_attr(rydshift, rydshift_tool::translate(bounds = "checked"))]
    pub fn checked_again(values: &[u32], index: usize) -> u32 {
        values[index]
    }

    pub fn run() {
        let mut values = [1_u32, 2, 3, 4, 5];
        println!(
            "{} {} {values:?}",
            scaled(&mut values, 2),
            scaled(&mut values[1..4], 3)
        );
        println!(
            "{:?} {:?} {}",
            picked(1),
            unwrapped(Some(Some(4)), Some(9), Ok(12), Err("no number".to_owned())),
            checked_again(&values, 4)
        );
    }
}

#[cfg_attr(rydshift, rydshift_tool::translate(integers = "checked"))]
mod by_attribute {
    use std::ops::Add;

    #[derive(Clone, Copy, Debug)]
    pub struct Meters(pub u16);

    impl Add for Meters {
        type Output = Meters;

        fn add(self, other: Meters) -> Meters {
            Meters(self.0 + other.0)
        }
    }

    impl Meters {
        pub fn doubled(self) -> Meters {
            Meters(self.0 * 2)
        }
    }

    pub fn total(parts: &[Meters]) -> Meters {
        parts.iter().copied().fold(Meters(0), Add::add)
    }

    pub fn negated(value: i8) -> i8 {
        -value
    }

    pub fn run() {
        println!(
            "{:?} {:?} {}",
            total(&[Meters(60_000), Meters(5_535)]),
            Meters(32_767).doubled(),
            negated(-127)
        );
    }
}

mod by_item {
    #[cfg_attr(rydshift, rydshift_tool::translate(integers = "checked"))]
    pub fn power(base: u32, exponent: u32) -> u32 {
        base.pow(exponent)
    }

    #[cfg_attr(rydshift, rydshift_tool::translate(integers = "checked"))]
    pub fn summed(values: &[u8]) -> u8 {
        values.iter().sum()
    }

    #[cfg_attr(rydshift, rydshift_tool::translate(integers = "checked"))]
    pub fn stepped(start: i16, step: i16, count: usize) -> Vec<i16> {
        let mut current = start;
        (0..count)
            .map(|_| {
                let value = current;
                current += step;
                value
            })
            .collect()
    }

    pub fn run() {
        println!(
            "{} {} {:?}",
            power(2, 31),
            summed(&[100, 100, 55]),
            stepped(32_000, 300, 3)
        );
    }
}

mod by_table {
    pub fn add(left: u8, right: u8) -> u8 {
        left + right
    }

    pub mod inner {
        pub fn multiply(left: i32, right: i32) -> i32 {
            left * right
        }
    }

    pub fn run() {
        println!("{} {}", add(200, 55), inner::multiply(46_340, 46_340));
    }
}

#[cfg_attr(rydshift, rydshift_tool::translate(integers = "unchecked"))]
mod unchecked {
    fn operated(small: i32, wide: u64, widest: i128) -> (i32, i32, u64, u64, i128, i128) {
        (
            small + 7,
            small * -3 / 2 % 5,
            (wide << 3) >> 1,
            wide * 4 / 3 - 1,
            -widest * 2,
            widest % 7 + (widest >> 2),
        )
    }

    fn accumulated(steps: u32) -> (u32, i64) {
        let mut left = steps;
        let mut total: i64 = 0;
        while left > 0 {
            total += i64::from(left) * 3;
            total -= 1;
            left -= 1;
        }
        (left, total)
    }

    pub fn run() {
        println!(
            "{:?} {:?} {:?} {:?}",
            operated(41, 1_000_000_007, -12_345_678_901_234_567),
            operated(-9, 3, 1),
            accumulated(10),
            accumulated(0)
        );
    }
}
