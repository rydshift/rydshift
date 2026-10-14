//! An iterator of the crate is looped over, borrowed, adapted and consumed through its own
//! `next`.

struct Countdown {
    from: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.from == 0 {
            None
        } else {
            self.from -= 1;
            Some(self.from)
        }
    }
}

pub fn main() {
    for left in (Countdown { from: 3 }) {
        println!("left {left}");
    }
    let mut manual = Countdown { from: 5 };
    for value in &mut manual {
        if value == 3 {
            break;
        }
        println!("borrowed {value}");
    }
    println!("still there {:?}", manual.next());
    let doubled: Vec<u32> = Countdown { from: 4 }.map(|value| value * 2).collect();
    println!("{doubled:?}");
    let total: u32 = Countdown { from: 5 }.sum();
    println!("total {total}");
}
