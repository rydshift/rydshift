//! Patterns over an `Option` that already holds a reference, and over one borrowed from a
//! temporary.

fn bump_first(pairs: &mut [(i32, i32)]) {
    if let Some((left, right)) = pairs.first_mut() {
        *left += 7;
        *right += 8;
    }
}

fn read_first(pairs: &[(i32, i32)]) -> i32 {
    match pairs.first() {
        Some((left, right)) => left + right,
        None => 0,
    }
}

fn drain_stack(stack: &mut Vec<(i32, i32)>) -> i32 {
    let mut total = 0;
    while let Some((remaining, weight)) = stack.last_mut() {
        if *remaining == 0 {
            stack.pop();
            continue;
        }
        *remaining -= 1;
        total += *weight;
    }
    total
}

fn bump_pair(held: &mut Option<(i32, i32)>) -> bool {
    if let Some((left, right)) = held {
        *left += 1;
        *right *= 2;
        return true;
    }
    false
}

fn bump_inner(held: &mut Option<Option<i32>>) -> &'static str {
    match held {
        Some(Some(inner)) => {
            *inner += 1;
            "inner"
        }
        Some(None) => "empty",
        None => "none",
    }
}

pub fn main() {
    let mut pairs = vec![(1, 2), (3, 4)];
    bump_first(&mut pairs);
    println!("{pairs:?} {} {}", read_first(&pairs), read_first(&[]));

    let mut stack = vec![(2, 10), (1, 100)];
    println!("{} {stack:?}", drain_stack(&mut stack));

    println!(
        "{} {} {} {}",
        bump_pair(&mut Some((1, 2))),
        bump_pair(&mut None),
        bump_inner(&mut Some(None)),
        bump_inner(&mut None)
    );
}
