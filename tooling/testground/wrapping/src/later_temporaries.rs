//! Covers: fixtures_edition2021::edition_tail_temporaries.
//! Edition 2021's temporaries: those of a block's tail expression are dropped after the block's
//! locals, at the end of the statement the block is in, and an `if let` scrutinee's live
//! through its `else`.

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Noisy {
    fn len(&self) -> usize {
        self.0.len()
    }
}

fn make(name: &'static str) -> Noisy {
    println!("make {name}");
    Noisy(name)
}

fn tail() -> usize {
    let _local = make("local");
    make("tail temporary").len()
}

pub fn main() {
    println!("tail {}", tail());
    let value = {
        let _inner = make("inner");
        make("block temporary").len()
    };
    println!("block {value}");
    if let Some(length) = Some(make("scrutinee").len()).filter(|length| *length > 100) {
        println!("long {length}");
    } else {
        println!("else branch");
    }
    match make("matched").len() {
        7 => println!("seven"),
        other => println!("other {other}"),
    }
    println!("end");
}
