//! Drops of values that are moved: into a call, out of a function, into another binding, into a
//! struct, on one branch only, in a loop, out of one of two bindings, out of a parameter, and
//! bindings that are reassigned, shadowed or assigned on one path only.

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn consume(value: Noisy) {
    println!("consume {}", value.0);
}

fn make(name: &'static str) -> Noisy {
    let value = Noisy(name);
    println!("made {}", value.0);
    value
}

fn maybe(flag: bool) {
    let value = Noisy("maybe");
    if flag {
        consume(value);
    }
    println!("after maybe {flag}");
}

fn rebind() {
    let first = Noisy("rebound");
    let second = first;
    println!("holding {}", second.0);
}

fn reassign() {
    let mut value = Noisy("old");
    println!("holding {}", value.0);
    value = Noisy("new");
    println!("holding {}", value.0);
}

fn looped() {
    for round in 0..3 {
        let value = Noisy("loop");
        if round == 1 {
            consume(value);
            continue;
        }
        println!("kept {}", value.0);
    }
}

fn choose(flag: bool) -> Noisy {
    let left = Noisy("left");
    let right = Noisy("right");
    if flag { left } else { right }
}

fn late(flag: bool) -> Noisy {
    let value;
    if flag {
        value = Noisy("late true");
        println!("true branch holds {}", value.0);
    } else {
        value = Noisy("late false");
    }
    println!("assigned {}", value.0);
    value
}

struct Pair {
    left: Noisy,
    count: u32,
}

fn param_maybe(value: Noisy, pass: bool) {
    if pass {
        consume(value);
    }
    println!("param end {pass}");
}

fn short_circuit(flag: bool) {
    let value = Noisy("short");
    let done = flag && {
        consume(value);
        true
    };
    println!("short {done}");
}

fn match_move(code: u32) {
    let value = Noisy("matched");
    match code {
        0 => consume(value),
        1 => println!("one keeps {}", value.0),
        _ => {}
    }
    println!("after match {code}");
}

fn loop_break() {
    let value = Noisy("breaker");
    let mut round = 0;
    loop {
        round += 1;
        if round == 2 {
            consume(value);
            break;
        }
    }
    println!("loop done");
}

fn reassign_loop() {
    let mut value = Noisy("zero");
    println!("now {}", value.0);
    for name in ["one", "two"] {
        value = Noisy(name);
        println!("now {}", value.0);
    }
}

fn move_then_reassign() {
    let mut value = Noisy("first");
    consume(value);
    value = Noisy("second");
    println!("holding {}", value.0);
}

fn into_struct() {
    let part = Noisy("part");
    let pair = Pair {
        left: part,
        count: 2,
    };
    println!("pair {} {}", pair.left.0, pair.count);
}

fn early(flag: bool) -> u32 {
    let value = Noisy("early");
    if flag {
        return 1;
    }
    consume(value);
    2
}

fn conditional_value(flag: bool) {
    let first = Noisy("first of two");
    let second = if flag { first } else { Noisy("fresh") };
    println!("second {}", second.0);
}

fn shadow() {
    let value = Noisy("outer");
    println!("holding {}", value.0);
    let value = Noisy("inner");
    println!("shadow {}", value.0);
}

fn late_maybe(flag: bool) {
    let value;
    if flag {
        value = Noisy("late");
        println!("assigned {}", value.0);
    }
    println!("late_maybe end {flag}");
}

fn nested() {
    let outer = Noisy("nested outer");
    {
        let inner = Noisy("nested inner");
        consume(inner);
        println!("inner scope ends");
    }
    println!("outer holds {}", outer.0);
}

pub fn main() {
    let moved = Noisy("moved");
    consume(moved);
    let made = make("made");
    println!("got {}", made.0);
    maybe(true);
    maybe(false);
    rebind();
    reassign();
    looped();
    let chosen = choose(true);
    println!("chose {}", chosen.0);
    let other = choose(false);
    println!("chose {}", other.0);
    let assigned = late(true);
    println!("late {}", assigned.0);
    param_maybe(Noisy("param"), true);
    param_maybe(Noisy("param"), false);
    short_circuit(true);
    short_circuit(false);
    match_move(0);
    match_move(1);
    match_move(2);
    loop_break();
    reassign_loop();
    move_then_reassign();
    into_struct();
    println!("early {}", early(true));
    println!("early {}", early(false));
    conditional_value(true);
    conditional_value(false);
    shadow();
    late_maybe(true);
    late_maybe(false);
    nested();
    println!("end");
}
