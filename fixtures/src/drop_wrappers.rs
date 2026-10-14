//! A `Reverse` drops the value it holds, as a temporary, at the end of its scope and inside a
//! tuple; a trait object owns its value whatever its trait is named, `drop_glue` among them.

use std::cmp::Reverse;

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

#[expect(
    non_camel_case_types,
    reason = "the name the runtime could have kept drop glue under"
)]
trait drop_glue {
    fn get(&self) -> u8;
}

impl drop_glue for Noisy {
    fn get(&self) -> u8 {
        self.0
    }
}

fn later() -> u8 {
    println!("later");
    3
}

pub fn main() {
    println!("temporary {}", Reverse(Noisy(1)).0.0);
    {
        let _kept = Reverse(Noisy(2));
        println!("scope");
    }
    let pair = (Reverse(Noisy(4)), later());
    println!("pair {}", pair.1);
    drop(pair);
    let boxed: Box<dyn drop_glue> = Box::new(Noisy(5));
    println!("boxed {}", boxed.get());
    drop(boxed);
    println!("end");
}
