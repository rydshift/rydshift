fn first_even(values: &[i32]) -> i32 {
    for value in values {
        if value % 2 == 0 {
            return *value;
        }
    }
    -1
}

fn early_return_while(limit: i32) -> i32 {
    let mut value = 0;
    while value < limit {
        value += 1;
        if value * value > 20 {
            return value;
        }
    }
    -1
}

fn early_return_loop(value: i32) -> i32 {
    let mut current = 0;
    loop {
        if current == value {
            return current * 2;
        }
        current += 1;
    }
}

fn for_controls() -> Vec<i32> {
    let mut values = Vec::new();
    for value in 0..10 {
        if value < 2 {
            continue;
        }
        if value > 5 {
            break;
        }
        values.push(value);
    }
    values
}

fn loop_controls() -> (Vec<i32>, i32) {
    let mut values = Vec::new();
    let mut current = 0;
    let stopped = loop {
        current += 1;
        if current % 2 == 0 {
            continue;
        }
        if current > 6 {
            break current;
        }
        values.push(current);
    };
    (values, stopped)
}

fn while_controls(limit: i32) -> (i32, i32) {
    let mut index = 0;
    let mut odd_count = 0;
    while index < 100 {
        index += 1;
        if index > limit {
            break;
        }
        if index % 2 == 0 {
            continue;
        }
        odd_count += 1;
    }
    (index, odd_count)
}

fn loop_value() -> i32 {
    let mut index = 0;
    loop {
        index += 1;
        if index == 5 {
            break index * 10;
        }
    }
}

fn labeled_for(stop: i32) -> Vec<(i32, i32)> {
    let mut seen = Vec::new();
    'outer: for row in 0..5 {
        for column in 0..5 {
            if row * 10 + column == stop {
                break 'outer;
            }
            seen.push((row, column));
        }
    }
    seen
}

fn labeled_while(stop: i32) -> Vec<(i32, i32)> {
    let mut seen = Vec::new();
    let mut row = 0;
    'outer: while row < 4 {
        let mut column = 0;
        while column < 4 {
            if row + column >= stop {
                break 'outer;
            }
            seen.push((row, column));
            column += 1;
        }
        row += 1;
    }
    seen
}

fn labeled_loop(stop: i32) -> Vec<(i32, i32)> {
    let mut seen = Vec::new();
    let mut row = 0;
    'outer: loop {
        let mut column = 0;
        loop {
            if row + column >= stop {
                break 'outer;
            }
            seen.push((row, column));
            column += 1;
            if column == 3 {
                break;
            }
        }
        row += 1;
    }
    seen
}

fn labeled_continue() -> Vec<(i32, i32)> {
    let mut seen = Vec::new();
    'outer: for row in 0..4 {
        for column in 0..4 {
            if column == 2 {
                continue 'outer;
            }
            seen.push((row, column));
        }
    }
    seen
}

fn block_expression(value: i32) -> i32 {
    let computed = {
        let doubled = value * 2;
        if doubled > 5 {
            doubled + 1
        } else {
            doubled - 1
        }
    };
    computed + 10
}

fn option_let(left: Option<i32>, right: Option<i32>) -> Option<i32> {
    let left = left?;
    let right = right?;
    Some(left + right)
}

fn option_nested(value: Option<i32>) -> Option<i32> {
    Some(value? + 1)
}

fn option_method(value: Option<String>) -> Option<usize> {
    Some(value?.trim().len())
}

fn option_statement(value: Option<()>) -> Option<&'static str> {
    value?;
    Some("continued")
}

fn parse_number(source: &str) -> Result<i32, String> {
    source.parse::<i32>().map_err(|error| error.to_string())
}

fn result_let(source: &str) -> Result<i32, String> {
    let value = parse_number(source)?;
    Ok(value * 2)
}

fn result_nested(source: &str) -> Result<i32, String> {
    Ok(parse_number(source)? + 1)
}

fn result_method(source: &str) -> Result<String, String> {
    Ok(parse_number(source)?.to_string())
}

fn result_statement(source: &str) -> Result<&'static str, String> {
    parse_number(source)?;
    Ok("continued")
}

fn two_mapped(left: &str, right: &str) -> Result<i32, String> {
    let left = left.parse::<i32>().map_err(|_| "left".to_string())?;
    let right = right.parse::<i32>().map_err(|_| "right".to_string())?;
    Ok(left + right)
}

pub fn main() {
    println!("first even = {:?}", first_even(&[1, 3, 2, 4]));
    println!("first even missing = {:?}", first_even(&[1, 3, 5]));
    println!("early return while = {:?}", early_return_while(10));
    println!("early return while missing = {:?}", early_return_while(3));
    println!("early return loop = {:?}", early_return_loop(4));
    println!("for controls = {:?}", for_controls());
    println!("while controls = {:?}", while_controls(5));
    println!("loop controls = {:?}", loop_controls());
    println!("loop value = {:?}", loop_value());
    println!("labeled for = {:?}", labeled_for(21));
    println!("labeled while = {:?}", labeled_while(3));
    println!("labeled loop = {:?}", labeled_loop(3));
    println!("labeled continue = {:?}", labeled_continue());
    println!("block low = {:?}", block_expression(2));
    println!("block high = {:?}", block_expression(4));

    for pair in [(Some(1), Some(2)), (None, Some(2)), (Some(1), None)] {
        println!("option let {pair:?} = {:?}", option_let(pair.0, pair.1));
    }
    println!("option nested some = {:?}", option_nested(Some(4)));
    println!("option nested none = {:?}", option_nested(None));
    println!(
        "option method = {:?}",
        option_method(Some(" hi ".to_string()))
    );
    println!("option method none = {:?}", option_method(None));
    println!("option statement some = {:?}", option_statement(Some(())));
    println!("option statement none = {:?}", option_statement(None));

    for source in ["12", "", " 12 ", "1e3", "12.5"] {
        println!("result let {source:?} = {:?}", result_let(source));
        println!("result nested {source:?} = {:?}", result_nested(source));
        println!("result method {source:?} = {:?}", result_method(source));
        println!(
            "result statement {source:?} = {:?}",
            result_statement(source)
        );
    }
    for pair in [("2", "3"), ("bad", "3"), ("2", "bad")] {
        println!("two mapped {pair:?} = {:?}", two_mapped(pair.0, pair.1));
    }
}
