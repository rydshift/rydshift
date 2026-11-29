//! A trait default drops values of a trait type parameter through the impl witness.

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

trait Consume<Value> {
    fn consume(value: Value) {
        drop(value);
    }
}

impl Consume<Noisy> for () {}

pub fn main() {
    <() as Consume<Noisy>>::consume(Noisy("parameter"));
    println!("done");
}
