//! Temporaries with drop glue: each is dropped where its scope ends, at the end of the
//! statement, of a condition, of an `if let`, or of the block for one a `let` extends, and
//! however that scope is left.

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Noisy {
    fn name(&self) -> &'static str {
        self.0
    }

    fn checked(&self, present: bool) -> Option<&'static str> {
        println!("check {}", self.0);
        if present { Some(self.0) } else { None }
    }

    fn longer(&self, than: usize) -> bool {
        println!("compare {}", self.0);
        self.0.len() > than
    }
}

fn make(name: &'static str) -> Noisy {
    println!("make {name}");
    Noisy(name)
}

fn tail() -> usize {
    let local = Noisy("local");
    println!("holding {}", local.0);
    make("tail").name().len()
}

fn early(flag: bool) -> usize {
    let length = if flag {
        return make("returned").name().len();
    } else {
        make("else").name().len()
    };
    println!("early continues");
    length
}

fn in_loop() {
    for round in 0..3 {
        if make("looped").longer(round + 4) {
            println!("long in {round}");
            continue;
        }
        if round == 2 {
            break;
        }
        println!("short in {round}");
    }
}

fn if_let(present: bool) {
    if let Some(found) = make("found").checked(present) {
        println!("found {found}");
    } else {
        println!("nothing found");
    }
    println!("after if let");
}

fn extended() {
    let kept = &make("extended");
    let other = Noisy("other");
    println!("holding {} {}", kept.0, other.0);
}

fn nested_calls() {
    let total = make("outer").name().len() + make("inner").name().len();
    println!("total {total}");
    println!("{} {}", make("first").name(), make("second").name());
}

fn condition_chain(limit: usize) {
    if make("left").longer(limit) && make("right").longer(limit) {
        println!("both longer than {limit}");
    }
    let mut rounds = 0;
    while make("while").longer(limit + rounds) {
        rounds += 3;
        println!("looping");
    }
    match make("matched").name().len() {
        7 => println!("seven"),
        _ => println!("other length"),
    }
}

fn destructured_temporary() {
    let (first, _) = (Noisy("temporary first"), Noisy("temporary second"));
    println!("holding {}", first.0);
}

fn boom() -> usize {
    println!("boom");
    panic!("boom")
}

pub fn main() {
    println!("tail {}", tail());
    println!("early {}", early(true));
    println!("early {}", early(false));
    in_loop();
    if_let(true);
    if_let(false);
    extended();
    nested_calls();
    condition_chain(3);
    condition_chain(9);
    destructured_temporary();
    let _ = make("ignored");
    println!("after ignored");
    make("statement");
    println!("after statement");
}

pub fn panic_case_later_operand() {
    let held = Noisy("held");
    println!("{}", make("panics").name().len() + boom() + held.0.len());
}
