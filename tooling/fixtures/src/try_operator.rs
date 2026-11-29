use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum MyError {
    Parse,
    Negative,
}

impl From<ParseIntError> for MyError {
    fn from(_error: ParseIntError) -> Self {
        Self::Parse
    }
}

pub fn parse_value(source: &str) -> Result<i32, ParseIntError> {
    source.parse::<i32>()
}

pub fn parse_plus_one(source: &str) -> Result<i32, ParseIntError> {
    Ok(parse_value(source)? + 1)
}

pub fn parse_in_let(source: &str) -> Result<i32, ParseIntError> {
    let value = source.parse::<i32>()?;
    Ok(value * 2)
}

#[derive(Debug)]
pub struct Number(i32);

impl Number {
    pub fn doubled(&self) -> i32 {
        self.0 * 2
    }
}

pub fn make_number(source: &str) -> Result<Number, ParseIntError> {
    Ok(Number(source.parse()?))
}

pub fn chained(source: &str) -> Result<i32, ParseIntError> {
    Ok(make_number(source)?.doubled())
}

pub fn check(value: i32) -> Result<(), &'static str> {
    if value >= 0 { Ok(()) } else { Err("negative") }
}

pub fn statement_try(value: i32) -> Result<i32, &'static str> {
    check(value)?;
    Ok(value + 10)
}

pub fn option_half(value: Option<i32>) -> Option<i32> {
    Some(value? / 2)
}

pub fn option_loop(values: &[Option<i32>]) -> Option<i32> {
    let mut total = 0;
    for value in values {
        total += (*value)?;
    }
    Some(total)
}

pub fn result_loop(values: &[&str]) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for value in values {
        total += value.parse::<i32>()?;
    }
    Ok(total)
}

pub fn mapped(source: &str) -> Result<i32, String> {
    source
        .parse::<i32>()
        .map_err(|error| format!("parse: {error}"))
}

pub fn converted(source: &str) -> Result<i32, MyError> {
    let value = source.parse::<i32>()?;
    if value < 0 {
        Err(MyError::Negative)
    } else {
        Ok(value)
    }
}

pub fn widened(value: Result<u8, u8>) -> Result<u16, u16> {
    let value = value?;
    Ok(u16::from(value))
}

pub fn two_mapped(left: &str, right: &str) -> Result<i32, String> {
    let first = left
        .parse::<i32>()
        .map_err(|error| format!("left: {error}"))?;
    let second = right
        .parse::<i32>()
        .map_err(|error| format!("right: {error}"))?;
    Ok(first + second)
}

pub fn nested_expression(source: &str) -> Result<i32, ParseIntError> {
    Ok(3 * {
        let parsed = source.parse::<i32>()?;
        parsed + 1
    })
}

pub fn main() {
    for source in ["0", "41", "-2", "bad"] {
        println!("parse_plus_one({source:?}) = {:?}", parse_plus_one(source));
    }
    for source in ["3", "-4", "x"] {
        println!("parse_in_let({source:?}) = {:?}", parse_in_let(source));
    }
    for source in ["5", "-3", "no"] {
        println!("chained({source:?}) = {:?}", chained(source));
    }
    for value in [-1, 0, 7] {
        println!("statement_try({value}) = {:?}", statement_try(value));
    }
    for value in [None, Some(0), Some(9)] {
        println!("option_half({value:?}) = {:?}", option_half(value));
    }
    println!(
        "option_loop(ok) = {:?}",
        option_loop(&[Some(1), Some(2), Some(3)])
    );
    println!(
        "option_loop(none) = {:?}",
        option_loop(&[Some(1), None, Some(3)])
    );
    println!("option_loop(empty) = {:?}", option_loop(&[]));
    println!("result_loop(ok) = {:?}", result_loop(&["1", "2", "3"]));
    println!("result_loop(err) = {:?}", result_loop(&["1", "x", "3"]));
    println!("result_loop(empty) = {:?}", result_loop(&[]));
    for source in ["12", "bad"] {
        println!("mapped({source:?}) = {:?}", mapped(source));
    }
    for source in ["7", "-1", "bad"] {
        println!("converted({source:?}) = {:?}", converted(source));
    }
    println!("widened(ok) = {:?}", widened(Ok(7)));
    println!("widened(err) = {:?}", widened(Err(9)));
    for pair in [("2", "3"), ("x", "3"), ("2", "x")] {
        println!("two_mapped({pair:?}) = {:?}", two_mapped(pair.0, pair.1));
    }
    for source in ["2", "-2", "x"] {
        println!(
            "nested_expression({source:?}) = {:?}",
            nested_expression(source)
        );
    }
    for source in [
        "",
        " 12 ",
        "1e3",
        "12.5",
        "-0",
        "+5",
        "2147483648",
        "-2147483649",
    ] {
        println!("parse edge {source:?} = {:?}", source.parse::<i32>());
    }
    println!("parse i8 overflow = {:?}", "128".parse::<i8>());
    println!("parse u8 negative = {:?}", "-1".parse::<u8>());
    println!(
        "parse u128 max = {:?}",
        u128::MAX.to_string().parse::<u128>()
    );
}
