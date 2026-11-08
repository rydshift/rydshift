//! A callable trait parameter is represented by its signature and owns captured drop glue.

trait Apply<Function>
where
    Function: Fn(i32) -> i32,
{
    fn apply(function: Function) -> i32 {
        function(1)
    }
}

impl<Function> Apply<Function> for () where Function: Fn(i32) -> i32 {}

struct Noisy(&'static str);

impl Noisy {
    fn label(&self) -> &'static str {
        self.0
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

pub fn main() {
    println!("{}", <() as Apply<_>>::apply(|value| value + 2));
    let noisy = Noisy("capture");
    println!(
        "{}",
        <() as Apply<_>>::apply(move |value| {
            println!("call {}", noisy.label());
            value + 3
        })
    );
}
