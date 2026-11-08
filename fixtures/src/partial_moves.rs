struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Pair {
    left: Noisy,
    right: Noisy,
}

struct Nested {
    pair: Pair,
    extra: Noisy,
}

enum Slot {
    Full(Noisy, Noisy),
    Empty,
}

fn consume(value: Noisy) {
    println!("consume {}", value.0);
}

fn field_move() {
    let pair = Pair {
        left: Noisy("left"),
        right: Noisy("right"),
    };
    consume(pair.left);
    println!("end field_move");
}

fn conditional_field_move(flag: bool) {
    let pair = Pair {
        left: Noisy("cond-left"),
        right: Noisy("cond-right"),
    };
    if flag {
        consume(pair.right);
    }
    println!("end conditional {flag}");
}

fn nested_move() {
    let nested = Nested {
        pair: Pair {
            left: Noisy("n-left"),
            right: Noisy("n-right"),
        },
        extra: Noisy("n-extra"),
    };
    let taken = nested.pair.right;
    println!("took {} kept {}", taken.0, nested.extra.0);
    println!("end nested");
}

fn tuple_move() {
    let tuple = (Noisy("t0"), Noisy("t1"), Noisy("t2"));
    let middle = tuple.1;
    println!("took {}", middle.0);
    println!("end tuple");
}

fn pattern_partial() {
    let pair = Pair {
        left: Noisy("p-left"),
        right: Noisy("p-right"),
    };
    let Pair { left, .. } = pair;
    println!("bound {}", left.0);
    println!("end pattern_partial");
}

fn pattern_whole() {
    let pair = Pair {
        left: Noisy("w-left"),
        right: Noisy("w-right"),
    };
    let Pair { left, right } = pair;
    println!("bound {} {}", left.0, right.0);
    println!("end pattern_whole");
}

fn match_option(slot: Option<Noisy>) {
    match slot {
        Some(inner) => println!("some {}", inner.0),
        None => println!("none"),
    }
    println!("end match_option");
}

fn match_result(result: Result<Noisy, Noisy>) {
    match result {
        Ok(value) => println!("ok {}", value.0),
        Err(_) => println!("err kept"),
    }
    println!("end match_result");
}

fn second(slot: &Slot) -> &'static str {
    match slot {
        Slot::Full(_, second) => second.0,
        Slot::Empty => "nothing",
    }
}

fn match_enum(slot: Slot) {
    println!("second {}", second(&slot));
    match slot {
        Slot::Full(first, _) => println!("first {}", first.0),
        Slot::Empty => println!("empty"),
    }
    println!("end match_enum");
}

fn if_let(slot: Option<Noisy>) {
    if let Some(inner) = slot {
        println!("if let {}", inner.0);
    } else {
        println!("nothing");
    }
    println!("end if_let");
}

fn reassign_field() {
    let mut pair = Pair {
        left: Noisy("r-left"),
        right: Noisy("r-right"),
    };
    consume(pair.left);
    pair.left = Noisy("r-new");
    println!("end reassign");
}

pub fn main() {
    field_move();
    conditional_field_move(true);
    conditional_field_move(false);
    nested_move();
    tuple_move();
    pattern_partial();
    pattern_whole();
    match_option(Some(Noisy("opt")));
    match_option(None);
    match_result(Ok(Noisy("ok")));
    match_result(Err(Noisy("err")));
    match_enum(Slot::Full(Noisy("e0"), Noisy("e1")));
    match_enum(Slot::Empty);
    if_let(Some(Noisy("iflet")));
    if_let(None);
    reassign_field();
}

pub fn panic_case_aggregate_partial_move() {
    let pair = Pair {
        left: Noisy("panic-left"),
        right: Noisy("panic-right"),
    };
    let Pair { left, .. } = pair;
    println!("panicking with {}", left.0);
    panic!("panic after aggregate partial move");
}
