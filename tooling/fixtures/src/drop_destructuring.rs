//! A `for` loop and a parameter take apart values with destructors. What a pattern binds is
//! dropped before what is left of the value it took apart, which drops with the iteration or
//! the call; parameters are dropped from the last to the first.

use std::hint::black_box;

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Pair {
    left: Noisy,
    right: Noisy,
}

fn pairs(start: u8) -> Vec<(Noisy, Noisy)> {
    vec![
        (Noisy(start), Noisy(start + 1)),
        (Noisy(start + 2), Noisy(start + 3)),
        (Noisy(start + 4), Noisy(start + 5)),
    ]
}

fn both(pairs: Vec<(Noisy, Noisy)>) -> u8 {
    let mut total = 0;
    for (left, right) in pairs {
        println!("pair {} {}", left.0, right.0);
        total += left.0 + right.0;
    }
    total
}

fn lefts(pairs: Vec<(Noisy, Noisy)>) {
    for (left, _) in pairs {
        println!("left {}", left.0);
    }
}

fn nothing_bound(values: Vec<Noisy>) {
    for _ in values {
        println!("iteration");
    }
}

fn until(pairs: Vec<(Noisy, Noisy)>, stop: u8) {
    for (left, right) in pairs {
        if left.0 == stop {
            println!("break at {}", left.0);
            break;
        }
        println!("kept {} {}", left.0, right.0);
    }
}

fn structs(pairs: [Pair; 2]) {
    for Pair { left, .. } in pairs {
        println!("struct left {}", left.0);
    }
}

fn moved_on(pairs: Vec<(Noisy, Noisy)>) -> Vec<Noisy> {
    let mut kept = Vec::new();
    for (left, right) in pairs {
        kept.push(right);
        println!("left {}", left.0);
    }
    kept
}

fn parameters((x, _): (Noisy, Noisy), (_, y): (Noisy, Noisy)) {
    println!("parameters {} {}", x.0, y.0);
}

fn parameter((left, right): (Noisy, Noisy)) -> u8 {
    left.0 + right.0
}

fn struct_parameter(Pair { left, .. }: Pair, after: Noisy) -> u8 {
    println!("struct parameter {} {}", left.0, after.0);
    left.0
}

fn right_parameter(Pair { right, .. }: Pair) -> u8 {
    println!("right parameter {}", right.0);
    right.0
}

struct Tally(u8);

impl Tally {
    fn method(&self, (left, _): (Noisy, Noisy), last: Noisy) -> u8 {
        println!("method {} {} {}", self.0, left.0, last.0);
        self.0 + left.0
    }

    fn associated(Pair { right, .. }: Pair, (_, second): (Noisy, Noisy)) -> u8 {
        println!("associated {} {}", right.0, second.0);
        right.0
    }
}

/// A pattern that borrows part of the item and moves another part out.
fn referenced(pairs: Vec<(Noisy, Noisy)>) {
    for (ref left, right) in pairs {
        println!("referenced {} {}", left.0, right.0);
    }
}

fn bound_at(pairs: Vec<(Noisy, Noisy)>) {
    for (left @ Noisy(_), _) in pairs {
        println!("bound at {}", left.0);
    }
}

fn whole_at(pairs: Vec<(Noisy, Noisy)>) {
    for whole @ (_, _) in pairs {
        println!("whole {} {}", whole.0.0, whole.1.0);
    }
}

fn continued(pairs: Vec<(Noisy, Noisy)>, skipped: u8) {
    for (left, right) in pairs {
        if left.0 == skipped {
            println!("continue at {}", left.0);
            continue;
        }
        println!("continued {} {}", left.0, right.0);
    }
}

fn returned(pairs: Vec<(Noisy, Noisy)>, stop: u8) -> u8 {
    for (left, _) in pairs {
        if left.0 == stop {
            println!("return at {}", left.0);
            return left.0;
        }
        println!("returned {}", left.0);
    }
    0
}

fn questioned(pairs: Vec<(Noisy, Noisy)>, floor: u8) -> Option<u8> {
    let mut total = 0;
    for (left, right) in pairs {
        let above = left.0.checked_sub(floor)?;
        println!("questioned {} {}", above, right.0);
        total += above;
    }
    Some(total)
}

fn labelled(outer: Vec<(Noisy, Noisy)>) {
    'outer: for (left, _) in outer {
        for (inner, _) in pairs(left.0 + 100) {
            if inner.0 == 114 {
                println!("break outer at {}", inner.0);
                break 'outer;
            }
            println!("inner {} {}", left.0, inner.0);
        }
    }
}

fn checked(index: usize, (left, _): (Noisy, Noisy)) -> u8 {
    let values = [1, 2];
    left.0 + values[index]
}

pub fn main() {
    println!("both");
    println!("total {}", both(pairs(0)));
    println!("lefts");
    lefts(pairs(10));
    println!("nothing bound");
    nothing_bound(vec![Noisy(20), Noisy(21)]);
    println!("until");
    until(pairs(30), 32);
    println!("structs");
    structs([
        Pair {
            left: Noisy(40),
            right: Noisy(41),
        },
        Pair {
            left: Noisy(42),
            right: Noisy(43),
        },
    ]);
    println!("moved on");
    let kept = moved_on(pairs(50));
    println!("kept {}", kept.len());
    drop(kept);
    println!("parameters");
    parameters((Noisy(0), Noisy(1)), (Noisy(2), Noisy(3)));
    println!("parameter {}", parameter((Noisy(60), Noisy(61))));
    let pair = Pair {
        left: Noisy(70),
        right: Noisy(71),
    };
    println!("returned {}", struct_parameter(pair, Noisy(72)));
    let pair = Pair {
        left: Noisy(73),
        right: Noisy(74),
    };
    println!("returned {}", right_parameter(pair));
    println!("closure");
    let closure = |(left, _): (Noisy, Noisy), last: Noisy| {
        println!("closure {} {}", left.0, last.0);
    };
    closure((Noisy(80), Noisy(81)), Noisy(82));
    println!("method");
    println!(
        "returned {}",
        Tally(1).method((Noisy(83), Noisy(84)), Noisy(85))
    );
    let pair = Pair {
        left: Noisy(86),
        right: Noisy(87),
    };
    println!(
        "returned {}",
        Tally::associated(pair, (Noisy(88), Noisy(89)))
    );
    println!("adapter closure");
    let lefts: Vec<Noisy> = pairs(130).into_iter().map(|(left, _)| left).collect();
    println!("lefts {}", lefts.len());
    drop(lefts);
    println!("referenced");
    referenced(pairs(140));
    println!("bound at");
    bound_at(pairs(150));
    println!("whole at");
    whole_at(pairs(160));
    println!("continued");
    continued(pairs(170), 172);
    println!("returned");
    println!("returned {}", returned(pairs(180), 182));
    println!("questioned");
    println!("questioned {:?}", questioned(pairs(190), 191));
    println!("questioned {:?}", questioned(pairs(200), 200));
    println!("labelled");
    labelled(pairs(10));
    println!("end");
}

pub fn panic_case_body_panics_after_destructuring() {
    println!("{}", checked(black_box(5), (Noisy(1), Noisy(2))));
}

pub fn panic_case_loop_body_panics() {
    let values = [0u8; 2];
    for (left, _) in pairs(90) {
        println!("left {}", left.0 + values[usize::from(left.0 - 90)]);
    }
}
