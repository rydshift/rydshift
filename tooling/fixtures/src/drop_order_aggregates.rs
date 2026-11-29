//! What owns several values drops them in Rust's order: a struct's and a tuple's fields first
//! to last, an array's and a vector's elements first to last, locals last to first, and a
//! value replaced in place before the new one is stored.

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

enum Holder {
    Two(Noisy, Noisy),
    Named { only: Noisy },
}

impl Holder {
    fn names(&self) -> String {
        match self {
            Holder::Two(first, second) => format!("{} and {}", first.0, second.0),
            Holder::Named { only } => only.0.to_owned(),
        }
    }
}

pub fn main() {
    {
        let _first = Noisy("local first");
        let _second = Noisy("local second");
        let pair = Pair {
            left: Noisy("pair left"),
            right: Noisy("pair right"),
        };
        println!("pair of {} and {}", pair.left.0, pair.right.0);
        let _tuple = (Noisy("tuple 0"), Noisy("tuple 1"));
        let _array = [Noisy("array 0"), Noisy("array 1")];
        let mut vector = vec![Noisy("vec 0")];
        vector.push(Noisy("vec 1"));
        let two = Holder::Two(Noisy("variant 0"), Noisy("variant 1"));
        let named = Holder::Named {
            only: Noisy("variant named"),
        };
        println!("holding {} and {}", two.names(), named.names());
        println!("leaving the block");
    }
    let mut slot = Noisy("old slot");
    println!("replacing {}", slot.0);
    slot = Noisy("new slot");
    println!("replaced {}", slot.0);
    let mut pair = Pair {
        left: Noisy("old left"),
        right: Noisy("kept right"),
    };
    pair.left = Noisy("new left");
    println!("now {} and {}", pair.left.0, pair.right.0);
    println!("end of main");
}
