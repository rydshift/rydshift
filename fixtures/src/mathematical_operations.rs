pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn subtract(x: f64, y: f64) -> f64 {
    x - y
}

pub fn multiply(num1: i32, num2: i32) -> i32 {
    num1 * num2
}

pub fn divide(dividend: f64, divisor: f64) -> f64 {
    if divisor != 0.0 {
        dividend / divisor
    } else {
        0.0
    }
}

pub fn calculate_area(width: f64, height: f64) -> f64 {
    width * height
}

pub fn calculate_perimeter(width: f64, height: f64) -> f64 {
    2.0 * (width + height)
}

pub fn is_even(number: i32) -> bool {
    number % 2 == 0
}

pub fn is_positive(value: f64) -> bool {
    value > 0.0
}

pub fn absolute_value(number: f64) -> f64 {
    if number < 0.0 { -number } else { number }
}

pub fn max_of_two(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn min_of_two(x: f64, y: f64) -> f64 {
    if x < y { x } else { y }
}

pub fn square(number: f64) -> f64 {
    number * number
}

pub fn cube(value: f64) -> f64 {
    value * value * value
}

pub fn calculate_compound_interest(principal: f64, rate: f64, time: f64) -> f64 {
    let base = 1.0 + rate;
    let amount = principal * base.powf(time);
    amount - principal
}

pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    (celsius * 9.0 / 5.0) + 32.0
}

pub fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

pub fn calculate_bmi(weight_kg: f64, height_m: f64) -> f64 {
    weight_kg / (height_m * height_m)
}

pub fn calculate_distance(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    (dx * dx + dy * dy).sqrt()
}

pub fn sum_of_range(start: i32, end: i32) -> i32 {
    let mut total = 0;
    let mut current = start;

    while current <= end {
        total += current;
        current += 1;
    }

    total
}

pub fn factorial(n: u32) -> u32 {
    if n <= 1 { 1 } else { n * factorial(n - 1) }
}

pub fn main() {
    for (left, right) in [(5, 3), (-10, 7), (0, 0)] {
        println!("add({left}, {right}) = {:?}", add(left, right));
        println!("multiply({left}, {right}) = {:?}", multiply(left, right));
    }
    println!("subtract(10.5, 3.2) = {:?}", subtract(10.5, 3.2));
    println!("divide(10.0, 2.0) = {:?}", divide(10.0, 2.0));
    println!("divide(10.0, 0.0) = {:?}", divide(10.0, 0.0));
    println!("calculate_area(5.0, 4.0) = {:?}", calculate_area(5.0, 4.0));
    println!(
        "calculate_perimeter(5.0, 3.0) = {:?}",
        calculate_perimeter(5.0, 3.0)
    );
    for number in [-2, 0, 7] {
        println!("is_even({number}) = {:?}", is_even(number));
    }
    for value in [-3.0, 0.0, 5.0] {
        println!("is_positive({value}) = {:?}", is_positive(value));
        println!("absolute_value({value}) = {:?}", absolute_value(value));
    }
    println!("max_of_two(10, 20) = {:?}", max_of_two(10, 20));
    println!("min_of_two(10.0, 20.0) = {:?}", min_of_two(10.0, 20.0));
    println!("square(5.0) = {:?}", square(5.0));
    println!("cube(3.0) = {:?}", cube(3.0));
    println!(
        "calculate_compound_interest(1000.0, 0.05, 2.0) = {:?}",
        calculate_compound_interest(1000.0, 0.05, 2.0)
    );
    println!(
        "celsius_to_fahrenheit(0.0) = {:?}",
        celsius_to_fahrenheit(0.0)
    );
    println!(
        "celsius_to_fahrenheit(100.0) = {:?}",
        celsius_to_fahrenheit(100.0)
    );
    println!(
        "fahrenheit_to_celsius(32.0) = {:?}",
        fahrenheit_to_celsius(32.0)
    );
    println!(
        "calculate_bmi(70.0, 1.75) = {:?}",
        calculate_bmi(70.0, 1.75)
    );
    println!(
        "calculate_distance(0.0, 0.0, 3.0, 4.0) = {:?}",
        calculate_distance(0.0, 0.0, 3.0, 4.0)
    );
    println!("sum_of_range(1, 5) = {:?}", sum_of_range(1, 5));
    println!("sum_of_range(5, 1) = {:?}", sum_of_range(5, 1));
    for number in [0, 1, 5, 10] {
        println!("factorial({number}) = {:?}", factorial(number));
    }
}
