//! A trait default drops values of a trait type parameter through the implementation witness,
//! both at an explicit drop and while unwinding before that drop.

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

trait Run<Item> {
    fn run(item: Item, panic_first: bool) {
        println!("run");
        if panic_first {
            panic!("default panics");
        }
        drop(item);
        println!("done");
    }
}

impl<Item> Run<Item> for () {}

pub fn main() {
    <() as Run<Loud>>::run(Loud("normal"), false);
}

pub fn panic_case_trait_default_generic_drop() {
    <() as Run<Loud>>::run(Loud("panic"), true);
}
