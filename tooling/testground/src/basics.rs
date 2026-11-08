//! Covers: fixtures::constructor_fix_test, fixtures::mathematical_operations,
//! fixtures::simple_examples, fixtures::static_vs_instance_methods,
//! fixtures::assignment_operations, fixtures::comprehensive_snake_case,
//! fixtures::simple_functions, fixtures::shadowing_test, fixtures::simple_macro_test,
//! fixtures::test_macros, fixtures::parameter_destructuring.
//! The basics: associated constructors and functions beside methods on `&self` and `&mut self`,
//! chained through `&mut Self`; `Result<(), _>` returned and matched; every compound assignment
//! on integers, floats and fields; float arithmetic, `sqrt`, `powi`, `powf` and casts both ways;
//! a precision read from a field; recursion; shadowing in each kind of scope, with a closure
//! keeping what it captured before; parameters destructured from tuples, nested and renamed
//! structs, arrays and references, and closure parameters from references; `assert!`, `dbg!`
//! and `unreachable!`.

struct Account {
    name: String,
    balance: f64,
    precision: u8,
    active: bool,
    email: Option<String>,
    operations: i32,
}

impl Account {
    fn new(name: &str) -> Self {
        Account {
            name: name.to_owned(),
            balance: 0.0,
            precision: 2,
            active: true,
            email: None,
            operations: 0,
        }
    }

    fn create_default() -> Self {
        Self::new("default")
    }

    fn deposit(&mut self, amount: f64) -> &mut Self {
        self.balance += amount;
        self
    }

    fn scale(&mut self, factor: f64) -> &mut Self {
        self.balance *= factor;
        self
    }

    fn validate(&self) -> Result<(), String> {
        if self.balance >= 0.0 {
            Ok(())
        } else {
            Err("balance cannot be negative".to_owned())
        }
    }

    fn reset_if_valid(&mut self) -> Result<(), String> {
        match self.validate() {
            Ok(()) => {
                self.balance = 0.0;
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    fn is_valid_email(email: &str) -> bool {
        email.contains('@') && email.contains('.')
    }

    fn update_email(&mut self, email: String) -> Result<(), String> {
        if Self::is_valid_email(&email) {
            self.email = Some(email);
            Ok(())
        } else {
            Err("invalid email".to_owned())
        }
    }

    fn display(&self) -> String {
        format!(
            "{}: {:.precision$}",
            self.name,
            self.balance,
            precision = usize::from(self.precision)
        )
    }

    fn points(&self, purchase: f64) -> u32 {
        let base = (purchase / 10.0) as u32;
        if self.active { base * 2 } else { base }
    }

    fn perform(&mut self, input: f64, operation: i32) -> f64 {
        self.operations += 1;
        let previous = self.balance;
        match operation {
            1 => {
                self.balance += input;
                self.balance *= 1.1;
            }
            2 => {
                self.balance -= input;
                self.balance /= 1.05;
            }
            3 => self.balance %= input,
            _ => self.balance = (previous + input) / 2.0 * 0.9 + f64::from(self.operations) * 0.01,
        }
        self.balance
    }

    fn weighted(&self, values: &[f64], weights: &[f64]) -> f64 {
        let mut total = 0.0;
        let mut weight_total = 0.0;
        for (index, value) in values.iter().enumerate() {
            if index < weights.len() {
                total += value * weights[index];
                weight_total += weights[index];
            }
        }
        (total + self.balance * 2.0) / (weight_total + 2.0)
    }
}

fn accounts() {
    let mut account = Account::new("main");
    account.deposit(5.0).scale(3.0).deposit(1.0);
    println!(
        "{} {:?} {}",
        account.display(),
        account.validate(),
        Account::create_default().display()
    );
    let mut negative = Account::new("negative");
    negative.deposit(-5.0);
    println!(
        "{:?} {:?} {}",
        negative.reset_if_valid(),
        account.reset_if_valid(),
        account.balance
    );
    println!(
        "{:?} {:?} {:?}",
        account.update_email("a@b.c".to_owned()),
        account.update_email("invalid".to_owned()),
        account.email
    );
    account.precision = 4;
    account.active = false;
    println!(
        "{} {} {}",
        account.deposit(1.23456).display(),
        account.points(105.0),
        negative.points(105.0)
    );
    let results: Vec<f64> = [(25.0, 1), (2.0, 2), (4.0, 3), (2.0, 99)]
        .iter()
        .map(|&(input, operation)| account.perform(input, operation))
        .collect();
    println!(
        "{results:?} {} {}",
        account.weighted(&[10.0, 20.0], &[1.0, 3.0]),
        account.weighted(&[], &[])
    );
}

fn compound(mut counter: i32, increment: i32) -> (i32, i32, f64) {
    let mut total = 0;
    let mut bonus = 10;
    let mut rate = 1.5;
    let mut lives = 3;
    total += increment;
    bonus -= 2;
    counter *= 3;
    lives /= 2;
    total %= 100;
    total += bonus * 2 + increment;
    rate *= f64::from(counter) / 10.0;
    (total, bonus - (lives + 1) * 2, rate)
}

fn calculated(base: f64, power: f64, rate: f64) -> f64 {
    let step = power * 2.0;
    let mut result = (base + step) * rate;
    result += power.sqrt() * base / 3.0;
    result -= (rate.powi(2) + step) / 2.0;
    let whole = result as i32;
    let fraction = result - whole as f64;
    result + whole as f64 * 0.1 + fraction * 2.0
}

fn divide(dividend: f64, divisor: f64) -> f64 {
    if divisor != 0.0 {
        dividend / divisor
    } else {
        0.0
    }
}

fn factorial(number: u32) -> u32 {
    if number <= 1 {
        1
    } else {
        number * factorial(number - 1)
    }
}

fn sum_of_range(start: i32, end: i32) -> i32 {
    let mut total = 0;
    let mut current = start;
    while current <= end {
        total += current;
        current += 1;
    }
    total
}

fn casts(integer: i32, float: f64) -> String {
    let calculation = (integer as f64 + float) * 2.0;
    let mixed = (integer + float as i32) as f64 / 3.0;
    format!(
        "{integer} {calculation:.2} {:.1}%",
        mixed / calculation * 100.0
    )
}

fn arithmetic() {
    println!(
        "{:?} {:?} {:?}",
        compound(5, 10),
        compound(0, 0),
        [calculated(50.0, 3.0, 1.2), calculated(0.0, 0.0, 0.0)]
    );
    println!(
        "{} {} {} {}",
        divide(10.0, 2.0),
        divide(10.0, 0.0),
        1000.0 * 1.05_f64.powf(2.0) - 1000.0,
        ((3.0_f64 - 0.0).powi(2) + 4.0_f64.powi(2)).sqrt()
    );
    println!(
        "{:?} {:?} {}",
        [-2, 0, 7].map(|number| number % 2 == 0),
        [0, 1, 5, 10].map(factorial),
        sum_of_range(1, 5) + sum_of_range(5, 1)
    );
    println!(
        "{:?} {} {}",
        [-3.0_f64, 0.0, 5.0].map(|value| if value < 0.0 { -value } else { value }),
        (100.0 - 32.0) * 5.0 / 9.0,
        casts(-4, 2.5) + &casts(42, 3.4)
    );
    let numbers = [1, -2, 3, -4, 5];
    let processed: Vec<i32> = numbers
        .iter()
        .filter(|&&number| number > 0)
        .map(|&number| number * 2)
        .collect();
    println!("{processed:?}");
}

fn shadowing(parameter: i32, option: Option<i32>) -> (i32, i32, i32, i32, i32) {
    let parameter = parameter * 2 + 1;
    let text = "5";
    let text = text.parse::<i32>().unwrap_or(0) + 5;
    let captured = 5;
    let read = || captured;
    let captured = 100;
    let mut sum = 0;
    for value in [1, 2, 3] {
        let value = value * 10;
        sum += value;
    }
    let first = 1;
    let second = 2;
    let first = first + second;
    let second = first + second;
    let first = first + second;
    let fallback = 100;
    let matched = match option {
        Some(fallback) => fallback + 1,
        None => fallback,
    };
    (
        parameter,
        text,
        read() + captured,
        sum + first + second,
        matched,
    )
}

struct Point {
    x: i32,
    y: i32,
}

struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

fn nested_tuple(((first, second), (third, fourth)): ((i32, i32), (i32, i32))) -> i32 {
    first + second + third + fourth
}

fn area(
    Rectangle {
        top_left: Point { x: left, y: top },
        bottom_right: Point {
            x: right,
            y: bottom,
        },
    }: Rectangle,
) -> i32 {
    (right - left) * (bottom - top)
}

fn mixed(
    name: String,
    (label, Point { x, .. }, values): (&str, Point, Vec<i32>),
    [first, second, third]: [i32; 3],
) -> String {
    format!(
        "{name} {label} {x} {} {}",
        values.len(),
        first + second + third
    )
}

fn referenced(
    &Point { x, y }: &Point,
    Point {
        x: width,
        y: height,
    }: Point,
) -> i32 {
    x + y + width * height
}

fn converted<T: From<i32>>(Point { x, y }: Point) -> T {
    T::from(x + y)
}

fn destructured() {
    let rectangle = Rectangle {
        top_left: Point { x: 1, y: 2 },
        bottom_right: Point { x: 6, y: 8 },
    };
    println!(
        "{} {} {}",
        nested_tuple(((1, 2), (3, 4))),
        area(rectangle),
        mixed(
            "Ada".to_owned(),
            ("data", Point { x: 1, y: 2 }, vec![3, 4]),
            [10, 20, 30]
        )
    );
    let sum: i32 = vec![(1, 2), (3, 4), (5, 6)]
        .into_iter()
        .map(|(x, y)| x + y)
        .sum();
    println!(
        "{} {sum} {}",
        referenced(&Point { x: 2, y: 3 }, Point { x: 3, y: 4 }),
        converted::<i64>(Point { x: 4, y: 5 })
    );
}

fn checked(first: i32, second: i32) -> i32 {
    assert!(first > 0);
    assert!(first < second, "first should be less than second");
    let doubled = dbg!(first * 2);
    dbg!(doubled, second);
    if false {
        unreachable!();
    }
    doubled
}

pub fn main() {
    accounts();
    arithmetic();
    println!("{:?} {:?}", shadowing(5, Some(10)), shadowing(-1, None));
    destructured();
    println!("{}", checked(5, 10));
}

pub fn panic_case_panic_macro() {
    panic!("This is a panic message");
}

pub fn panic_case_unreachable_macro() {
    unreachable!();
}

pub fn panic_case_unreachable_message() {
    unreachable!("This should never be reached");
}

pub fn panic_case_assert_failure() {
    checked(10, 5);
}
