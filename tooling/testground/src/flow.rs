//! Covers: fixtures::control_flow, fixtures::issue_control_flow, fixtures::process_id.
//! Control flow: `return` from `for`, `while`, `loop`, a match arm and a nested block; `break` and
//! `continue` in each loop, `break` with a value, labeled `break` and `continue` across nested
//! `for`, `while` and `loop`, a labeled `break` with a value; `return` inside a closure; a
//! `while` condition with side effects; `if`, `match` and blocks as operands and arguments,
//! evaluated in order; shadowing; and the process id, called directly and as a function value.

fn find(values: &[i32], target: i32) -> i32 {
    for value in values {
        if *value == target {
            return *value;
        }
    }
    -1
}

fn square_over(limit: i32) -> i32 {
    let mut current = 0;
    while current < limit {
        if current * current > 20 {
            return current;
        }
        current += 1;
    }
    -1
}

fn from_loop(value: i32) -> i32 {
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

fn from_arm(value: i32) -> &'static str {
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

fn from_block(enabled: bool) -> i32 {
    {
        if enabled {
            return 7;
        }
    }
    9
}

fn loops(limit: i32) -> (Vec<i32>, Vec<i32>, Vec<i32>, i32) {
    let mut whiles = Vec::new();
    let mut current = 0;
    while current < limit {
        current += 1;
        if current % 2 == 0 {
            continue;
        }
        if current > 7 {
            break;
        }
        whiles.push(current);
    }
    let mut fors = Vec::new();
    for current in 0..limit {
        if current < 2 {
            continue;
        }
        if current > 5 {
            break;
        }
        fors.push(current);
    }
    let mut loops = Vec::new();
    let mut current = 0;
    let stopped = loop {
        current += 1;
        if current % 3 == 0 {
            continue;
        }
        if current >= limit {
            break current;
        }
        loops.push(current);
    };
    (whiles, fors, loops, stopped)
}

/// The cells a nested loop visits, by row and column.
type Visits = Vec<(i32, i32)>;

fn labeled(stop: i32) -> (Visits, Visits, Visits, Visits) {
    let mut fors = Vec::new();
    'rows: for row in 0..4 {
        for column in 0..4 {
            if column == 1 {
                continue;
            }
            if column == 3 {
                continue 'rows;
            }
            if row + column >= stop {
                break 'rows;
            }
            fors.push((row, column));
        }
    }
    let mut whiles = Vec::new();
    let mut row = 0;
    'rows: while row < 4 {
        let mut column = 0;
        while column < 4 {
            if row + column >= stop {
                break 'rows;
            }
            whiles.push((row, column));
            column += 1;
        }
        row += 1;
    }
    let mut loops = Vec::new();
    let mut row = 0;
    'rows: loop {
        let mut column = 0;
        loop {
            if row + column >= stop {
                break 'rows;
            }
            loops.push((row, column));
            column += 1;
            if column == 3 {
                break;
            }
        }
        row += 1;
    }
    let mut continued = Vec::new();
    'rows: for row in 0..stop {
        for column in 0..3 {
            if column == 1 {
                continue 'rows;
            }
            continued.push((row, column));
        }
    }
    (fors, whiles, loops, continued)
}

fn labeled_value(limit: i32) -> i32 {
    'search: loop {
        for value in 0..10 {
            if value >= limit {
                break 'search value * 2;
            }
        }
    }
}

fn consume(value: i32) -> i32 {
    value + 3
}

fn expressions(condition: bool, value: i32) -> (i32, i32, i32) {
    let conditional = (if condition { 1 } else { 2 }) + 1;
    let block = {
        let doubled = value * 2;
        if doubled > 5 {
            doubled + 1
        } else {
            doubled - 1
        }
    };
    let matched = consume(match value {
        0 => 10,
        _ => 20,
    });
    (conditional, block, matched)
}

fn closure_return(values: &[i32]) -> Vec<i32> {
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

fn side_effects(mut left: i32, mut right: i32) -> Vec<i32> {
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

fn push_and_get(log: &mut Vec<i32>, value: i32) -> i32 {
    log.push(value);
    value
}

fn operand_order() -> (i32, Vec<i32>) {
    let mut log = Vec::new();
    let total = push_and_get(&mut log, 1) + {
        log.push(2);
        2
    };
    (total, log)
}

fn shadowing(value: i32) -> (i32, i32) {
    let original = value;
    let value = value + 1;
    let inner = {
        let value = value * 2;
        value + 1
    };
    (original + value, inner)
}

pub fn main() {
    println!(
        "{:?} {:?} {:?}",
        [1, 5, 9].map(|target| find(&[1, 3, 5], target)),
        [3, 10].map(square_over),
        [-2, 8].map(from_loop)
    );
    println!(
        "{:?} {:?}",
        [0, 4, 12].map(from_arm),
        [false, true].map(from_block)
    );
    for limit in [1, 5, 12] {
        println!("{:?}", loops(limit));
    }
    for stop in [1, 3, 7] {
        println!("{:?} {}", labeled(stop), labeled_value(stop));
    }
    println!(
        "{:?} {:?}",
        [(false, 0), (true, 4)].map(|(condition, value)| expressions(condition, value)),
        closure_return(&[-2, 0, 3])
    );
    println!(
        "{:?} {:?}",
        [(0, 4), (3, 2), (8, 2)].map(|(left, right)| side_effects(left, right)),
        operand_order()
    );
    println!("{:?}", [-1, 4].map(shadowing));
    println!(
        "{} {} {}",
        5 * {
            let increment = 3;
            increment + 1
        },
        2 + match std::hint::black_box(2) {
            1 => 10,
            _ => 20,
        },
        2 * if std::hint::black_box(true) { 4 } else { 5 }
    );
    let direct = std::process::id();
    let id = std::process::id;
    let indirect = id();
    println!("{} {} {}", direct != 0, indirect != 0, direct == indirect);
}
