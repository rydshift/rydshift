//! Covers: fixtures_dependent::held_across.
//! A `#[track_caller]` closure another crate's generic code keeps in a field, calls itself and
//! hands the standard library from several places, by value and by borrow, beside a closure and a
//! function that track nothing.

use std::panic::Location;

use fixtures_dependency::relays::{Runner, kept, kept_boxed, several};

/// Holds a runner of the other crate's.
struct Holding<Call> {
    runner: Runner<Call>,
}

impl<Call: FnMut(u8) -> u32> Holding<Call> {
    fn run_twice(&mut self) -> Option<u32> {
        Some(self.runner.run(10)? + self.runner.run(11)?)
    }
}

fn plain(value: u8) -> u32 {
    u32::from(value) + 1
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "a reference of the closure is handed across as the closure is, a `Fn` of its own"
)]
pub fn main() {
    let tracked = #[track_caller]
    |value: u8| {
        println!("{value} at {}", Location::caller());
        u32::from(value)
    };
    let mut runner = Runner::new(tracked);
    println!("{:?} {:?} {}", runner.run(1), runner.run(2), runner.runs);
    println!("{}", (runner.call)(3));
    println!("{:?}", runner.finish());
    let mut holding = Holding {
        runner: Runner::new(tracked),
    };
    println!("{:?}", holding.run_twice());
    let mut plainly = Runner {
        call: plain,
        runs: 4,
    };
    println!("{:?} {:?}", plainly.run(5), plainly.finish());
    println!("{:?}", several(tracked));
    println!("{:?}", several(&tracked));
    println!("{:?}", several(plain));
    let mut seen = 0;
    println!(
        "{:?}",
        kept(
            vec![1, 2, 3, 4],
            #[track_caller]
            |value| {
                seen += 1;
                println!("seen {seen} at {}", Location::caller());
                value % 2 == 0
            }
        )
    );
    println!("{}", kept_boxed(Box::new(tracked)));
}
