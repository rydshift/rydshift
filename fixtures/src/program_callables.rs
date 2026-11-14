//! A type of the program's that implements the function traits: called as itself, which runs the
//! impl's method, and handed to generic code that calls it as a function.

/// What adds its step to what it is handed, counting its calls.
pub struct Adder {
    pub step: u32,
    pub calls: u32,
}

impl FnOnce<(u32,)> for Adder {
    type Output = u32;

    extern "rust-call" fn call_once(mut self, arguments: (u32,)) -> u32 {
        self.call_mut(arguments)
    }
}

impl FnMut<(u32,)> for Adder {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        self.calls = self.calls.saturating_add(1);
        arguments.0.saturating_add(self.step)
    }
}

impl Fn<(u32,)> for Adder {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

fn applied_twice<F: Fn(u32) -> u32>(function: F, value: u32) -> u32 {
    function(function(value))
}

fn applied_counting<F: FnMut(u32) -> u32>(mut function: F, value: u32) -> u32 {
    let first = function(value);
    function(first)
}

pub fn called_directly() {
    let mut adder = Adder { step: 3, calls: 0 };
    println!("{}", adder(4));
    println!("{}", adder.call_mut((5,)));
    println!("calls {}", adder.calls);
}

pub fn handed_to_generic_code() {
    println!("{}", applied_twice(Adder { step: 2, calls: 0 }, 1));
    println!("{}", applied_counting(Adder { step: 10, calls: 0 }, 1));
}

fn applied_each<F: Fn(u32) -> u32>(steps: Vec<F>, value: u32) -> u32 {
    steps.iter().fold(value, |sum, step| step(sum))
}

fn applied_maybe<F: Fn(u32) -> u32>(step: Option<F>, value: u32) -> u32 {
    step.map_or(value, |step| step(value))
}

fn applied_paired<F: Fn(u32) -> u32>(paired: (F, u32), boxed: Box<F>, both: [F; 2]) -> u32 {
    let (step, value) = paired;
    both.iter().fold(boxed(step(value)), |sum, step| step(sum))
}

fn applied_borrowed<F: Fn(u32) -> u32>(step: &F, value: u32) -> u32 {
    step(step(value))
}

/// Each moved inside an option, a tuple, a box, an array or a vector, and one lent.
pub fn handed_inside() {
    let steps = vec![Adder { step: 1, calls: 0 }, Adder { step: 2, calls: 0 }];
    println!("{}", applied_each(steps, 10));
    println!("{}", applied_maybe(Some(Adder { step: 5, calls: 0 }), 1));
    println!("{}", applied_maybe(None::<Adder>, 1));
    println!(
        "{}",
        applied_paired(
            (Adder { step: 1, calls: 0 }, 1),
            Box::new(Adder { step: 10, calls: 0 }),
            [
                Adder {
                    step: 100,
                    calls: 0
                },
                Adder {
                    step: 1000,
                    calls: 0
                }
            ],
        )
    );
    let lent = Adder { step: 7, calls: 0 };
    println!("{} {}", applied_borrowed(&lent, 0), lent.step);
}

fn held<F: Fn(u32) -> u32>(step: F) -> F {
    step
}

fn held_inside<F: Fn(u32) -> u32>(first: F, second: F) -> (Option<F>, Vec<F>) {
    (Some(first), vec![second])
}

/// Each given back by generic code that took it as a function: the value again, whose fields read
/// and whose impl runs as before.
pub fn given_back() {
    let kept = held(Adder { step: 4, calls: 0 });
    println!("{} {}", kept.step, kept(1));
    println!("calls {}", kept.calls);
    let (first, rest) = held_inside(Adder { step: 1, calls: 0 }, Adder { step: 2, calls: 0 });
    let first_step = first.map_or(0, |adder| adder.step);
    println!("{} {}", first_step, rest.iter().map(|adder| adder.step).sum::<u32>());
}

pub fn main() {
    called_directly();
    handed_to_generic_code();
    handed_inside();
    given_back();
}
