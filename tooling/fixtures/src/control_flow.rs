pub fn find_for(values: &[i32], target: i32) -> i32 {
    for value in values {
        if *value == target {
            return *value;
        }
    }
    -1
}

pub fn find_while(limit: i32) -> i32 {
    let mut current = 0;
    while current < limit {
        if current * current > 20 {
            return current;
        }
        current += 1;
    }
    -1
}

pub fn return_from_loop(value: i32) -> i32 {
    loop {
        if std::hint::black_box(false) {
            continue;
        }
        if value >= 0 {
            return value + 1;
        }
        return -1;
    }
}

pub fn classify_return(value: i32) -> &'static str {
    match value {
        0 => {
            if std::hint::black_box(true) {
                return "zero";
            }
            "unreachable"
        }
        1..=9 => "small",
        _ => "other",
    }
}

pub fn nested_return(enabled: bool) -> i32 {
    {
        if enabled {
            return 7;
        }
    }
    9
}

pub fn while_controls(limit: i32) -> Vec<i32> {
    let mut values = Vec::new();
    let mut current = 0;
    while current < limit {
        current += 1;
        if current % 2 == 0 {
            continue;
        }
        if current > 7 {
            break;
        }
        values.push(current);
    }
    values
}

pub fn for_controls(limit: i32) -> Vec<i32> {
    let mut values = Vec::new();
    for current in 0..limit {
        if current < 2 {
            continue;
        }
        if current > 5 {
            break;
        }
        values.push(current);
    }
    values
}

pub fn loop_controls(limit: i32) -> (Vec<i32>, i32) {
    let mut values = Vec::new();
    let mut current = 0;
    let stopped = loop {
        current += 1;
        if current % 3 == 0 {
            continue;
        }
        if current >= limit {
            break current;
        }
        values.push(current);
    };
    (values, stopped)
}

pub fn labeled_grid(stop: i32) -> Vec<(i32, i32)> {
    let mut seen = Vec::new();
    'outer: for row in 0..4 {
        for column in 0..4 {
            if column == 1 {
                continue;
            }
            if row + column >= stop {
                break 'outer;
            }
            seen.push((row, column));
        }
    }
    seen
}

pub fn labeled_continue(limit: i32) -> Vec<(i32, i32)> {
    let mut seen = Vec::new();
    'outer: for row in 0..limit {
        for column in 0..3 {
            if column == 1 {
                continue 'outer;
            }
            seen.push((row, column));
        }
    }
    seen
}

pub fn labeled_value(limit: i32) -> i32 {
    'outer: loop {
        for value in 0..10 {
            if value >= limit {
                break 'outer value * 2;
            }
        }
    }
}

pub fn expression_values(condition: bool, value: i32) -> (i32, i32, i32) {
    let conditional = (if condition { 1 } else { 2 }) + 1;
    let block = {
        let factor = 2;
        factor * 3
    };
    let matched = consume(match value {
        0 => 10,
        _ => 20,
    });
    (conditional, block, matched)
}

pub fn consume(value: i32) -> i32 {
    value + 3
}

pub fn closure_return(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .map(|value| {
            if *value < 0 {
                return 0;
            }
            *value * 2
        })
        .collect()
}

pub fn complex_while(mut left: i32, mut right: i32) -> Vec<i32> {
    let mut values = Vec::new();
    while left < 8 && right > 0 && {
        left += 1;
        left % 2 == 0 || right > 2
    } {
        values.push(left + right);
        right -= 1;
    }
    values
}

pub fn push_and_get(log: &mut Vec<i32>, value: i32) -> i32 {
    log.push(value);
    value
}

pub fn operand_order() -> (i32, Vec<i32>) {
    let mut log = Vec::new();
    let total = push_and_get(&mut log, 1) + {
        log.push(2);
        2
    };
    (total, log)
}

pub fn let_else(value: Option<i32>) -> i32 {
    let Some(number) = value else {
        return -1;
    };
    number * 2
}

pub fn shadowing(value: i32) -> (i32, i32) {
    let original = value;
    let value = value + 1;
    let inner = {
        let value = value * 2;
        value + 1
    };
    (original + value, inner)
}

pub fn main() {
    let values = [1, 3, 5];
    for target in [1, 5, 9] {
        println!("find_for({target}) = {:?}", find_for(&values, target));
    }
    for limit in [0, 5, 10] {
        println!("find_while({limit}) = {:?}", find_while(limit));
    }
    for value in [-2, 0, 8] {
        println!("return_from_loop({value}) = {:?}", return_from_loop(value));
    }
    for value in [0, 4, 12] {
        println!("classify_return({value}) = {:?}", classify_return(value));
    }
    for enabled in [false, true] {
        println!("nested_return({enabled}) = {:?}", nested_return(enabled));
    }
    for limit in [0, 5, 12] {
        println!("while_controls({limit}) = {:?}", while_controls(limit));
    }
    for limit in [1, 5, 9] {
        println!("for_controls({limit}) = {:?}", for_controls(limit));
    }
    for limit in [1, 5, 8] {
        println!("loop_controls({limit}) = {:?}", loop_controls(limit));
    }
    for stop in [1, 4, 7] {
        println!("labeled_grid({stop}) = {:?}", labeled_grid(stop));
    }
    for limit in [0, 2, 4] {
        println!("labeled_continue({limit}) = {:?}", labeled_continue(limit));
    }
    for limit in [0, 3, 8] {
        println!("labeled_value({limit}) = {:?}", labeled_value(limit));
    }
    for condition in [false, true] {
        println!(
            "expression_values({condition}) = {:?}",
            expression_values(condition, 0)
        );
    }
    println!(
        "expression_values(other) = {:?}",
        expression_values(true, 4)
    );
    println!("closure_return = {:?}", closure_return(&[-2, 0, 3]));
    for pair in [(0, 4), (3, 2), (8, 2)] {
        println!(
            "complex_while({pair:?}) = {:?}",
            complex_while(pair.0, pair.1)
        );
    }
    println!("operand_order = {:?}", operand_order());
    for value in [None, Some(0), Some(6)] {
        println!("let_else({value:?}) = {:?}", let_else(value));
    }
    for value in [-1, 0, 4] {
        println!("shadowing({value}) = {:?}", shadowing(value));
    }
    println!(
        "block operand = {:?}",
        5 * {
            let increment = 3;
            increment + 1
        }
    );
    println!(
        "match operand = {:?}",
        2 + match 2 {
            1 => 10,
            _ => 20,
        }
    );
    println!("if operand = {:?}", 2 * if true { 4 } else { 5 });
}
